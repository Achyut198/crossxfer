use crate::transfer::{self, CHUNK_SIZE};
use std::path::Path;
use std::time::Instant;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn parse_http_url(url: &str) -> Result<(String, String, u16), String> {
    let stripped = url
        .trim()
        .strip_prefix("http://")
        .unwrap_or(url.trim());
    let host_port = stripped.split('/').next().unwrap_or(stripped);
    let (host, port) = if let Some((h, p)) = host_port.rsplit_once(':') {
        (h.to_string(), p.parse::<u16>().map_err(|_| "Invalid port")?)
    } else {
        (host_port.to_string(), 47830)
    };
    Ok((format!("{host}:{port}"), host, port))
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Zero-dependency ultra-fast streaming HTTP/1.1 PUT upload to a CrossXfer peer (Mac/Windows).
pub async fn send_file(
    target_url: &str,
    file_path: &Path,
    auth: Option<&str>,
) -> Result<String, String> {
    let (addr, host, _port) = parse_http_url(target_url)?;
    let filename = file_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Invalid filename".to_string())?;
    let meta = tokio::fs::metadata(file_path)
        .await
        .map_err(|e| format!("Cannot read file metadata: {e}"))?;
    let size = meta.len();

    let sha256 = transfer::sha256_file(file_path).await?;
    let mut file = File::open(file_path)
        .await
        .map_err(|e| format!("Cannot open file: {e}"))?;

    let mut stream = TcpStream::connect(&addr)
        .await
        .map_err(|e| format!("Connect failed ({addr}): {e}"))?;
    let _ = stream.set_nodelay(true);

    let mut req = format!(
        "PUT /api/upload/raw?name={}&offset=0&final_chunk=true&sha256={} HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/octet-stream\r\nContent-Length: {size}\r\nConnection: close\r\n",
        percent_encode(filename),
        sha256,
    );
    if let Some(tok) = auth {
        req.push_str(&format!("X-CrossXfer-Token: {tok}\r\n"));
    }
    req.push_str("\r\n");

    let started = Instant::now();
    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| format!("Write headers failed: {e}"))?;

    let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = file
            .read(&mut buf)
            .await
            .map_err(|e| format!("File read failed: {e}"))?;
        if n == 0 {
            break;
        }
        stream
            .write_all(&buf[..n])
            .await
            .map_err(|e| format!("Socket write failed: {e}"))?;
    }
    stream
        .flush()
        .await
        .map_err(|e| format!("Socket flush failed: {e}"))?;

    let mut resp = Vec::new();
    stream
        .read_to_end(&mut resp)
        .await
        .map_err(|e| format!("Read response failed: {e}"))?;
    let elapsed = started.elapsed();
    let mbps = (size as f64 / (1024.0 * 1024.0)) / elapsed.as_secs_f64().max(0.000_001);

    let text = String::from_utf8_lossy(&resp);
    let status_line = text.lines().next().unwrap_or("");
    if !status_line.contains(" 200 ") {
        let body = text.split("\r\n\r\n").nth(1).unwrap_or(&text);
        return Err(format!("Upload rejected ({status_line}): {body}"));
    }

    Ok(format!(
        "Sent {filename} ({}) in {:.2}s ({:.1} MB/s) [SHA-256 verified]",
        transfer::format_bytes(size),
        elapsed.as_secs_f64(),
        mbps
    ))
}

/// Zero-dependency streaming HTTP/1.1 GET download with atomic write from a CrossXfer peer.
pub async fn receive_file(
    target_url: &str,
    remote_name: &str,
    dest_path: &Path,
    auth: Option<&str>,
) -> Result<String, String> {
    let (addr, host, _port) = parse_http_url(target_url)?;
    let mut stream = TcpStream::connect(&addr)
        .await
        .map_err(|e| format!("Connect failed ({addr}): {e}"))?;
    let _ = stream.set_nodelay(true);

    let mut req = format!(
        "GET /api/download?path={} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n",
        percent_encode(remote_name),
    );
    if let Some(tok) = auth {
        req.push_str(&format!("X-CrossXfer-Token: {tok}\r\n"));
    }
    req.push_str("\r\n");

    let started = Instant::now();
    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| format!("Write request failed: {e}"))?;

    // Read headers until \r\n\r\n
    let mut head_buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 1024];
    let split_pos = loop {
        let n = stream
            .read(&mut tmp)
            .await
            .map_err(|e| format!("Read headers failed: {e}"))?;
        if n == 0 {
            return Err("Server closed connection before sending headers".into());
        }
        head_buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = head_buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if head_buf.len() > 64 * 1024 {
            return Err("Response headers too large".into());
        }
    };

    let head_text = String::from_utf8_lossy(&head_buf[..split_pos]).to_string();
    let status_line = head_text.lines().next().unwrap_or("");
    if !status_line.contains(" 200 ") && !status_line.contains(" 206 ") {
        return Err(format!("Download failed: {status_line}"));
    }

    let leftover = head_buf[split_pos + 4..].to_vec();
    let chained = AsyncReadExt::chain(std::io::Cursor::new(leftover), stream);
    let (bytes, sha, _) =
        transfer::write_stream_atomic(chained, dest_path, 0, true, None, true, None).await?;
    let elapsed = started.elapsed();
    let mbps = (bytes as f64 / (1024.0 * 1024.0)) / elapsed.as_secs_f64().max(0.000_001);

    Ok(format!(
        "Received {} ({}) in {:.2}s ({:.1} MB/s) [SHA-256: {}]",
        dest_path.display(),
        transfer::format_bytes(bytes),
        elapsed.as_secs_f64(),
        mbps,
        sha.as_deref().unwrap_or("n/a")
    ))
}
