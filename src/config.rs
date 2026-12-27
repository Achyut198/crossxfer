use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

pub const DEFAULT_PORT: u16 = 47830;
pub const DISCOVERY_PORT: u16 = 47831;
pub const APP_NAME: &str = "CrossXfer";

#[derive(Clone)]
pub struct AppConfig {
    pub shared_dir: Arc<RwLock<PathBuf>>,
    pub port: u16,
    pub device_name: String,
    pub pin: Arc<RwLock<String>>,
    pub token: String,
    pub require_auth: bool,
    pub verify_sha256: bool,
}

impl AppConfig {
    pub fn new(
        shared_dir: PathBuf,
        port: u16,
        device_name: Option<String>,
        pin: Option<String>,
        require_auth: bool,
        verify_sha256: bool,
    ) -> Self {
        let _ = std::fs::create_dir_all(&shared_dir);
        let shared_dir = std::fs::canonicalize(&shared_dir).unwrap_or(shared_dir);
        let pin = pin.unwrap_or_else(generate_pin);
        let token = generate_token(12);
        let device_name = device_name.unwrap_or_else(detect_device_name);

        Self {
            shared_dir: Arc::new(RwLock::new(shared_dir)),
            port,
            device_name,
            pin: Arc::new(RwLock::new(pin)),
            token,
            require_auth,
            verify_sha256,
        }
    }

    pub async fn current_dir(&self) -> PathBuf {
        self.shared_dir.read().await.clone()
    }

    pub async fn current_pin(&self) -> String {
        self.pin.read().await.clone()
    }

    pub async fn rotate_pin(&self) -> String {
        let new_pin = generate_pin();
        *self.pin.write().await = new_pin.clone();
        new_pin
    }

    pub async fn is_authorized(&self, query_token: Option<&str>, header_token: Option<&str>, query_pin: Option<&str>) -> bool {
        if !self.require_auth {
            return true;
        }
        let provided_token = header_token.or(query_token);
        if let Some(t) = provided_token {
            if constant_time_eq(t.as_bytes(), self.token.as_bytes()) {
                return true;
            }
        }
        if let Some(p) = query_pin.or(header_token) {
            let current = self.pin.read().await;
            if constant_time_eq(p.trim().as_bytes(), current.as_bytes()) {
                return true;
            }
        }
        false
    }
}

pub fn default_transfer_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join("Downloads").join("CrossXfer");
        return p;
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(profile).join("Downloads").join("CrossXfer");
        return p;
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn detect_device_name() -> String {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("scutil")
            .args(["--get", "ComputerName"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return s;
                }
            }
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME").or_else(|_| std::env::var("COMPUTERNAME")) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "CrossXfer-Device".to_string()
}

pub fn random_bytes(len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    #[cfg(unix)]
    if let Ok(mut f) = File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf;
        }
    }
    // Fallback entropy mixer for non-Unix platforms without /dev/urandom
    use sha2::{Digest, Sha256};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(nanos.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let digest = hasher.finalize();
    for (i, b) in buf.iter_mut().enumerate() {
        *b = digest[i % digest.len()] ^ ((i as u8).wrapping_mul(31));
    }
    buf
}

pub fn generate_pin() -> String {
    let bytes = random_bytes(4);
    let num = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) % 1_000_000;
    format!("{num:06}")
}

pub fn generate_token(byte_len: usize) -> String {
    let bytes = random_bytes(byte_len);
    let mut out = String::with_capacity(byte_len * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn generate_id() -> String {
    generate_token(8)
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
