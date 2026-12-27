use crate::transfer::{self, TransferTracker};
use crate::usb::{UsbBackend, UsbBrowseResponse, UsbDeviceSummary, UsbEntry, UsbStorageInfo};
use std::path::Path;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Instant;
use tokio::process::Command;

/// Locate `adb` binary across PATH and common macOS/Homebrew Android SDK locations.
pub fn find_adb() -> Option<PathBuf> {
    if let Ok(out) = std::process::Command::new("which")
        .arg("adb")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
    {
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() && Path::new(&p).is_file() {
                return Some(PathBuf::from(p));
            }
        }
    }
    let candidates = [
        "/opt/homebrew/share/android-commandlinetools/platform-tools/adb",
        "/opt/homebrew/bin/adb",
        "/usr/local/bin/adb",
        "/usr/local/share/android-commandlinetools/platform-tools/adb",
    ];
    for c in candidates {
        if Path::new(c).is_file() {
            return Some(PathBuf::from(c));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let sdk = PathBuf::from(home).join("Library/Android/sdk/platform-tools/adb");
        if sdk.is_file() {
            return Some(sdk);
        }
    }
    None
}

pub async fn list_devices() -> Vec<UsbDeviceSummary> {
    let Some(adb) = find_adb() else {
        return Vec::new();
    };
    let output = match Command::new(&adb)
        .args(["devices", "-l"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .await
    {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };

    let text = String::from_utf8_lossy(&output.stdout);
    let mut list = Vec::new();
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };
        let mut model = None;
        for kv in parts {
            if let Some(m) = kv.strip_prefix("model:") {
                model = Some(m.replace('_', " "));
            }
        }
        let status = match state {
            "device" => "ready".to_string(),
            "unauthorized" => "needs_trust".to_string(),
            other => other.to_string(),
        };
        let note = if state == "unauthorized" {
            Some("Unlock your Android phone and tap Allow USB Debugging.".into())
        } else {
            Some("Turbo ADB mode active (high-speed USB transfers).".into())
        };
        list.push(UsbDeviceSummary {
            id: format!("adb:{serial}"),
            backend: UsbBackend::AndroidAdb,
            name: model.unwrap_or_else(|| format!("Android ({serial})")),
            manufacturer: "Android (ADB)".into(),
            serial: Some(serial.to_string()),
            link_speed: Some("ADB Turbo".into()),
            status,
            note,
            location_id: None,
        });
    }
    list
}

pub async fn browse(serial: &str, path: &str) -> Result<UsbBrowseResponse, String> {
    let adb = find_adb().ok_or_else(|| "ADB binary not found on this Mac".to_string())?;
    let safe_path = if path.trim().is_empty() {
        "/sdcard"
    } else {
        path.trim()
    };

    // Shell-safe quoting via single quotes
    let escaped = safe_path.replace('\'', "'\\''");
    let cmd = format!("ls -la '{escaped}'");
    let out = Command::new(&adb)
        .args(["-s", serial, "shell", &cmd])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("ADB browse failed: {e}"))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("ADB error: {}", err.trim()));
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut entries = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("total ") {
            continue;
        }
        // Standard toybox `ls -la`: perms links user group size date time name...
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 8 {
            continue;
        }
        let perms = cols[0];
        let is_dir = perms.starts_with('d');
        let is_link = perms.starts_with('l');
        let size: u64 = if is_dir {
            0
        } else {
            cols[4].parse().unwrap_or(0)
        };
        let raw_name = cols[7..].join(" ");
        let name = if is_link {
            raw_name
                .split(" -> ")
                .next()
                .unwrap_or(&raw_name)
                .to_string()
        } else {
            raw_name
        };
        if name == "." || name == ".." {
            continue;
        }
        let full = if safe_path.ends_with('/') {
            format!("{safe_path}{name}")
        } else {
            format!("{safe_path}/{name}")
        };
        entries.push(UsbEntry {
            id: full.clone(),
            name,
            path: full,
            is_dir,
            size,
            modified_epoch: None,
        });
    }

    entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });

    Ok(UsbBrowseResponse {
        device_id: format!("adb:{serial}"),
        backend: UsbBackend::AndroidAdb,
        storage_id: "/sdcard".into(),
        path: safe_path.to_string(),
        storages: vec![UsbStorageInfo {
            id: "/sdcard".into(),
            label: "Internal Shared Storage".into(),
            total_bytes: 0,
            free_bytes: 0,
            writable: true,
        }],
        entries,
    })
}

pub async fn pull_file(
    serial: &str,
    remote_path: &str,
    local_dest: &Path,
    tracker: Option<(&TransferTracker, &str)>,
) -> Result<(u64, String), String> {
    let adb = find_adb().ok_or_else(|| "ADB binary not found".to_string())?;
    if let Some(parent) = local_dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Failed to create destination folder: {e}"))?;
    }
    let part = transfer::part_path_for(local_dest);
    let started = Instant::now();
    let out = Command::new(&adb)
        .args([
            "-s",
            serial,
            "pull",
            remote_path,
            part.to_string_lossy().as_ref(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("ADB pull failed: {e}"))?;

    if !out.status.success() {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(format!(
            "ADB pull error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    let size = tokio::fs::metadata(&part)
        .await
        .map(|m| m.len())
        .unwrap_or(0);
    let hash = transfer::sha256_file(&part).await?;
    tokio::fs::rename(&part, local_dest)
        .await
        .map_err(|e| format!("Atomic commit failed: {e}"))?;

    if let Some((trk, id)) = tracker {
        trk.complete(id, size, started.elapsed(), Some(hash.clone()), Some(true))
            .await;
    }
    Ok((size, hash))
}

pub async fn push_file(
    serial: &str,
    local_src: &Path,
    remote_dir: &str,
    remote_name: &str,
    tracker: Option<(&TransferTracker, &str)>,
) -> Result<u64, String> {
    let adb = find_adb().ok_or_else(|| "ADB binary not found".to_string())?;
    let dir = if remote_dir.trim().is_empty() {
        "/sdcard/Download"
    } else {
        remote_dir.trim()
    };
    let remote_target = if dir.ends_with('/') {
        format!("{dir}{remote_name}")
    } else {
        format!("{dir}/{remote_name}")
    };
    let size = tokio::fs::metadata(local_src)
        .await
        .map(|m| m.len())
        .unwrap_or(0);
    let started = Instant::now();
    let out = Command::new(&adb)
        .args([
            "-s",
            serial,
            "push",
            local_src.to_string_lossy().as_ref(),
            &remote_target,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("ADB push failed: {e}"))?;

    if !out.status.success() {
        return Err(format!(
            "ADB push error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    if let Some((trk, id)) = tracker {
        trk.complete(id, size, started.elapsed(), None, Some(true))
            .await;
    }
    Ok(size)
}

pub async fn create_folder(serial: &str, parent_dir: &str, name: &str) -> Result<(), String> {
    let adb = find_adb().ok_or_else(|| "ADB binary not found".to_string())?;
    let base = if parent_dir.trim().is_empty() {
        "/sdcard"
    } else {
        parent_dir.trim()
    };
    let target = if base.ends_with('/') {
        format!("{base}{name}")
    } else {
        format!("{base}/{name}")
    };
    let escaped = target.replace('\'', "'\\''");
    let out = Command::new(&adb)
        .args(["-s", serial, "shell", &format!("mkdir -p '{escaped}'")])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("ADB mkdir failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ADB mkdir error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

pub async fn delete_entry(serial: &str, remote_path: &str) -> Result<(), String> {
    let adb = find_adb().ok_or_else(|| "ADB binary not found".to_string())?;
    let escaped = remote_path.trim().replace('\'', "'\\''");
    let out = Command::new(&adb)
        .args(["-s", serial, "shell", &format!("rm -rf '{escaped}'")])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| format!("ADB delete failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ADB delete error: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}
