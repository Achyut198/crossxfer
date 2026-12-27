use crate::transfer::TransferTracker;
#[cfg(feature = "usb-ios")]
use crate::usb::{UsbBackend, UsbEntry, UsbStorageInfo};
use crate::usb::{UsbBrowseResponse, UsbDeviceSummary};
use std::path::Path;

#[cfg(feature = "usb-ios")]
mod inner {
    use super::*;
    use crate::transfer;
    use idevice::afc::{opcode::AfcFopenMode, AfcClient};
    use idevice::usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection};
    use idevice::IdeviceService;
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use tokio::fs::{self, File};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const APP_LABEL: &str = "CrossXfer";

    pub async fn list_devices() -> Vec<UsbDeviceSummary> {
        let mut mux = match UsbmuxdConnection::default().await {
            Ok(m) => m,
            Err(_) => return Vec::new(),
        };
        let devs = match mux.get_devices().await {
            Ok(d) => d,
            Err(_) => return Vec::new(),
        };
        let mut out = Vec::new();
        for d in devs {
            if !matches!(d.connection_type, Connection::Usb) {
                continue;
            }
            let paired = mux.get_pair_record(&d.udid).await.is_ok();
            let status = if paired { "ready" } else { "needs_trust" }.to_string();
            let note = if paired {
                Some("Pure-Rust AFC over macOS usbmuxd (accesses DCIM, Downloads, Media).".into())
            } else {
                Some(
                    "Unlock iPhone/iPad and tap 'Trust This Computer' to enable USB transfers."
                        .into(),
                )
            };
            out.push(UsbDeviceSummary {
                id: format!("ios:{}", d.udid),
                backend: UsbBackend::IphoneAfc,
                name: format!("iPhone/iPad ({})", &d.udid[..d.udid.len().min(8)]),
                manufacturer: "Apple".into(),
                serial: Some(d.udid),
                link_speed: Some("USB / usbmuxd".into()),
                status,
                note,
                location_id: None,
            });
        }
        out
    }

    async fn connect_afc(udid: &str) -> Result<AfcClient, String> {
        let mut mux = UsbmuxdConnection::default()
            .await
            .map_err(|e| format!("Cannot reach macOS usbmuxd: {e}"))?;
        let dev = mux
            .get_device(udid)
            .await
            .map_err(|e| format!("iPhone/iPad not found on USB: {e}"))?;
        let provider = dev.to_provider(UsbmuxdAddr::default(), APP_LABEL);
        AfcClient::connect(&provider).await.map_err(|e| {
            format!("AFC connect failed (unlock your iPhone and tap 'Trust This Computer'): {e}")
        })
    }

    pub async fn browse(udid: &str, path: &str) -> Result<UsbBrowseResponse, String> {
        let mut afc = connect_afc(udid).await?;
        let clean = if path.trim().is_empty() || !path.starts_with('/') {
            "/"
        } else {
            path.trim()
        };

        let dev_info = afc.get_device_info().await.ok();
        let (total_bytes, free_bytes) = dev_info
            .map(|i| (i.total_bytes as u64, i.free_bytes as u64))
            .unwrap_or((0, 0));

        let names = afc
            .list_dir(clean)
            .await
            .map_err(|e| format!("AFC list_dir failed for '{clean}': {e}"))?;

        let mut entries = Vec::new();
        for name in names {
            if name == "." || name == ".." {
                continue;
            }
            let full = if clean == "/" {
                format!("/{name}")
            } else {
                format!("{}/{name}", clean.trim_end_matches('/'))
            };
            let info = afc.get_file_info(&full).await.ok();
            let is_dir = info
                .as_ref()
                .map(|i| i.st_ifmt == "S_IFDIR")
                .unwrap_or(false);
            let size = info
                .as_ref()
                .map(|i| if is_dir { 0 } else { i.size as u64 })
                .unwrap_or(0);
            let modified_epoch = info.map(|i| i.modified.and_utc().timestamp());
            entries.push(UsbEntry {
                id: full.clone(),
                name,
                path: full,
                is_dir,
                size,
                modified_epoch,
            });
        }

        entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        Ok(UsbBrowseResponse {
            device_id: format!("ios:{udid}"),
            backend: UsbBackend::IphoneAfc,
            storage_id: "/".into(),
            path: clean.to_string(),
            storages: vec![UsbStorageInfo {
                id: "/".into(),
                label: "iPhone Media & Files (AFC)".into(),
                total_bytes,
                free_bytes,
                writable: true,
            }],
            entries,
        })
    }

    pub async fn pull_file(
        udid: &str,
        remote_path: &str,
        local_dest: &Path,
        tracker: Option<(&TransferTracker, &str)>,
    ) -> Result<(u64, String), String> {
        let mut afc = connect_afc(udid).await?;
        let info = afc
            .get_file_info(remote_path)
            .await
            .map_err(|e| format!("AFC stat failed: {e}"))?;
        let expected_size = info.size as u64;

        let mut remote = afc
            .open(remote_path, AfcFopenMode::RdOnly)
            .await
            .map_err(|e| format!("AFC open failed: {e}"))?;

        if let Some(parent) = local_dest.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("Create dir failed: {e}"))?;
        }
        let part = transfer::part_path_for(local_dest);
        let mut out_file = File::create(&part)
            .await
            .map_err(|e| format!("Create temp file failed: {e}"))?;

        let started = Instant::now();
        let mut last_report = Instant::now();
        let mut copied: u64 = 0;
        let mut hasher = Sha256::new();
        let chunk_size: usize = 256 * 1024;

        loop {
            let chunk = match remote.read_n(chunk_size).await {
                Ok(c) => c,
                Err(e) => {
                    drop(out_file);
                    let _ = fs::remove_file(&part).await;
                    return Err(format!("AFC read failed: {e}"));
                }
            };
            if chunk.is_empty() {
                break;
            }
            out_file
                .write_all(&chunk)
                .await
                .map_err(|e| format!("Disk write error: {e}"))?;
            hasher.update(&chunk);
            copied += chunk.len() as u64;
            if let Some((trk, id)) = tracker {
                if last_report.elapsed().as_millis() >= 120 {
                    trk.update_progress(id, copied, started.elapsed()).await;
                    last_report = Instant::now();
                }
            }
            if expected_size > 0 && copied >= expected_size {
                break;
            }
        }
        let _ = remote.close().await;
        out_file
            .flush()
            .await
            .map_err(|e| format!("Flush error: {e}"))?;
        drop(out_file);

        let hash = transfer::hex_encode(&hasher.finalize());
        fs::rename(&part, local_dest)
            .await
            .map_err(|e| format!("Atomic commit failed: {e}"))?;

        if let Some((trk, id)) = tracker {
            trk.complete(id, copied, started.elapsed(), Some(hash.clone()), Some(true))
                .await;
        }
        Ok((copied, hash))
    }

    pub async fn push_file(
        udid: &str,
        local_src: &Path,
        remote_dir: &str,
        remote_name: &str,
        tracker: Option<(&TransferTracker, &str)>,
    ) -> Result<u64, String> {
        let mut afc = connect_afc(udid).await?;
        let dir = if remote_dir.trim().is_empty() {
            "/Downloads"
        } else {
            remote_dir.trim()
        };
        let remote_path = if dir == "/" {
            format!("/{remote_name}")
        } else {
            format!("{}/{remote_name}", dir.trim_end_matches('/'))
        };

        let mut src = File::open(local_src)
            .await
            .map_err(|e| format!("Open source failed: {e}"))?;
        let mut remote = afc
            .open(&remote_path, AfcFopenMode::WrOnly)
            .await
            .map_err(|e| format!("AFC open for write failed: {e}"))?;

        let started = Instant::now();
        let mut last_report = Instant::now();
        let mut written: u64 = 0;
        let mut buf = vec![0u8; 256 * 1024];

        loop {
            let n = src
                .read(&mut buf)
                .await
                .map_err(|e| format!("Source read failed: {e}"))?;
            if n == 0 {
                break;
            }
            remote
                .write_entire(&buf[..n])
                .await
                .map_err(|e| format!("AFC write failed: {e}"))?;
            written += n as u64;
            if let Some((trk, id)) = tracker {
                if last_report.elapsed().as_millis() >= 120 {
                    trk.update_progress(id, written, started.elapsed()).await;
                    last_report = Instant::now();
                }
            }
        }
        let _ = remote.close().await;

        if let Some((trk, id)) = tracker {
            trk.complete(id, written, started.elapsed(), None, Some(true))
                .await;
        }
        Ok(written)
    }

    pub async fn create_folder(udid: &str, parent_dir: &str, name: &str) -> Result<(), String> {
        let mut afc = connect_afc(udid).await?;
        let dir = if parent_dir.trim().is_empty() {
            "/"
        } else {
            parent_dir.trim()
        };
        let target = if dir == "/" {
            format!("/{name}")
        } else {
            format!("{}/{name}", dir.trim_end_matches('/'))
        };
        afc.mk_dir(&target)
            .await
            .map_err(|e| format!("AFC mkdir failed: {e}"))
    }

    pub async fn delete_entry(udid: &str, remote_path: &str) -> Result<(), String> {
        let mut afc = connect_afc(udid).await?;
        afc.remove_all(remote_path)
            .await
            .map_err(|e| format!("AFC delete failed: {e}"))
    }
}

#[cfg(feature = "usb-ios")]
pub use inner::*;

#[cfg(not(feature = "usb-ios"))]
pub async fn list_devices() -> Vec<UsbDeviceSummary> {
    Vec::new()
}

#[cfg(not(feature = "usb-ios"))]
pub async fn browse(_: &str, _: &str) -> Result<UsbBrowseResponse, String> {
    Err("Built without usb-ios feature".into())
}

#[cfg(not(feature = "usb-ios"))]
pub async fn pull_file(
    _: &str,
    _: &str,
    _: &Path,
    _: Option<(&TransferTracker, &str)>,
) -> Result<(u64, String), String> {
    Err("Built without usb-ios feature".into())
}

#[cfg(not(feature = "usb-ios"))]
pub async fn push_file(
    _: &str,
    _: &Path,
    _: &str,
    _: &str,
    _: Option<(&TransferTracker, &str)>,
) -> Result<u64, String> {
    Err("Built without usb-ios feature".into())
}

#[cfg(not(feature = "usb-ios"))]
pub async fn create_folder(_: &str, _: &str, _: &str) -> Result<(), String> {
    Err("Built without usb-ios feature".into())
}

#[cfg(not(feature = "usb-ios"))]
pub async fn delete_entry(_: &str, _: &str) -> Result<(), String> {
    Err("Built without usb-ios feature".into())
}
