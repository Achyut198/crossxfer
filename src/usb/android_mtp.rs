use crate::transfer::TransferTracker;
#[cfg(feature = "usb-mtp")]
use crate::usb::{UsbBackend, UsbEntry, UsbStorageInfo};
use crate::usb::{UsbBrowseResponse, UsbDeviceSummary};
use std::path::Path;

#[cfg(feature = "usb-mtp")]
mod inner {
    use super::*;
    use crate::transfer;
    use bytes::Bytes;
    use futures_util::stream;
    use mtp_rs::mtp::{ByteRange, MtpDevice, NewObjectInfo, ObjectHandle, StorageId};
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use tokio::fs::{self, File};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    pub fn list_devices() -> Vec<UsbDeviceSummary> {
        let Ok(list) = MtpDevice::list_devices() else {
            return Vec::new();
        };
        list.into_iter()
            .map(|d| {
                let id_key = format!("{:x}", d.location_id);
                let manufacturer = d.manufacturer.unwrap_or_else(|| "Android".into());
                let product = d.product.unwrap_or_else(|| "MTP Device".into());
                let name = if product.to_lowercase().contains(&manufacturer.to_lowercase()) {
                    product
                } else {
                    format!("{manufacturer} {product}")
                };
                let speed = d.speed.map(|s| format!("{s:?}"));
                UsbDeviceSummary {
                    id: format!("mtp:{id_key}"),
                    backend: UsbBackend::AndroidMtp,
                    name,
                    manufacturer,
                    serial: d.serial_number,
                    link_speed: speed,
                    status: "ready".into(),
                    note: Some(
                        "Pure-Rust MTP over native macOS IOKit (no USB Debugging needed).".into(),
                    ),
                    location_id: Some(d.location_id),
                }
            })
            .collect()
    }

    async fn open_device(loc_or_serial: &str) -> Result<MtpDevice, String> {
        if let Ok(loc) = u64::from_str_radix(loc_or_serial, 16) {
            if let Ok(dev) = MtpDevice::open_by_location(loc).await {
                return Ok(dev);
            }
        }
        MtpDevice::open_by_serial(loc_or_serial).await.map_err(|e| {
            format!("Failed to open Android MTP device (unlock phone & select File Transfer): {e}")
        })
    }

    fn parse_handle(raw: Option<&str>) -> Option<ObjectHandle> {
        let s = raw?.trim();
        if s.is_empty() || s == "/" || s == "root" || s == "0" {
            return None;
        }
        s.parse::<u64>().ok().map(ObjectHandle)
    }

    pub async fn browse(
        loc_or_serial: &str,
        storage_id: Option<&str>,
        path: Option<&str>,
    ) -> Result<UsbBrowseResponse, String> {
        let dev = open_device(loc_or_serial).await?;
        let storages = dev
            .storages()
            .await
            .map_err(|e| format!("Failed to list Android storages: {e}"))?;

        if storages.is_empty() {
            let _ = dev.close().await;
            return Err(
                "No accessible storage found. Unlock your Android phone and switch USB mode to 'File Transfer'."
                    .into(),
            );
        }

        let storage_summaries: Vec<UsbStorageInfo> = storages
            .iter()
            .map(|s| {
                let info = s.info();
                UsbStorageInfo {
                    id: info.id.0.to_string(),
                    label: if info.description.is_empty() {
                        format!("Storage {}", info.id.0)
                    } else {
                        info.description.clone()
                    },
                    total_bytes: info.total_capacity,
                    free_bytes: info.free_space,
                    writable: info.is_writable,
                }
            })
            .collect();

        let target_id: Option<StorageId> = storage_id
            .and_then(|s| s.parse::<u64>().ok())
            .map(StorageId);

        let storage = match target_id {
            Some(tid) => storages
                .iter()
                .find(|s| s.id() == tid)
                .unwrap_or(&storages[0]),
            None => &storages[0],
        };

        let parent = parse_handle(path);
        let objects = storage
            .list_objects(parent)
            .await
            .map_err(|e| format!("Failed to list MTP folder: {e}"))?;

        let mut entries: Vec<UsbEntry> = objects
            .into_iter()
            .map(|obj| {
                let is_dir = obj.is_folder();
                UsbEntry {
                    id: obj.handle.0.to_string(),
                    name: obj.filename,
                    path: obj.handle.0.to_string(),
                    is_dir,
                    size: obj.size,
                    modified_epoch: obj.modified.and_then(|d| d.to_unix_seconds()),
                }
            })
            .collect();

        entries.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        let selected_storage_id = storage.id().0.to_string();
        let cur_path = parent
            .map(|h| h.0.to_string())
            .unwrap_or_else(|| "root".into());
        let _ = dev.close().await;

        Ok(UsbBrowseResponse {
            device_id: format!("mtp:{loc_or_serial}"),
            backend: UsbBackend::AndroidMtp,
            storage_id: selected_storage_id,
            path: cur_path,
            storages: storage_summaries,
            entries,
        })
    }

    pub async fn pull_file(
        loc_or_serial: &str,
        storage_id: Option<&str>,
        handle_str: &str,
        local_dest: &Path,
        tracker: Option<(&TransferTracker, &str)>,
    ) -> Result<(u64, String), String> {
        let handle_num: u64 = handle_str
            .trim()
            .parse()
            .map_err(|_| format!("Invalid MTP object handle: {handle_str}"))?;
        let dev = open_device(loc_or_serial).await?;
        let storages = dev
            .storages()
            .await
            .map_err(|e| format!("Failed to read storages: {e}"))?;
        let target_id = storage_id.and_then(|s| s.parse::<u64>().ok()).map(StorageId);
        let storage = match target_id {
            Some(tid) => storages
                .iter()
                .find(|s| s.id() == tid)
                .unwrap_or(&storages[0]),
            None => storages
                .first()
                .ok_or_else(|| "No storage available".to_string())?,
        };

        if let Some(parent) = local_dest.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("Create dir failed: {e}"))?;
        }
        let part = transfer::part_path_for(local_dest);
        let mut out_file = File::create(&part)
            .await
            .map_err(|e| format!("Create temp file failed: {e}"))?;

        let mut dl = storage
            .download(ObjectHandle(handle_num), ByteRange::Full)
            .await
            .map_err(|e| format!("MTP download failed: {e}"))?;

        let started = Instant::now();
        let mut last_report = Instant::now();
        let mut total: u64 = 0;
        let mut hasher = Sha256::new();

        while let Some(chunk_res) = dl.next_chunk().await {
            let chunk = match chunk_res {
                Ok(c) => c,
                Err(e) => {
                    drop(out_file);
                    let _ = fs::remove_file(&part).await;
                    let _ = dev.close().await;
                    return Err(format!("MTP stream error: {e}"));
                }
            };
            out_file
                .write_all(&chunk)
                .await
                .map_err(|e| format!("Disk write error: {e}"))?;
            hasher.update(&chunk);
            total += chunk.len() as u64;
            if let Some((trk, id)) = tracker {
                if last_report.elapsed().as_millis() >= 120 {
                    trk.update_progress(id, total, started.elapsed()).await;
                    last_report = Instant::now();
                }
            }
        }
        out_file
            .flush()
            .await
            .map_err(|e| format!("Flush error: {e}"))?;
        drop(out_file);

        let hash = transfer::hex_encode(&hasher.finalize());
        fs::rename(&part, local_dest)
            .await
            .map_err(|e| format!("Atomic commit failed: {e}"))?;
        let _ = dev.close().await;

        if let Some((trk, id)) = tracker {
            trk.complete(id, total, started.elapsed(), Some(hash.clone()), Some(true))
                .await;
        }
        Ok((total, hash))
    }

    pub async fn push_file(
        loc_or_serial: &str,
        storage_id: Option<&str>,
        local_src: &Path,
        parent_handle_str: &str,
        remote_name: &str,
        tracker: Option<(&TransferTracker, &str)>,
    ) -> Result<u64, String> {
        let dev = open_device(loc_or_serial).await?;
        let storages = dev
            .storages()
            .await
            .map_err(|e| format!("Failed to read storages: {e}"))?;
        let target_id = storage_id.and_then(|s| s.parse::<u64>().ok()).map(StorageId);
        let storage = match target_id {
            Some(tid) => storages
                .iter()
                .find(|s| s.id() == tid)
                .unwrap_or(&storages[0]),
            None => storages
                .first()
                .ok_or_else(|| "No storage available".to_string())?,
        };

        let meta = fs::metadata(local_src)
            .await
            .map_err(|e| format!("Source file metadata failed: {e}"))?;
        let size = meta.len();
        let file = File::open(local_src)
            .await
            .map_err(|e| format!("Open source failed: {e}"))?;

        let parent = parse_handle(Some(parent_handle_str));
        let info = NewObjectInfo::file(remote_name, size);
        let started = Instant::now();

        let data_stream = stream::unfold(file, |mut f| async move {
            let mut buf = vec![0u8; 256 * 1024];
            match f.read(&mut buf).await {
                Ok(0) => None,
                Ok(n) => {
                    buf.truncate(n);
                    Some((Ok(Bytes::from(buf)), f))
                }
                Err(e) => Some((Err(e), f)),
            }
        });
        let data_stream = Box::pin(data_stream);

        storage
            .upload(parent, info, data_stream)
            .await
            .map_err(|e| format!("MTP upload failed: {e}"))?;

        let _ = dev.close().await;
        if let Some((trk, id)) = tracker {
            trk.complete(id, size, started.elapsed(), None, Some(true))
                .await;
        }
        Ok(size)
    }

    pub async fn create_folder(
        loc_or_serial: &str,
        storage_id: Option<&str>,
        parent_handle_str: &str,
        name: &str,
    ) -> Result<(), String> {
        let dev = open_device(loc_or_serial).await?;
        let storages = dev
            .storages()
            .await
            .map_err(|e| format!("Failed to read storages: {e}"))?;
        let target_id = storage_id.and_then(|s| s.parse::<u64>().ok()).map(StorageId);
        let storage = match target_id {
            Some(tid) => storages
                .iter()
                .find(|s| s.id() == tid)
                .unwrap_or(&storages[0]),
            None => storages
                .first()
                .ok_or_else(|| "No storage available".to_string())?,
        };
        let parent = parse_handle(Some(parent_handle_str));
        let res = storage
            .create_folder(parent, name)
            .await
            .map(|_| ())
            .map_err(|e| format!("MTP create folder failed: {e}"));
        let _ = dev.close().await;
        res
    }

    pub async fn delete_entry(
        loc_or_serial: &str,
        storage_id: Option<&str>,
        handle_str: &str,
    ) -> Result<(), String> {
        let handle_num: u64 = handle_str
            .trim()
            .parse()
            .map_err(|_| format!("Invalid MTP object handle: {handle_str}"))?;
        let dev = open_device(loc_or_serial).await?;
        let storages = dev
            .storages()
            .await
            .map_err(|e| format!("Failed to read storages: {e}"))?;
        let target_id = storage_id.and_then(|s| s.parse::<u64>().ok()).map(StorageId);
        let storage = match target_id {
            Some(tid) => storages
                .iter()
                .find(|s| s.id() == tid)
                .unwrap_or(&storages[0]),
            None => storages
                .first()
                .ok_or_else(|| "No storage available".to_string())?,
        };
        let res = storage
            .delete(ObjectHandle(handle_num))
            .await
            .map_err(|e| format!("MTP delete failed: {e}"));
        let _ = dev.close().await;
        res
    }
}

#[cfg(feature = "usb-mtp")]
pub use inner::*;

#[cfg(not(feature = "usb-mtp"))]
pub fn list_devices() -> Vec<UsbDeviceSummary> {
    Vec::new()
}

#[cfg(not(feature = "usb-mtp"))]
pub async fn browse(_: &str, _: Option<&str>, _: Option<&str>) -> Result<UsbBrowseResponse, String> {
    Err("Built without usb-mtp feature".into())
}

#[cfg(not(feature = "usb-mtp"))]
pub async fn pull_file(
    _: &str,
    _: Option<&str>,
    _: &str,
    _: &Path,
    _: Option<(&TransferTracker, &str)>,
) -> Result<(u64, String), String> {
    Err("Built without usb-mtp feature".into())
}

#[cfg(not(feature = "usb-mtp"))]
pub async fn push_file(
    _: &str,
    _: Option<&str>,
    _: &Path,
    _: &str,
    _: &str,
    _: Option<(&TransferTracker, &str)>,
) -> Result<u64, String> {
    Err("Built without usb-mtp feature".into())
}

#[cfg(not(feature = "usb-mtp"))]
pub async fn create_folder(_: &str, _: Option<&str>, _: &str, _: &str) -> Result<(), String> {
    Err("Built without usb-mtp feature".into())
}

#[cfg(not(feature = "usb-mtp"))]
pub async fn delete_entry(_: &str, _: Option<&str>, _: &str) -> Result<(), String> {
    Err("Built without usb-mtp feature".into())
}
