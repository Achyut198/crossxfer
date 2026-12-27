use crate::config::{generate_id, AppConfig};
use crate::network::{self, PeerInfo};
use crate::transfer::{
    self, TransferDirection, TransferTracker,
};
use crate::ui;
use crate::usb;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::io::SeekFrom;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::fs::{self, File};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::RwLock;
use tokio_util::io::{ReaderStream, StreamReader};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub tracker: TransferTracker,
    pub peers: Arc<RwLock<HashMap<String, PeerInfo>>>,
    pub started_at: Instant,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index_handler))
        .route("/api/status", get(status_handler))
        .route("/api/files", get(list_files_handler))
        .route("/api/files/delete", post(delete_file_handler))
        .route("/api/download", get(download_handler))
        .route("/api/upload", post(upload_multipart_handler))
        .route("/api/upload/raw", put(upload_raw_handler))
        .route("/api/upload/status", get(upload_status_handler))
        .route("/api/transfers", get(transfers_handler))
        .route("/api/events", get(events_sse_handler))
        .route("/api/pin/rotate", post(rotate_pin_handler))
        .route("/api/hotspot/open", post(open_hotspot_handler))
        .route("/api/bench", post(bench_handler))
        .route("/api/usb/devices", get(usb_devices_handler))
        .route("/api/usb/browse", get(usb_browse_handler))
        .route("/api/usb/pull", post(usb_pull_handler))
        .route("/api/usb/push", post(usb_push_handler))
        .route("/api/usb/mkdir", post(usb_mkdir_handler))
        .route("/api/usb/delete", post(usb_delete_handler))
        .route("/api/usb/upload", put(usb_upload_handler))
        .route("/api/local/browse", get(local_browse_handler))
        .route("/api/local/mkdir", post(local_mkdir_handler))
        .route("/api/local/delete", post(local_delete_handler))
        .layer(DefaultBodyLimit::disable())
        .with_state(state)
}

#[derive(Debug, Deserialize)]
struct AuthQuery {
    token: Option<String>,
    pin: Option<String>,
}

fn header_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("x-crossxfer-token")
        .or_else(|| headers.get("x-crossxfer-pin"))
        .and_then(|v| v.to_str().ok())
}

fn is_loopback(headers: &HeaderMap) -> bool {
    if let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) {
        let h = host.split(':').next().unwrap_or(host);
        return h == "127.0.0.1" || h == "localhost" || h == "[::1]";
    }
    false
}

async fn check_auth(
    state: &AppState,
    headers: &HeaderMap,
    query_token: Option<&str>,
    query_pin: Option<&str>,
) -> Result<(), Response> {
    // Allow same-machine native macOS UI (localhost) seamlessly
    if is_loopback(headers) && !headers.contains_key("x-crossxfer-force-auth") {
        return Ok(());
    }
    if state
        .config
        .is_authorized(query_token, header_token(headers), query_pin)
        .await
    {
        Ok(())
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Unauthorized: scan QR code or enter 6-digit PIN" })),
        )
            .into_response())
    }
}

async fn index_handler(headers: HeaderMap, Query(q): Query<AuthQuery>) -> Response {
    let local = is_loopback(&headers);
    let _ = q;
    let html = ui::render_ui(local);
    Html(html).into_response()
}

#[derive(Serialize)]
struct StatusResponse {
    app: &'static str,
    version: &'static str,
    device_name: String,
    os: &'static str,
    arch: &'static str,
    port: u16,
    shared_dir: String,
    require_auth: bool,
    verify_sha256: bool,
    is_local: bool,
    hotspot_active: bool,
    wifi_active: bool,
    uptime_secs: u64,
    pin: Option<String>,
    token: Option<String>,
    endpoints: Vec<network::NetworkEndpoint>,
    peers: Vec<PeerInfo>,
    adb_available: bool,
}

async fn status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<AuthQuery>,
) -> Response {
    let local = is_loopback(&headers);
    let authorized = local
        || state
            .config
            .is_authorized(q.token.as_deref(), header_token(&headers), q.pin.as_deref())
            .await;

    let endpoints = network::list_endpoints(state.config.port, &state.config.token);
    let hotspot_active = network::has_active_hotspot(&endpoints);
    let wifi_active = network::has_active_wifi(&endpoints);
    let peers: Vec<PeerInfo> = state.peers.read().await.values().cloned().collect();
    let pin = if local || authorized {
        Some(state.config.current_pin().await)
    } else {
        None
    };
    let token = if local {
        Some(state.config.token.clone())
    } else {
        None
    };

    Json(StatusResponse {
        app: crate::config::APP_NAME,
        version: env!("CARGO_PKG_VERSION"),
        device_name: state.config.device_name.clone(),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        port: state.config.port,
        shared_dir: state.config.current_dir().await.to_string_lossy().to_string(),
        require_auth: state.config.require_auth,
        verify_sha256: state.config.verify_sha256,
        is_local: local,
        hotspot_active,
        wifi_active,
        uptime_secs: state.started_at.elapsed().as_secs(),
        pin,
        token,
        endpoints: if local || authorized {
            endpoints
        } else {
            Vec::new()
        },
        peers: if local || authorized { peers } else { Vec::new() },
        adb_available: usb::android_adb::find_adb().is_some(),
    })
    .into_response()
}

#[derive(Deserialize)]
struct ListFilesQuery {
    path: Option<String>,
    token: Option<String>,
    pin: Option<String>,
}

async fn list_files_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<ListFilesQuery>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let root = state.config.current_dir().await;
    match transfer::list_shared_files(&root, q.path.as_deref()).await {
        Ok(files) => Json(serde_json::json!({ "files": files, "root": root })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct DeleteFileRequest {
    path: String,
    token: Option<String>,
    pin: Option<String>,
}

async fn delete_file_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<DeleteFileRequest>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, req.token.as_deref(), req.pin.as_deref()).await
    {
        return resp;
    }
    let root = state.config.current_dir().await;
    let target = match transfer::resolve_safe_path(&root, &req.path) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let res = if target.is_dir() {
        fs::remove_dir_all(&target).await
    } else {
        fs::remove_file(&target).await
    };
    match res {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("Delete failed: {e}") })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct DownloadQuery {
    path: String,
    token: Option<String>,
    pin: Option<String>,
}

async fn download_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<DownloadQuery>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let root = state.config.current_dir().await;
    let target = match transfer::resolve_safe_path(&root, &q.path) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let meta = match fs::metadata(&target).await {
        Ok(m) if m.is_file() => m,
        _ => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "File not found" })),
            )
                .into_response()
        }
    };

    let total_size = meta.len();
    let filename = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file")
        .to_string();
    let mime = transfer::guess_mime(&filename);
    let safe_disp_name = filename.replace('"', "_");

    let mut file = match File::open(&target).await {
        Ok(f) => f,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("Open failed: {e}") })),
            )
                .into_response()
        }
    };

    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok());
    let (status, start, length, content_range) = if let Some(rh) = range_hdr {
        match transfer::parse_byte_range(rh, total_size) {
            Some((s, e)) => (
                StatusCode::PARTIAL_CONTENT,
                s,
                e - s + 1,
                Some(format!("bytes {s}-{e}/{total_size}")),
            ),
            None => {
                let mut resp = Response::new(Body::empty());
                *resp.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
                if let Ok(v) = HeaderValue::from_str(&format!("bytes */{total_size}")) {
                    resp.headers_mut().insert(header::CONTENT_RANGE, v);
                }
                return resp;
            }
        }
    } else {
        (StatusCode::OK, 0, total_size, None)
    };

    if start > 0 && file.seek(SeekFrom::Start(start)).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
    }

    let id = generate_id();
    let started = Instant::now();
    state
        .tracker
        .start(id.clone(), filename.clone(), TransferDirection::Download, length)
        .await;

    let limited = file.take(length);
    let stream = ReaderStream::with_capacity(limited, transfer::CHUNK_SIZE);
    let tracker = state.tracker.clone();
    let tracked = async_stream_track(stream, tracker, id, length, started);

    let mut resp = Response::new(Body::from_stream(tracked));
    *resp.status_mut() = status;
    let hdrs = resp.headers_mut();
    hdrs.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Ok(v) = HeaderValue::from_str(mime) {
        hdrs.insert(header::CONTENT_TYPE, v);
    }
    if let Ok(v) = HeaderValue::from_str(&length.to_string()) {
        hdrs.insert(header::CONTENT_LENGTH, v);
    }
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{safe_disp_name}\"")) {
        hdrs.insert(header::CONTENT_DISPOSITION, v);
    }
    if let Some(cr) = content_range {
        if let Ok(v) = HeaderValue::from_str(&cr) {
            hdrs.insert(header::CONTENT_RANGE, v);
        }
    }
    resp
}

fn async_stream_track<S>(
    stream: S,
    tracker: TransferTracker,
    id: String,
    total_len: u64,
    started: Instant,
) -> impl futures_util::Stream<Item = Result<axum::body::Bytes, std::io::Error>> + Send + 'static
where
    S: futures_util::Stream<Item = Result<axum::body::Bytes, std::io::Error>>
        + Send
        + Unpin
        + 'static,
{
    futures_util::stream::unfold(
        (stream, tracker, id, total_len, started, 0u64, Instant::now(), false),
        |(mut s, trk, id, total_len, started, mut sent, mut last_rep, done)| async move {
            if done {
                return None;
            }
            match s.next().await {
                Some(Ok(chunk)) => {
                    sent += chunk.len() as u64;
                    if last_rep.elapsed().as_millis() >= 150 {
                        trk.update_progress(&id, sent, started.elapsed()).await;
                        last_rep = Instant::now();
                    }
                    Some((
                        Ok(chunk),
                        (s, trk, id, total_len, started, sent, last_rep, false),
                    ))
                }
                Some(Err(e)) => {
                    trk.fail(&id, e.to_string(), started.elapsed()).await;
                    Some((
                        Err(e),
                        (s, trk, id, total_len, started, sent, last_rep, true),
                    ))
                }
                None => {
                    trk.complete(&id, sent, started.elapsed(), None, None).await;
                    None
                }
            }
        },
    )
}

#[derive(Deserialize)]
struct UploadQuery {
    name: Option<String>,
    offset: Option<u64>,
    final_chunk: Option<bool>,
    sha256: Option<String>,
    token: Option<String>,
    pin: Option<String>,
}

async fn upload_status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<UploadQuery>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let Some(name) = q.name else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Missing name" })),
        )
            .into_response();
    };
    let root = state.config.current_dir().await;
    let target = match transfer::resolve_safe_path(&root, &name) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let part = transfer::part_path_for(&target);
    let partial_bytes = fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    let completed = target.is_file();
    let final_bytes = if completed {
        fs::metadata(&target).await.map(|m| m.len()).unwrap_or(0)
    } else {
        0
    };
    Json(serde_json::json!({
        "name": name,
        "partial_bytes": partial_bytes,
        "completed": completed,
        "final_bytes": final_bytes,
    }))
    .into_response()
}

/// High-speed raw binary streaming upload (`PUT /api/upload/raw?name=...&offset=0&final_chunk=true&sha256=...`).
async fn upload_raw_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<UploadQuery>,
    body: Body,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let name = match q.name.as_deref() {
        Some(n) if !n.trim().is_empty() => n.to_string(),
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Missing 'name' query parameter" })),
            )
                .into_response()
        }
    };
    let root = state.config.current_dir().await;
    let target = match transfer::resolve_safe_path(&root, &name) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };

    let offset = q.offset.unwrap_or(0);
    let is_final = q.final_chunk.unwrap_or(true);
    let expected_sha = q.sha256.as_deref().or_else(|| {
        headers
            .get("x-content-sha256")
            .and_then(|v| v.to_str().ok())
    });
    let total_hint: u64 = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
        + offset;

    let id = generate_id();
    let started = Instant::now();
    state
        .tracker
        .start(id.clone(), name.clone(), TransferDirection::Upload, total_hint)
        .await;

    let byte_stream = body
        .into_data_stream()
        .map(|res| res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e)));
    let reader = StreamReader::new(byte_stream);

    match transfer::write_stream_atomic(
        reader,
        &target,
        offset,
        is_final,
        expected_sha,
        state.config.verify_sha256,
        Some((&state.tracker, &id)),
    )
    .await
    {
        Ok((bytes, sha256, verified)) => {
            let elapsed = started.elapsed();
            if is_final {
                state
                    .tracker
                    .complete(&id, bytes, elapsed, sha256.clone(), verified)
                    .await;
            }
            let mbps = (bytes as f64 / (1024.0 * 1024.0)) / elapsed.as_secs_f64().max(0.000_001);
            Json(serde_json::json!({
                "ok": true,
                "name": name,
                "bytes": bytes,
                "final": is_final,
                "sha256": sha256,
                "verified": verified,
                "speed_mbps": mbps,
                "duration_ms": elapsed.as_millis(),
            }))
            .into_response()
        }
        Err(e) => {
            state.tracker.fail(&id, e.clone(), started.elapsed()).await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    }
}

/// Browser-friendly streaming multipart upload (`POST /api/upload`) — works on every phone & desktop browser!
async fn upload_multipart_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<AuthQuery>,
    mut multipart: Multipart,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let root = state.config.current_dir().await;
    let mut uploaded = Vec::new();
    let mut errors = Vec::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        let raw_name = match field.file_name() {
            Some(n) if !n.trim().is_empty() => n.to_string(),
            _ => continue,
        };
        let target = match transfer::resolve_safe_path(&root, &raw_name) {
            Ok(p) => p,
            Err(e) => {
                errors.push(format!("{raw_name}: {e}"));
                continue;
            }
        };

        let id = generate_id();
        let started = Instant::now();
        state
            .tracker
            .start(id.clone(), raw_name.clone(), TransferDirection::Upload, 0)
            .await;

        let stream = field.map(|res| {
            res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
        });
        let reader = StreamReader::new(stream);

        match transfer::write_stream_atomic(
            reader,
            &target,
            0,
            true,
            None,
            state.config.verify_sha256,
            Some((&state.tracker, &id)),
        )
        .await
        {
            Ok((bytes, sha256, verified)) => {
                let elapsed = started.elapsed();
                state
                    .tracker
                    .complete(&id, bytes, elapsed, sha256.clone(), verified)
                    .await;
                uploaded.push(serde_json::json!({
                    "name": raw_name,
                    "bytes": bytes,
                    "sha256": sha256,
                    "verified": verified,
                    "duration_ms": elapsed.as_millis(),
                }));
            }
            Err(e) => {
                state.tracker.fail(&id, e.clone(), started.elapsed()).await;
                errors.push(format!("{raw_name}: {e}"));
            }
        }
    }

    let status = if uploaded.is_empty() && !errors.is_empty() {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::OK
    };
    (
        status,
        Json(serde_json::json!({
            "uploaded": uploaded,
            "errors": errors,
        })),
    )
        .into_response()
}

async fn transfers_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<AuthQuery>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    Json(serde_json::json!({ "transfers": state.tracker.list().await })).into_response()
}

async fn events_sse_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<AuthQuery>,
) -> Response {
    if let Err(resp) = check_auth(&state, &headers, q.token.as_deref(), q.pin.as_deref()).await {
        return resp;
    }
    let rx = state.tracker.subscribe();
    let stream = futures_util::stream::unfold(Some(rx), |opt_rx| async move {
        let mut rx = opt_rx?;
        match rx.recv().await {
            Ok(rec) => {
                let data = serde_json::to_string(&rec).unwrap_or_default();
                Some((Ok::<Event, Infallible>(Event::default().data(data)), Some(rx)))
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                Some((Ok(Event::default().comment("lagged")), Some(rx)))
            }
            Err(_) => None,
        }
    });
    Sse::new(stream)
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(10)).text("ping"))
        .into_response()
}

async fn rotate_pin_handler(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let new_pin = state.config.rotate_pin().await;
    Json(serde_json::json!({ "pin": new_pin })).into_response()
}

async fn open_hotspot_handler(headers: HeaderMap) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    match network::open_hotspot_settings() {
        Ok(msg) => Json(serde_json::json!({ "ok": true, "message": msg })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

/// Built-in integrity + throughput self-test accessible from UI (`POST /api/bench`).
async fn bench_handler(headers: HeaderMap) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    match run_internal_benchmark(16 * 1024 * 1024).await {
        Ok(report) => Json(report).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

pub async fn run_internal_benchmark(total_bytes: usize) -> Result<serde_json::Value, String> {
    use sha2::{Digest, Sha256};
    let tmp_dir = std::env::temp_dir().join(format!("crossxfer-bench-{}", generate_id()));
    fs::create_dir_all(&tmp_dir)
        .await
        .map_err(|e| format!("Temp dir error: {e}"))?;
    let target = tmp_dir.join("payload.bin");

    // Deterministic pseudo-random payload
    let pattern_len = 256 * 1024;
    let mut pattern = vec![0u8; pattern_len];
    for (i, b) in pattern.iter_mut().enumerate() {
        *b = ((i.wrapping_mul(131)) ^ (i >> 3)) as u8;
    }

    let mut exp_hasher = Sha256::new();
    let mut payload = Vec::with_capacity(total_bytes);
    while payload.len() < total_bytes {
        let take = (total_bytes - payload.len()).min(pattern_len);
        payload.extend_from_slice(&pattern[..take]);
        exp_hasher.update(&pattern[..take]);
    }
    let expected_sha = transfer::hex_encode(&exp_hasher.finalize());

    let started = Instant::now();
    let (written, got_sha, verified) = transfer::write_stream_atomic(
        std::io::Cursor::new(&payload),
        &target,
        0,
        true,
        Some(&expected_sha),
        true,
        None,
    )
    .await?;
    let write_elapsed = started.elapsed();

    let read_start = Instant::now();
    let read_sha = transfer::sha256_file(&target).await?;
    let read_elapsed = read_start.elapsed();
    let ok = read_sha == expected_sha && verified == Some(true);

    let _ = fs::remove_dir_all(&tmp_dir).await;
    let mb = written as f64 / (1024.0 * 1024.0);
    Ok(serde_json::json!({
        "ok": ok,
        "bytes": written,
        "size_mb": mb,
        "write_verify_mbps": mb / write_elapsed.as_secs_f64().max(0.000_001),
        "read_hash_mbps": mb / read_elapsed.as_secs_f64().max(0.000_001),
        "sha256": got_sha,
    }))
}

async fn usb_devices_handler(headers: HeaderMap) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "USB access is restricted to this Mac UI").into_response();
    }
    let devices = usb::list_all_devices().await;
    Json(serde_json::json!({ "devices": devices })).into_response()
}

#[derive(Deserialize)]
struct UsbBrowseQuery {
    device_id: String,
    storage_id: Option<String>,
    path: Option<String>,
}

async fn usb_browse_handler(headers: HeaderMap, Query(q): Query<UsbBrowseQuery>) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    match usb::browse_device(&q.device_id, q.storage_id.as_deref(), q.path.as_deref()).await {
        Ok(res) => Json(res).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct UsbPullRequest {
    device_id: String,
    storage_id: Option<String>,
    remote_ref: String,
    filename: String,
    local_dir: Option<String>,
}

async fn usb_pull_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UsbPullRequest>,
) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let dest_dir = match req.local_dir.as_deref() {
        Some(d) if !d.trim().is_empty() => match resolve_home_path(d) {
            Ok(p) if p.is_dir() => p,
            Ok(_) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "Destination is not a folder" })),
                )
                    .into_response()
            }
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response()
            }
        },
        _ => state.config.current_dir().await,
    };
    let safe_rel = match transfer::sanitize_relative_path(&req.filename) {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let dest = dest_dir.join(safe_rel);
    let id = generate_id();
    let started = Instant::now();
    state
        .tracker
        .start(id.clone(), req.filename.clone(), TransferDirection::UsbPull, 0)
        .await;

    match usb::pull_file(
        &req.device_id,
        req.storage_id.as_deref(),
        &req.remote_ref,
        &dest,
        Some((&state.tracker, &id)),
    )
    .await
    {
        Ok((bytes, sha256)) => Json(serde_json::json!({
            "ok": true,
            "name": req.filename,
            "saved_to": dest,
            "bytes": bytes,
            "sha256": sha256,
        }))
        .into_response(),
        Err(e) => {
            state.tracker.fail(&id, e.clone(), started.elapsed()).await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct UsbPushRequest {
    device_id: String,
    storage_id: Option<String>,
    local_path: String,
    remote_dir: String,
    #[serde(default)]
    is_abs: bool,
}

async fn usb_push_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UsbPushRequest>,
) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let resolved = if req.is_abs {
        resolve_home_path(&req.local_path)
    } else {
        let root = state.config.current_dir().await;
        transfer::resolve_safe_path(&root, &req.local_path)
    };
    let src = match resolved {
        Ok(p) if p.is_file() => p,
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Source is not a file" })),
            )
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let name = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file")
        .to_string();
    let size = fs::metadata(&src).await.map(|m| m.len()).unwrap_or(0);
    let id = generate_id();
    let started = Instant::now();
    state
        .tracker
        .start(id.clone(), name.clone(), TransferDirection::UsbPush, size)
        .await;

    match usb::push_file(
        &req.device_id,
        req.storage_id.as_deref(),
        &src,
        &req.remote_dir,
        &name,
        Some((&state.tracker, &id)),
    )
    .await
    {
        Ok(bytes) => Json(serde_json::json!({
            "ok": true,
            "name": name,
            "bytes": bytes,
        }))
        .into_response(),
        Err(e) => {
            state.tracker.fail(&id, e.clone(), started.elapsed()).await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct UsbMkdirRequest {
    device_id: String,
    storage_id: Option<String>,
    parent_ref: String,
    name: String,
}

async fn usb_mkdir_handler(headers: HeaderMap, Json(req): Json<UsbMkdirRequest>) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    match usb::create_folder(
        &req.device_id,
        req.storage_id.as_deref(),
        &req.parent_ref,
        &req.name,
    )
    .await
    {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct UsbDeleteRequest {
    device_id: String,
    storage_id: Option<String>,
    remote_ref: String,
}

async fn usb_delete_handler(headers: HeaderMap, Json(req): Json<UsbDeleteRequest>) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    match usb::delete_entry(&req.device_id, req.storage_id.as_deref(), &req.remote_ref).await {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct UsbUploadQuery {
    device_id: String,
    storage_id: Option<String>,
    remote_dir: String,
    name: String,
}

/// Stream a drag-and-dropped file from the browser/Finder directly onto the connected USB phone folder.
async fn usb_upload_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<UsbUploadQuery>,
    body: Body,
) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let clean_name = match transfer::sanitize_relative_path(&q.name) {
        Ok(p) => p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file")
            .to_string(),
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };

    let tmp_dir = std::env::temp_dir().join(format!("crossxfer-usbup-{}", generate_id()));
    let tmp_file = tmp_dir.join(&clean_name);
    let total_hint: u64 = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let id = generate_id();
    let started = Instant::now();
    state
        .tracker
        .start(id.clone(), clean_name.clone(), TransferDirection::UsbPush, total_hint)
        .await;

    let stream = body
        .into_data_stream()
        .map(|res| res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e)));
    let reader = StreamReader::new(stream);
    if let Err(e) =
        transfer::write_stream_atomic(reader, &tmp_file, 0, true, None, false, None).await
    {
        let _ = fs::remove_dir_all(&tmp_dir).await;
        state.tracker.fail(&id, e.clone(), started.elapsed()).await;
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": e })),
        )
            .into_response();
    }

    let push_res = usb::push_file(
        &q.device_id,
        q.storage_id.as_deref(),
        &tmp_file,
        &q.remote_dir,
        &clean_name,
        Some((&state.tracker, &id)),
    )
    .await;
    let _ = fs::remove_dir_all(&tmp_dir).await;

    match push_res {
        Ok(bytes) => Json(serde_json::json!({
            "ok": true,
            "name": clean_name,
            "bytes": bytes,
        }))
        .into_response(),
        Err(e) => {
            state.tracker.fail(&id, e.clone(), started.elapsed()).await;
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    }
}

fn home_dir() -> Result<std::path::PathBuf, String> {
    let h = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map_err(|_| "Cannot determine user home directory".to_string())?;
    std::fs::canonicalize(&h).map_err(|e| format!("Invalid home directory: {e}"))
}

fn resolve_home_path(raw: &str) -> Result<std::path::PathBuf, String> {
    let home = home_dir()?;
    let cand = std::path::PathBuf::from(raw.trim());
    let canon = std::fs::canonicalize(&cand).map_err(|e| format!("Path not accessible: {e}"))?;
    if !canon.starts_with(&home) {
        return Err("Access outside your home folder is restricted".into());
    }
    Ok(canon)
}

#[derive(Deserialize)]
struct LocalBrowseQuery {
    path: Option<String>,
}

async fn local_browse_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<LocalBrowseQuery>,
) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let home = match home_dir() {
        Ok(h) => h,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let dir = match q.path.as_deref() {
        Some(p) if !p.trim().is_empty() => match resolve_home_path(p) {
            Ok(d) if d.is_dir() => d,
            Ok(_) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "Not a folder" })),
                )
                    .into_response()
            }
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": e })),
                )
                    .into_response()
            }
        },
        _ => state.config.current_dir().await,
    };

    let parent = dir
        .parent()
        .filter(|p| p.starts_with(&home))
        .map(|p| p.to_string_lossy().to_string());

    let mut places = Vec::new();
    let shared = state.config.current_dir().await;
    places.push(serde_json::json!({ "label": "CrossXfer", "path": shared }));
    for sub in ["Downloads", "Desktop", "Documents", "Pictures", "Movies"] {
        let p = home.join(sub);
        if p.is_dir() {
            places.push(serde_json::json!({ "label": sub, "path": p }));
        }
    }
    places.push(serde_json::json!({ "label": "Home", "path": home }));

    let mut entries = Vec::new();
    if let Ok(mut rd) = fs::read_dir(&dir).await {
        while let Ok(Some(ent)) = rd.next_entry().await {
            let name = ent.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name.ends_with(transfer::PART_SUFFIX) {
                continue;
            }
            let Ok(meta) = ent.metadata().await else {
                continue;
            };
            let full = ent.path();
            let modified_epoch = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64);
            entries.push(serde_json::json!({
                "name": name,
                "path": full.to_string_lossy(),
                "is_dir": meta.is_dir(),
                "size": if meta.is_dir() { 0 } else { meta.len() },
                "modified_epoch": modified_epoch,
            }));
        }
    }
    entries.sort_by(|a, b| {
        let da = a["is_dir"].as_bool().unwrap_or(false);
        let db = b["is_dir"].as_bool().unwrap_or(false);
        match (da, db) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase()),
        }
    });

    Json(serde_json::json!({
        "path": dir,
        "parent": parent,
        "home": home,
        "places": places,
        "entries": entries,
    }))
    .into_response()
}

#[derive(Deserialize)]
struct LocalMkdirRequest {
    parent_dir: String,
    name: String,
}

async fn local_mkdir_handler(headers: HeaderMap, Json(req): Json<LocalMkdirRequest>) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let parent = match resolve_home_path(&req.parent_dir) {
        Ok(p) if p.is_dir() => p,
        Ok(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Parent is not a directory" })),
            )
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let clean = req.name.trim();
    if clean.is_empty()
        || clean.contains('/')
        || clean.contains('\\')
        || clean == "."
        || clean == ".."
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Invalid folder name" })),
        )
            .into_response();
    }
    match fs::create_dir(parent.join(clean)).await {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": format!("Create folder failed: {e}") })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
struct LocalDeleteRequest {
    path: String,
}

async fn local_delete_handler(headers: HeaderMap, Json(req): Json<LocalDeleteRequest>) -> Response {
    if !is_loopback(&headers) {
        return (StatusCode::FORBIDDEN, "Local only").into_response();
    }
    let home = match home_dir() {
        Ok(h) => h,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    let target = match resolve_home_path(&req.path) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e })),
            )
                .into_response()
        }
    };
    if target == home {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Cannot delete home folder" })),
        )
            .into_response();
    }
    let res = if target.is_dir() {
        fs::remove_dir_all(&target).await
    } else {
        fs::remove_file(&target).await
    };
    match res {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": format!("Delete failed: {e}") })),
        )
            .into_response(),
    }
}
