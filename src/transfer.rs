use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::fs::{self, File, OpenOptions};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::{broadcast, RwLock};

pub const CHUNK_SIZE: usize = 256 * 1024; // 256 KiB high-throughput streaming buffer
pub const PART_SUFFIX: &str = ".crossxfer.part";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified_epoch: u64,
    pub mime: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransferDirection {
    Upload,
    Download,
    UsbPull,
    UsbPush,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransferStatus {
    InProgress,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRecord {
    pub id: String,
    pub name: String,
    pub direction: TransferDirection,
    pub total_bytes: u64,
    pub transferred_bytes: u64,
    pub speed_mbps: f64,
    pub status: TransferStatus,
    pub sha256: Option<String>,
    pub verified: Option<bool>,
    pub error: Option<String>,
    pub started_epoch: u64,
    pub duration_ms: u64,
}

#[derive(Clone)]
pub struct TransferTracker {
    records: Arc<RwLock<HashMap<String, TransferRecord>>>,
    events: broadcast::Sender<TransferRecord>,
}

impl Default for TransferTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl TransferTracker {
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(256);
        Self {
            records: Arc::new(RwLock::new(HashMap::new())),
            events,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TransferRecord> {
        self.events.subscribe()
    }

    pub async fn start(
        &self,
        id: String,
        name: String,
        direction: TransferDirection,
        total_bytes: u64,
    ) -> TransferRecord {
        let rec = TransferRecord {
            id: id.clone(),
            name,
            direction,
            total_bytes,
            transferred_bytes: 0,
            speed_mbps: 0.0,
            status: TransferStatus::InProgress,
            sha256: None,
            verified: None,
            error: None,
            started_epoch: now_epoch(),
            duration_ms: 0,
        };
        self.records.write().await.insert(id, rec.clone());
        let _ = self.events.send(rec.clone());
        rec
    }

    pub async fn update_progress(
        &self,
        id: &str,
        transferred_bytes: u64,
        elapsed: std::time::Duration,
    ) {
        let mut map = self.records.write().await;
        if let Some(rec) = map.get_mut(id) {
            rec.transferred_bytes = transferred_bytes;
            if rec.total_bytes > 0 && transferred_bytes > rec.total_bytes {
                rec.total_bytes = transferred_bytes;
            }
            let secs = elapsed.as_secs_f64();
            if secs > 0.001 {
                rec.speed_mbps = (transferred_bytes as f64 / (1024.0 * 1024.0)) / secs;
            }
            rec.duration_ms = elapsed.as_millis() as u64;
            let _ = self.events.send(rec.clone());
        }
    }

    pub async fn complete(
        &self,
        id: &str,
        total_bytes: u64,
        elapsed: std::time::Duration,
        sha256: Option<String>,
        verified: Option<bool>,
    ) -> Option<TransferRecord> {
        let mut map = self.records.write().await;
        if let Some(rec) = map.get_mut(id) {
            rec.transferred_bytes = total_bytes;
            rec.total_bytes = total_bytes;
            rec.status = TransferStatus::Completed;
            rec.sha256 = sha256;
            rec.verified = verified;
            rec.duration_ms = elapsed.as_millis() as u64;
            let secs = elapsed.as_secs_f64().max(0.000_001);
            rec.speed_mbps = (total_bytes as f64 / (1024.0 * 1024.0)) / secs;
            let out = rec.clone();
            let _ = self.events.send(out.clone());
            return Some(out);
        }
        None
    }

    pub async fn fail(&self, id: &str, err: String, elapsed: std::time::Duration) {
        let mut map = self.records.write().await;
        if let Some(rec) = map.get_mut(id) {
            rec.status = TransferStatus::Failed;
            rec.error = Some(err);
            rec.duration_ms = elapsed.as_millis() as u64;
            let _ = self.events.send(rec.clone());
        }
    }

    pub async fn list(&self) -> Vec<TransferRecord> {
        let mut items: Vec<_> = self.records.read().await.values().cloned().collect();
        items.sort_by(|a, b| b.started_epoch.cmp(&a.started_epoch));
        items.truncate(100);
        items
    }
}

pub fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Strictly sanitize a relative filename or subpath so it can never escape the shared root.
pub fn sanitize_relative_path(raw: &str) -> Result<PathBuf, String> {
    let cleaned = raw.trim().replace('\\', "/");
    if cleaned.is_empty() {
        return Err("Empty filename".into());
    }
    let mut out = PathBuf::new();
    for comp in Path::new(&cleaned).components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.is_empty() || s == "." || s == ".." || s.contains('\0') {
                    return Err("Invalid path segment".into());
                }
                out.push(seg);
            }
            Component::CurDir => continue,
            Component::RootDir | Component::ParentDir | Component::Prefix(_) => {
                return Err("Path traversal is not allowed".into());
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err("Invalid filename".into());
    }
    Ok(out)
}

/// Safely resolve a path inside `root`, rejecting traversal attempts and symlinks escaping `root`.
pub fn resolve_safe_path(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let rel = sanitize_relative_path(raw)?;
    let candidate = root.join(&rel);
    if candidate.exists() {
        let canon_root = std::fs::canonicalize(root).map_err(|e| format!("Root error: {e}"))?;
        let canon_target =
            std::fs::canonicalize(&candidate).map_err(|e| format!("Path error: {e}"))?;
        if !canon_target.starts_with(&canon_root) {
            return Err("Access outside shared directory denied".into());
        }
        return Ok(canon_target);
    }
    Ok(candidate)
}

/// Return the `.crossxfer.part` temporary path for atomic writes.
pub fn part_path_for(target: &Path) -> PathBuf {
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("transfer");
    target.with_file_name(format!("{file_name}{PART_SUFFIX}"))
}

/// Write a streaming reader atomically into `target` with optional resume offset and SHA-256 verification.
pub async fn write_stream_atomic<R>(
    mut reader: R,
    target: &Path,
    offset: u64,
    is_final_chunk: bool,
    expected_sha256: Option<&str>,
    compute_hash: bool,
    tracker: Option<(&TransferTracker, &str)>,
) -> Result<(u64, Option<String>, Option<bool>), String>
where
    R: AsyncRead + Unpin,
{
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Failed to create parent directory: {e}"))?;
    }

    let part_path = part_path_for(target);
    let mut file: File = if offset == 0 {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&part_path)
            .await
            .map_err(|e| format!("Failed to open temp file: {e}"))?
    } else {
        let existing_len = fs::metadata(&part_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        if offset > existing_len {
            return Err(format!(
                "Resume offset {offset} exceeds existing partial size {existing_len}"
            ));
        }
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .open(&part_path)
            .await
            .map_err(|e| format!("Failed to reopen temp file: {e}"))?;
        f.seek(SeekFrom::Start(offset))
            .await
            .map_err(|e| format!("Failed to seek to offset {offset}: {e}"))?;
        f.set_len(offset)
            .await
            .map_err(|e| format!("Failed to truncate partial tail: {e}"))?;
        f
    };

    let started = Instant::now();
    let mut last_report = Instant::now();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut written: u64 = 0;

    // Only hash inline on fresh single-shot uploads; for resumed uploads we hash the full file once finalized.
    let mut inline_hasher = if compute_hash && offset == 0 && is_final_chunk {
        Some(Sha256::new())
    } else {
        None
    };

    loop {
        let n = reader
            .read(&mut buf)
            .await
            .map_err(|e| format!("Read stream failed: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .await
            .map_err(|e| format!("Disk write failed: {e}"))?;
        if let Some(h) = inline_hasher.as_mut() {
            h.update(&buf[..n]);
        }
        written += n as u64;

        if let Some((trk, id)) = tracker {
            if last_report.elapsed().as_millis() >= 120 {
                trk.update_progress(id, offset + written, started.elapsed())
                    .await;
                last_report = Instant::now();
            }
        }
    }

    file.flush()
        .await
        .map_err(|e| format!("Flush failed: {e}"))?;
    drop(file);

    let total_size = offset + written;

    if !is_final_chunk {
        return Ok((total_size, None, None));
    }

    let computed_sha = if let Some(h) = inline_hasher {
        Some(hex_encode(&h.finalize()))
    } else if compute_hash || expected_sha256.is_some() {
        Some(sha256_file(&part_path).await?)
    } else {
        None
    };

    let verified = match (expected_sha256, computed_sha.as_deref()) {
        (Some(exp), Some(got)) => {
            let ok = exp.trim().eq_ignore_ascii_case(got);
            if !ok {
                let _ = fs::remove_file(&part_path).await;
                return Err(format!("SHA-256 mismatch: expected {exp}, got {got}"));
            }
            Some(true)
        }
        (None, Some(_)) => Some(true),
        _ => None,
    };

    // Atomic rename into final path
    fs::rename(&part_path, target)
        .await
        .map_err(|e| format!("Atomic commit failed: {e}"))?;

    Ok((total_size, computed_sha, verified))
}

pub async fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = File::open(path)
        .await
        .map_err(|e| format!("Open for hash failed: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    loop {
        let n = f
            .read(&mut buf)
            .await
            .map_err(|e| format!("Read for hash failed: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex_encode(&hasher.finalize()))
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

pub async fn list_shared_files(root: &Path, subpath: Option<&str>) -> Result<Vec<FileEntry>, String> {
    let dir = match subpath {
        Some(s) if !s.trim().is_empty() && s.trim() != "." && s.trim() != "/" => {
            resolve_safe_path(root, s)?
        }
        _ => root.to_path_buf(),
    };
    let canon_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut entries = Vec::new();
    let mut rd = fs::read_dir(&dir)
        .await
        .map_err(|e| format!("Failed to read directory: {e}"))?;
    while let Some(entry) = rd
        .next_entry()
        .await
        .map_err(|e| format!("Read dir entry error: {e}"))?
    {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(PART_SUFFIX) || name == ".DS_Store" {
            continue;
        }
        let meta = match entry.metadata().await {
            Ok(m) => m,
            Err(_) => continue,
        };
        let path = entry.path();
        let rel = path
            .strip_prefix(&canon_root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let modified_epoch = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        entries.push(FileEntry {
            mime: if meta.is_dir() {
                "inode/directory".into()
            } else {
                guess_mime(&name).into()
            },
            name,
            path: rel,
            size: if meta.is_dir() { 0 } else { meta.len() },
            modified_epoch,
            is_dir: meta.is_dir(),
        });
    }
    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
    Ok(entries)
}

pub fn guess_mime(name: &str) -> &'static str {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" | "heif" => "image/heic",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "flac" => "audio/flac",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "gz" => "application/gzip",
        "7z" => "application/x-7z-compressed",
        "txt" | "md" | "log" | "csv" => "text/plain; charset=utf-8",
        "json" => "application/json",
        "html" | "htm" => "text/html; charset=utf-8",
        "apk" => "application/vnd.android.package-archive",
        "ipa" => "application/octet-stream",
        "dmg" => "application/x-apple-diskimage",
        "exe" => "application/vnd.microsoft.portable-executable",
        _ => "application/octet-stream",
    }
}

/// Parse an HTTP `Range: bytes=start-end` header against a file of `total_size`.
pub fn parse_byte_range(header: &str, total_size: u64) -> Option<(u64, u64)> {
    let trimmed = header.trim();
    let rest = trimmed.strip_prefix("bytes=")?;
    let (start_s, end_s) = rest.split_once('-')?;
    if total_size == 0 {
        return None;
    }
    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_size.saturating_sub(suffix);
        return Some((start, total_size - 1));
    }
    let start: u64 = start_s.parse().ok()?;
    if start >= total_size {
        return None;
    }
    let end = if end_s.is_empty() {
        total_size - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_size - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{val:.2} {}", UNITS[idx])
    }
}
