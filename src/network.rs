use crate::config::DISCOVERY_PORT;
use qrcode::render::svg;
use qrcode::QrCode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::UdpSocket;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkEndpoint {
    pub interface: String,
    pub ip: String,
    pub kind: String,
    pub label: String,
    pub priority: u8,
    pub url: String,
    pub pair_url: String,
    pub qr_svg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub id: String,
    pub name: String,
    pub os: String,
    pub ip: String,
    pub port: u16,
    pub url: String,
    pub last_seen_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DiscoveryBeacon {
    magic: String,
    id: String,
    name: String,
    os: String,
    port: u16,
}

const BEACON_MAGIC: &str = "CROSSXFER_V1";

/// Detect all reachable IPv4 interfaces via native OS `getifaddrs` (zero subprocess spawn on Unix).
pub fn list_endpoints(port: u16, token: &str) -> Vec<NetworkEndpoint> {
    let mut raw = enumerate_ipv4_interfaces();
    // Deduplicate while keeping highest priority
    raw.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(&b.0)));

    let mut endpoints = Vec::new();
    for (iface, ip, priority, kind, label) in raw {
        let url = format!("http://{ip}:{port}");
        let pair_url = format!("http://{ip}:{port}/?token={token}");
        let qr_svg = render_qr_svg(&pair_url);
        endpoints.push(NetworkEndpoint {
            interface: iface,
            ip: ip.to_string(),
            kind,
            label,
            priority,
            url,
            pair_url,
            qr_svg,
        });
    }

    // On macOS, also add the friendly Bonjour/mDNS `.local` address when a Wi-Fi/LAN interface is active
    #[cfg(target_os = "macos")]
    if endpoints.iter().any(|e| e.kind == "wifi" || e.kind == "usb_or_lan") {
        if let Some(host) = detect_local_hostname() {
            let url = format!("http://{host}.local:{port}");
            let pair_url = format!("http://{host}.local:{port}/?token={token}");
            let qr_svg = render_qr_svg(&pair_url);
            endpoints.push(NetworkEndpoint {
                interface: "mDNS".into(),
                ip: format!("{host}.local"),
                kind: "wifi".into(),
                label: "Wi-Fi Friendly Name (.local)".into(),
                priority: 3,
                url,
                pair_url,
                qr_svg,
            });
        }
    }

    endpoints
}

#[cfg(target_os = "macos")]
fn detect_local_hostname() -> Option<String> {
    let out = std::process::Command::new("scutil")
        .args(["--get", "LocalHostName"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn has_active_wifi(endpoints: &[NetworkEndpoint]) -> bool {
    endpoints
        .iter()
        .any(|e| e.kind == "wifi" || e.kind == "usb_or_lan")
}

pub fn render_qr_svg(data: &str) -> String {
    match QrCode::new(data.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color<'_>>()
            .min_dimensions(220, 220)
            .quiet_zone(true)
            .dark_color(svg::Color("#0f172a"))
            .light_color(svg::Color("#ffffff"))
            .build(),
        Err(_) => String::new(),
    }
}

fn classify_interface(name: &str, ip: Ipv4Addr) -> (u8, String, String) {
    let oct = ip.octets();
    // Mac Internet Sharing / Hotspot bridge (usually bridge100 -> 192.168.2.1)
    if name.starts_with("bridge") {
        return (
            1,
            "hotspot".into(),
            "Mac Hotspot / Internet Sharing".into(),
        );
    }
    // iPhone USB/Wi-Fi Personal Hotspot subnet (172.20.10.x)
    if oct[0] == 172 && oct[1] == 20 && oct[2] == 10 {
        return (
            2,
            "phone_hotspot".into(),
            "iPhone Personal Hotspot".into(),
        );
    }
    // Common Android hotspot / USB tethering subnets (192.168.43.x, 192.168.42.x, 192.168.137.x Windows hotspot)
    if (oct[0] == 192 && oct[1] == 168 && oct[2] == 43)
        || (oct[0] == 192 && oct[1] == 168 && oct[2] == 42)
        || (oct[0] == 192 && oct[1] == 168 && oct[2] == 137)
    {
        let label = if oct[2] == 137 {
            "Windows Mobile Hotspot"
        } else if oct[2] == 42 {
            "Android USB Tethering"
        } else {
            "Android Wi-Fi Hotspot"
        };
        return (2, "phone_hotspot".into(), label.into());
    }
    if name.starts_with("ap") {
        return (1, "hotspot".into(), "Direct Wi-Fi AP".into());
    }
    if name.starts_with("en0") || name.starts_with("wl") {
        return (3, "wifi".into(), "Wi-Fi / Local Network".into());
    }
    if name.starts_with("en") || name.starts_with("eth") {
        return (4, "usb_or_lan".into(), "USB Tether / Ethernet".into());
    }
    (5, "other".into(), format!("Network ({name})"))
}

#[cfg(unix)]
fn enumerate_ipv4_interfaces() -> Vec<(String, Ipv4Addr, u8, String, String)> {
    use std::ffi::CStr;
    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();

    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) != 0 || ifap.is_null() {
            return results;
        }
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            if !ifa.ifa_addr.is_null() && (*ifa.ifa_addr).sa_family as i32 == libc::AF_INET {
                let flags = ifa.ifa_flags as i32;
                let is_up = (flags & libc::IFF_UP) != 0;
                let is_loopback = (flags & libc::IFF_LOOPBACK) != 0;
                if is_up && !is_loopback {
                    let name = CStr::from_ptr(ifa.ifa_name)
                        .to_string_lossy()
                        .to_string();
                    let sin = &*(ifa.ifa_addr as *const libc::sockaddr_in);
                    let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
                    // Skip link-local 169.254.x.x unless no better, skip VPN utun tunnels
                    let is_vpn = name.starts_with("utun")
                        || name.starts_with("tun")
                        || name.starts_with("ppp")
                        || name.starts_with("gif")
                        || name.starts_with("stf")
                        || name.starts_with("awdl")
                        || name.starts_with("llw")
                        || name.starts_with("anpi");
                    if !is_vpn && !ip.is_unspecified() && !ip.is_loopback() && seen.insert(ip) {
                        let oct = ip.octets();
                        if !(oct[0] == 169 && oct[1] == 254) {
                            let (prio, kind, label) = classify_interface(&name, ip);
                            results.push((name, ip, prio, kind, label));
                        }
                    }
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
    }
    results
}

#[cfg(not(unix))]
fn enumerate_ipv4_interfaces() -> Vec<(String, Ipv4Addr, u8, String, String)> {
    // Portable fallback via UDP connect trick (never actually sends a packet)
    let mut results = Vec::new();
    for probe in ["192.168.137.1:80", "192.168.43.1:80", "172.20.10.1:80", "192.168.1.1:80"] {
        if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(SocketAddr::V4(addr)) = sock.local_addr() {
                    let ip = *addr.ip();
                    if !ip.is_loopback()
                        && !ip.is_unspecified()
                        && !results.iter().any(|r: &(String, Ipv4Addr, u8, String, String)| r.1 == ip)
                    {
                        let (prio, kind, label) = classify_interface("net", ip);
                        results.push(("net".into(), ip, prio, kind, label));
                    }
                }
            }
        }
    }
    results
}

pub fn has_active_hotspot(endpoints: &[NetworkEndpoint]) -> bool {
    endpoints
        .iter()
        .any(|e| e.kind == "hotspot" || e.kind == "phone_hotspot")
}

/// Open macOS System Settings -> Sharing so user can toggle Internet Sharing (Mac Hotspot) in 1 click.
pub fn open_hotspot_settings() -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.Sharing-Settings.extension")
            .status()
            .map_err(|e| format!("Failed to open System Settings: {e}"))?;
        if status.success() {
            return Ok("Opened macOS Sharing settings — enable Internet Sharing to share Wi-Fi hotspot without any router.".into());
        }
        Err("System Settings returned non-zero status".into())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("Automatic Hotspot Settings shortcut is only available on macOS.".into())
    }
}

/// Spawn UDP broadcast discovery responder + beacon so Mac ↔ Mac / Mac ↔ Windows instances auto-find each other.
pub fn spawn_discovery_service(
    self_id: String,
    self_name: String,
    http_port: u16,
    peers: Arc<RwLock<HashMap<String, PeerInfo>>>,
) {
    tokio::spawn(async move {
        let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), DISCOVERY_PORT);
        let socket = match create_reuse_udp_socket(bind_addr) {
            Ok(s) => s,
            Err(_) => return, // Gracefully skip if another instance already bound discovery port
        };
        let _ = socket.set_broadcast(true);
        let socket = Arc::new(socket);

        // Beacon broadcaster task
        let tx_sock = socket.clone();
        let tx_id = self_id.clone();
        let tx_name = self_name.clone();
        tokio::spawn(async move {
            let beacon = DiscoveryBeacon {
                magic: BEACON_MAGIC.into(),
                id: tx_id,
                name: tx_name,
                os: std::env::consts::OS.into(),
                port: http_port,
            };
            let payload = match serde_json::to_vec(&beacon) {
                Ok(p) => p,
                Err(_) => return,
            };
            let bcast = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), DISCOVERY_PORT);
            loop {
                let _ = tx_sock.send_to(&payload, bcast).await;
                // Also send directed broadcast to detected /24 hotspot subnets
                for (_, ip, _, _, _) in enumerate_ipv4_interfaces() {
                    let o = ip.octets();
                    let directed = SocketAddr::new(
                        IpAddr::V4(Ipv4Addr::new(o[0], o[1], o[2], 255)),
                        DISCOVERY_PORT,
                    );
                    let _ = tx_sock.send_to(&payload, directed).await;
                }
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        });

        // Listener task
        let mut buf = [0u8; 2048];
        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, src)) => {
                    if let Ok(beacon) = serde_json::from_slice::<DiscoveryBeacon>(&buf[..len]) {
                        if beacon.magic == BEACON_MAGIC && beacon.id != self_id {
                            let now = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);
                            let ip = src.ip().to_string();
                            let url = format!("http://{ip}:{}", beacon.port);
                            let mut map = peers.write().await;
                            map.insert(
                                beacon.id.clone(),
                                PeerInfo {
                                    id: beacon.id,
                                    name: beacon.name,
                                    os: beacon.os,
                                    ip,
                                    port: beacon.port,
                                    url,
                                    last_seen_epoch: now,
                                },
                            );
                            // Prune stale peers older than 20s
                            map.retain(|_, p| now.saturating_sub(p.last_seen_epoch) <= 20);
                        }
                    }
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
            }
        }
    });
}

/// One-shot UDP peer discovery for CLI (`crossxfer discover`).
pub async fn discover_peers(timeout: Duration) -> Result<Vec<PeerInfo>, String> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .map_err(|e| format!("UDP bind failed: {e}"))?;
    let _ = socket.set_broadcast(true);
    let mut found: HashMap<String, PeerInfo> = HashMap::new();

    // Listen on a separate ephemeral bound socket to receive broadcasts
    let rx_socket = create_reuse_udp_socket(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        DISCOVERY_PORT,
    ))
    .ok();

    let probe = serde_json::to_vec(&DiscoveryBeacon {
        magic: BEACON_MAGIC.into(),
        id: "probe".into(),
        name: "CrossXfer CLI".into(),
        os: std::env::consts::OS.into(),
        port: 0,
    })
    .unwrap_or_default();

    let bcast = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), DISCOVERY_PORT);
    let _ = socket.send_to(&probe, bcast).await;

    let deadline = tokio::time::Instant::now() + timeout;
    let mut buf = [0u8; 2048];
    if let Some(rx) = rx_socket {
        while tokio::time::Instant::now() < deadline {
            let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
            match tokio::time::timeout(rem, rx.recv_from(&mut buf)).await {
                Ok(Ok((len, src))) => {
                    if let Ok(b) = serde_json::from_slice::<DiscoveryBeacon>(&buf[..len]) {
                        if b.magic == BEACON_MAGIC && b.port > 0 && b.id != "probe" {
                            let ip = src.ip().to_string();
                            found.insert(
                                b.id.clone(),
                                PeerInfo {
                                    id: b.id,
                                    name: b.name,
                                    os: b.os,
                                    url: format!("http://{ip}:{}", b.port),
                                    ip,
                                    port: b.port,
                                    last_seen_epoch: crate::transfer::now_epoch(),
                                },
                            );
                        }
                    }
                }
                _ => break,
            }
        }
    }
    Ok(found.into_values().collect())
}

#[cfg(unix)]
fn create_reuse_udp_socket(addr: SocketAddr) -> std::io::Result<UdpSocket> {
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM, 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let yes: libc::c_int = 1;
    unsafe {
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            &yes as *const _ as *const libc::c_void,
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
        #[cfg(target_os = "macos")]
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEPORT,
            &yes as *const _ as *const libc::c_void,
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
    }
    let v4 = match addr {
        SocketAddr::V4(v) => v,
        SocketAddr::V6(_) => {
            unsafe { libc::close(fd) };
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "IPv4 required",
            ));
        }
    };
    let sin = libc::sockaddr_in {
        #[cfg(target_os = "macos")]
        sin_len: std::mem::size_of::<libc::sockaddr_in>() as u8,
        sin_family: libc::AF_INET as libc::sa_family_t,
        sin_port: v4.port().to_be(),
        sin_addr: libc::in_addr {
            s_addr: u32::from_ne_bytes(v4.ip().octets()),
        },
        sin_zero: [0; 8],
    };
    let rc = unsafe {
        libc::bind(
            fd,
            &sin as *const _ as *const libc::sockaddr,
            std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
        )
    };
    if rc != 0 {
        let err = std::io::Error::last_os_error();
        unsafe { libc::close(fd) };
        return Err(err);
    }
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL, 0);
        libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
    }
    use std::os::unix::io::FromRawFd;
    let std_sock = unsafe { std::net::UdpSocket::from_raw_fd(fd) };
    UdpSocket::from_std(std_sock)
}

#[cfg(not(unix))]
fn create_reuse_udp_socket(addr: SocketAddr) -> std::io::Result<UdpSocket> {
    let std_sock = std::net::UdpSocket::bind(addr)?;
    std_sock.set_nonblocking(true)?;
    UdpSocket::from_std(std_sock)
}
