mod client;
mod config;
mod network;
mod server;
mod transfer;
mod ui;
mod usb;

#[cfg(test)]
mod tests;

use config::{default_transfer_dir, AppConfig, APP_NAME, DEFAULT_PORT};
use server::AppState;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("serve");

    let exit_code = match cmd {
        "serve" | "--port" | "--dir" | "--open" => run_serve(&args).await,
        "send" => run_send(&args[1..]).await,
        "receive" | "recv" => run_receive(&args[1..]).await,
        "discover" => run_discover().await,
        "usb" => run_usb().await,
        "bench" => run_bench(&args[1..]).await,
        "help" | "-h" | "--help" => {
            print_usage();
            Ok(())
        }
        "version" | "-V" | "--version" => {
            println!("{APP_NAME} v{} ({}/{})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
            Ok(())
        }
        other => {
            eprintln!("Unknown command: {other}");
            print_usage();
            Err("Invalid command".into())
        }
    };

    if let Err(e) = exit_code {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn print_usage() {
    println!(
        "{APP_NAME} v{} — Lightweight Rust USB + Hotspot File Transfer (Apple Silicon M1+ & Cross-Platform)

USAGE:
    crossxfer serve [--port 47830] [--dir <path>] [--pin <6digits>] [--no-auth] [--open]
    crossxfer send <http://ip:port> <local_file> [--token <pin_or_token>]
    crossxfer receive <http://ip:port> <remote_name> <dest_file> [--token <pin_or_token>]
    crossxfer discover
    crossxfer usb
    crossxfer bench [--mb 64]
",
        env!("CARGO_PKG_VERSION")
    );
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == flag {
            return it.next().cloned();
        }
        if let Some(v) = a.strip_prefix(&format!("{flag}=")) {
            return Some(v.to_string());
        }
    }
    None
}

async fn run_serve(args: &[String]) -> Result<(), String> {
    let port: u16 = flag_value(args, "--port")
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let dir = flag_value(args, "--dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_transfer_dir);
    let pin = flag_value(args, "--pin");
    let require_auth = !args.iter().any(|a| a == "--no-auth");
    let auto_open = args.iter().any(|a| a == "--open");

    let cfg = AppConfig::new(dir.clone(), port, None, pin, require_auth, true);
    let current_pin = cfg.current_pin().await;
    let peers = Arc::new(RwLock::new(HashMap::new()));
    let self_id = config::generate_id();

    network::spawn_discovery_service(
        self_id.clone(),
        cfg.device_name.clone(),
        port,
        peers.clone(),
    );

    let state = AppState {
        config: cfg.clone(),
        tracker: transfer::TransferTracker::new(),
        peers,
        started_at: Instant::now(),
    };
    let app = server::build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("Failed to bind {addr}: {e}"))?;

    let endpoints = network::list_endpoints(port, &cfg.token);
    println!("================================================");
    println!("  {APP_NAME} v{} ({}/{})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    println!("  Local UI  : http://127.0.0.1:{port}");
    println!("  Shared Dir: {}", cfg.current_dir().await.display());
    println!("  Pair PIN  : {current_pin}");
    for ep in &endpoints {
        println!("  [{:<13}] {} ({})", ep.interface, ep.url, ep.label);
    }
    println!("================================================");

    if auto_open {
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open")
            .arg(format!("http://127.0.0.1:{port}"))
            .spawn();
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| format!("Server error: {e}"))
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    println!("\nShutting down {APP_NAME}...");
}

async fn run_send(args: &[String]) -> Result<(), String> {
    if args.len() < 2 {
        return Err("Usage: crossxfer send <http://ip:port> <local_file> [--token <pin>]".into());
    }
    let url = &args[0];
    let file = PathBuf::from(&args[1]);
    let auth = flag_value(args, "--token");
    let msg = client::send_file(url, &file, auth.as_deref()).await?;
    println!("{msg}");
    Ok(())
}

async fn run_receive(args: &[String]) -> Result<(), String> {
    if args.len() < 3 {
        return Err(
            "Usage: crossxfer receive <http://ip:port> <remote_name> <dest_file> [--token <pin>]"
                .into(),
        );
    }
    let auth = flag_value(args, "--token");
    let msg = client::receive_file(&args[0], &args[1], PathBuf::from(&args[2]).as_path(), auth.as_deref()).await?;
    println!("{msg}");
    Ok(())
}

async fn run_discover() -> Result<(), String> {
    println!("Scanning local network / hotspot for CrossXfer peers (3s)...");
    let peers = network::discover_peers(Duration::from_secs(3)).await?;
    if peers.is_empty() {
        println!("No peers found.");
    } else {
        for p in peers {
            println!("{} ({}) -> {}", p.name, p.os, p.url);
        }
    }
    Ok(())
}

async fn run_usb() -> Result<(), String> {
    let devices = usb::list_all_devices().await;
    if devices.is_empty() {
        println!("No USB Android or iPhone devices detected.");
        return Ok(());
    }
    for d in devices {
        println!(
            "[{}] {} ({}) status={} speed={}",
            d.id,
            d.name,
            d.manufacturer,
            d.status,
            d.link_speed.as_deref().unwrap_or("unknown")
        );
    }
    Ok(())
}

async fn run_bench(args: &[String]) -> Result<(), String> {
    let mb: usize = flag_value(args, "--mb")
        .and_then(|s| s.parse().ok())
        .unwrap_or(64);
    println!("Running {mb} MB atomic streaming + SHA-256 integrity benchmark...");
    let report = server::run_internal_benchmark(mb * 1024 * 1024).await?;
    println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
    Ok(())
}
