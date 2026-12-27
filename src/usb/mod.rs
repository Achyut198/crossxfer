pub mod android_adb;
pub mod android_mtp;
pub mod iphone_afc;

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsbBackend {
    AndroidMtp,
    AndroidAdb,
    IphoneAfc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDeviceSummary {
    pub id: String,
    pub backend: UsbBackend,
    pub name: String,
    pub manufacturer: String,
    pub serial: Option<String>,
    pub link_speed: Option<String>,
    pub status: String,
    pub note: Option<String>,
    pub location_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbStorageInfo {
    pub id: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub writable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified_epoch: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbBrowseResponse {
    pub device_id: String,
    pub backend: UsbBackend,
    pub storage_id: String,
    pub path: String,
    pub storages: Vec<UsbStorageInfo>,
    pub entries: Vec<UsbEntry>,
}

/// Discover all USB-connected Android (MTP + ADB) and iPhone/iPad (usbmuxd/AFC) devices.
pub async fn list_all_devices() -> Vec<UsbDeviceSummary> {
    let mut devices = Vec::new();
    let mut adb_devices = android_adb::list_devices().await;
    let mut mtp_devices = android_mtp::list_devices();
    let mut ios_devices = iphone_afc::list_devices().await;

    devices.append(&mut mtp_devices);
    devices.append(&mut adb_devices);
    devices.append(&mut ios_devices);
    devices
}

pub async fn browse_device(
    device_id: &str,
    storage_id: Option<&str>,
    path: Option<&str>,
) -> Result<UsbBrowseResponse, String> {
    if let Some(serial) = device_id.strip_prefix("adb:") {
        android_adb::browse(serial, path.unwrap_or("/sdcard")).await
    } else if let Some(loc_or_serial) = device_id.strip_prefix("mtp:") {
        android_mtp::browse(loc_or_serial, storage_id, path).await
    } else if let Some(udid) = device_id.strip_prefix("ios:") {
        iphone_afc::browse(udid, path.unwrap_or("/")).await
    } else {
        Err(format!("Unknown USB device id: {device_id}"))
    }
}

pub async fn pull_file(
    device_id: &str,
    storage_id: Option<&str>,
    remote_ref: &str,
    local_dest: &Path,
    tracker: Option<(&crate::transfer::TransferTracker, &str)>,
) -> Result<(u64, String), String> {
    if let Some(serial) = device_id.strip_prefix("adb:") {
        android_adb::pull_file(serial, remote_ref, local_dest, tracker).await
    } else if let Some(loc_or_serial) = device_id.strip_prefix("mtp:") {
        android_mtp::pull_file(loc_or_serial, storage_id, remote_ref, local_dest, tracker).await
    } else if let Some(udid) = device_id.strip_prefix("ios:") {
        iphone_afc::pull_file(udid, remote_ref, local_dest, tracker).await
    } else {
        Err(format!("Unknown USB device id: {device_id}"))
    }
}

pub async fn push_file(
    device_id: &str,
    storage_id: Option<&str>,
    local_src: &Path,
    remote_dir_ref: &str,
    remote_name: &str,
    tracker: Option<(&crate::transfer::TransferTracker, &str)>,
) -> Result<u64, String> {
    if let Some(serial) = device_id.strip_prefix("adb:") {
        android_adb::push_file(serial, local_src, remote_dir_ref, remote_name, tracker).await
    } else if let Some(loc_or_serial) = device_id.strip_prefix("mtp:") {
        android_mtp::push_file(
            loc_or_serial,
            storage_id,
            local_src,
            remote_dir_ref,
            remote_name,
            tracker,
        )
        .await
    } else if let Some(udid) = device_id.strip_prefix("ios:") {
        iphone_afc::push_file(udid, local_src, remote_dir_ref, remote_name, tracker).await
    } else {
        Err(format!("Unknown USB device id: {device_id}"))
    }
}
