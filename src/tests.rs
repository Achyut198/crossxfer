use crate::client;
use crate::config::AppConfig;
use crate::network;
use crate::server::{self, AppState};
use crate::transfer::{self, TransferTracker};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Instant;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;

fn temp_test_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "crossxfer-test-{tag}-{}",
        crate::config::generate_id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[test]
fn test_path_sanitization_blocks_traversal() {
    assert!(transfer::sanitize_relative_path("../secret").is_err());
    assert!(transfer::sanitize_relative_path("a/../../secret").is_err());
    assert!(transfer::sanitize_relative_path("/etc/passwd").is_err());
    assert!(transfer::sanitize_relative_path("..\\windows\\system32").is_err());
    assert!(transfer::sanitize_relative_path("").is_err());
    assert_eq!(
        transfer::sanitize_relative_path("photos/trip/img.jpg")
            .unwrap()
            .to_string_lossy(),
        "photos/trip/img.jpg"
    );
    assert_eq!(
        transfer::sanitize_relative_path("./report.pdf")
            .unwrap()
            .to_string_lossy(),
        "report.pdf"
    );
}

#[test]
fn test_byte_range_parsing() {
    assert_eq!(transfer::parse_byte_range("bytes=0-99", 1000), Some((0, 99)));
    assert_eq!(transfer::parse_byte_range("bytes=500-", 1000), Some((500, 999)));
    assert_eq!(transfer::parse_byte_range("bytes=-100", 1000), Some((900, 999)));
    assert_eq!(transfer::parse_byte_range("bytes=0-5000", 1000), Some((0, 999)));
    assert_eq!(transfer::parse_byte_range("bytes=1000-", 1000), None);
    assert_eq!(transfer::parse_byte_range("bytes=200-100", 1000), None);
    assert_eq!(transfer::parse_byte_range("bytes=0-0", 0), None);
}

#[test]
fn test_qr_svg_and_pin_format() {
    let pin = crate::config::generate_pin();
    assert_eq!(pin.len(), 6);
    assert!(pin.chars().all(|c| c.is_ascii_digit()));

    let svg = network::render_qr_svg("http://192.168.2.1:47830/?token=abcdef");
    assert!(svg.contains("<svg"), "QR SVG should contain <svg tag");
    assert!(svg.contains("</svg>"));
}

#[tokio::test]
async fn test_atomic_stream_write_and_sha256_mismatch() {
    let dir = temp_test_dir("atomic");
    let target = dir.join("data.bin");
    let payload: Vec<u8> = (0..(512 * 1024)).map(|i| (i % 251) as u8).collect();

    use sha2::{Digest, Sha256};
    let expected = transfer::hex_encode(&Sha256::digest(&payload));

    let (bytes, got_sha, verified) = transfer::write_stream_atomic(
        Cursor::new(&payload),
        &target,
        0,
        true,
        Some(&expected),
        true,
        None,
    )
    .await
    .expect("valid write should succeed");

    assert_eq!(bytes, payload.len() as u64);
    assert_eq!(got_sha.as_deref(), Some(expected.as_str()));
    assert_eq!(verified, Some(true));
    assert!(!transfer::part_path_for(&target).exists());

    // Mismatched hash must fail and clean up partial file
    let bad_target = dir.join("bad.bin");
    let err = transfer::write_stream_atomic(
        Cursor::new(&payload),
        &bad_target,
        0,
        true,
        Some("0000000000000000000000000000000000000000000000000000000000000000"),
        true,
        None,
    )
    .await;
    assert!(err.is_err());
    assert!(!bad_target.exists());
    assert!(!transfer::part_path_for(&bad_target).exists());

    let _ = fs::remove_dir_all(&dir).await;
}

#[tokio::test]
async fn test_resumable_chunked_upload() {
    let dir = temp_test_dir("resume");
    let target = dir.join("video.mp4");
    let payload: Vec<u8> = (0..(1024 * 1024)).map(|i| ((i * 37) & 0xff) as u8).collect();
    let split = 400_000usize;

    use sha2::{Digest, Sha256};
    let expected = transfer::hex_encode(&Sha256::digest(&payload));

    // Chunk 1
    let (n1, sha1, _) = transfer::write_stream_atomic(
        Cursor::new(&payload[..split]),
        &target,
        0,
        false,
        None,
        true,
        None,
    )
    .await
    .expect("chunk 1 failed");
    assert_eq!(n1, split as u64);
    assert!(sha1.is_none());
    assert!(!target.exists());
    assert!(transfer::part_path_for(&target).exists());

    // Chunk 2 (resumed from split)
    let (n2, sha2, verified) = transfer::write_stream_atomic(
        Cursor::new(&payload[split..]),
        &target,
        split as u64,
        true,
        Some(&expected),
        true,
        None,
    )
    .await
    .expect("chunk 2 resume failed");
    assert_eq!(n2, payload.len() as u64);
    assert_eq!(sha2.as_deref(), Some(expected.as_str()));
    assert_eq!(verified, Some(true));
    assert!(target.exists());
    assert!(!transfer::part_path_for(&target).exists());

    let _ = fs::remove_dir_all(&dir).await;
}

#[tokio::test]
async fn test_end_to_end_http_auth_upload_range_download_and_bench() {
    let server_dir = temp_test_dir("srv");
    let client_dir = temp_test_dir("cli");

    let cfg = AppConfig::new(
        server_dir.clone(),
        0,
        Some("TestMac".into()),
        Some("123456".into()),
        true,
        true,
    );
    let token = cfg.token.clone();
    let state = AppState {
        config: cfg,
        tracker: TransferTracker::new(),
        peers: Arc::new(RwLock::new(HashMap::new())),
        started_at: Instant::now(),
    };
    let app = server::build_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let url = format!("http://{addr}");

    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // 1. Force-auth check rejects unauthorized request with 401
    let mut sock = TcpStream::connect(addr).await.unwrap();
    sock.write_all(
        b"GET /api/files HTTP/1.1\r\nHost: 192.168.2.1\r\nX-CrossXfer-Force-Auth: 1\r\nConnection: close\r\n\r\n",
    )
    .await
    .unwrap();
    let mut resp = String::new();
    sock.read_to_string(&mut resp).await.unwrap();
    assert!(
        resp.starts_with("HTTP/1.1 401"),
        "expected 401 unauthorized, got: {}",
        resp.lines().next().unwrap_or("")
    );

    // 2. Upload 4 MB payload via client::send_file using token auth
    let src = client_dir.join("movie_clip.bin");
    let payload: Vec<u8> = (0usize..(4 * 1024 * 1024))
        .map(|i| ((i.wrapping_mul(73)) ^ (i >> 5)) as u8)
        .collect();
    fs::write(&src, &payload).await.unwrap();
    let sent_msg = client::send_file(&url, &src, Some(&token))
        .await
        .expect("send_file failed");
    assert!(sent_msg.contains("SHA-256 verified"));

    // 3. Partial Range download returns 206 with exact slice
    let mut sock = TcpStream::connect(addr).await.unwrap();
    sock.write_all(
        format!(
            "GET /api/download?path=movie_clip.bin&token={token} HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=100-1099\r\nConnection: close\r\n\r\n"
        )
        .as_bytes(),
    )
    .await
    .unwrap();
    let mut range_buf = Vec::new();
    sock.read_to_end(&mut range_buf).await.unwrap();
    let split_pos = range_buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let head = String::from_utf8_lossy(&range_buf[..split_pos]);
    let body = &range_buf[split_pos + 4..];
    assert!(head.starts_with("HTTP/1.1 206"), "expected 206, got: {head}");
    assert_eq!(body.len(), 1000);
    assert_eq!(body, &payload[100..1100]);

    // 4. Full download via client::receive_file matches byte-for-byte
    let dest = client_dir.join("received.bin");
    client::receive_file(&url, "movie_clip.bin", &dest, Some("123456"))
        .await
        .expect("receive_file with PIN failed");
    let got = fs::read(&dest).await.unwrap();
    assert_eq!(got, payload);

    // 5. Path traversal attempt is rejected with 400
    let mut sock = TcpStream::connect(addr).await.unwrap();
    sock.write_all(
        format!(
            "GET /api/download?path=../../etc/passwd&token={token} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        )
        .as_bytes(),
    )
    .await
    .unwrap();
    let mut trav_resp = String::new();
    sock.read_to_string(&mut trav_resp).await.unwrap();
    assert!(trav_resp.starts_with("HTTP/1.1 400"));

    // 6. Built-in 8 MB benchmark passes
    let bench = server::run_internal_benchmark(8 * 1024 * 1024)
        .await
        .expect("benchmark failed");
    assert_eq!(bench["ok"], true);

    handle.abort();
    let _ = fs::remove_dir_all(&server_dir).await;
    let _ = fs::remove_dir_all(&client_dir).await;
}

#[tokio::test]
async fn test_usb_discovery_does_not_panic() {
    let _ = crate::usb::list_all_devices().await;
}

#[tokio::test]
async fn test_local_browse_and_home_boundary() {
    let server_dir = temp_test_dir("fm");
    let cfg = AppConfig::new(
        server_dir.clone(),
        0,
        Some("TestMac".into()),
        Some("123456".into()),
        true,
        true,
    );
    let state = AppState {
        config: cfg,
        tracker: TransferTracker::new(),
        peers: Arc::new(RwLock::new(HashMap::new())),
        started_at: Instant::now(),
    };
    let app = server::build_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    // Reject browsing outside $HOME (e.g. /etc)
    let mut sock = TcpStream::connect(addr).await.unwrap();
    sock.write_all(
        b"GET /api/local/browse?path=/etc HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    )
    .await
    .unwrap();
    let mut resp = String::new();
    sock.read_to_string(&mut resp).await.unwrap();
    assert!(
        resp.starts_with("HTTP/1.1 400"),
        "expected 400 for /etc outside HOME, got: {}",
        resp.lines().next().unwrap_or("")
    );

    // Reject non-loopback access to /api/local/browse
    let mut sock = TcpStream::connect(addr).await.unwrap();
    sock.write_all(
        b"GET /api/local/browse HTTP/1.1\r\nHost: 192.168.2.1\r\nConnection: close\r\n\r\n",
    )
    .await
    .unwrap();
    let mut resp2 = String::new();
    sock.read_to_string(&mut resp2).await.unwrap();
    assert!(resp2.starts_with("HTTP/1.1 403"));

    // Allow loopback browsing $HOME
    let mut sock = TcpStream::connect(addr).await.unwrap();
    let home = std::env::var("HOME").unwrap_or_default();
    let req = format!(
        "GET /api/local/browse?path={home} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    );
    sock.write_all(req.as_bytes()).await.unwrap();
    let mut resp3 = String::new();
    sock.read_to_string(&mut resp3).await.unwrap();
    assert!(resp3.starts_with("HTTP/1.1 200"));
    assert!(resp3.contains("\"places\""));
    assert!(resp3.contains("\"entries\""));

    handle.abort();
    let _ = fs::remove_dir_all(&server_dir).await;
}
