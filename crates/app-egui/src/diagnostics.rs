use crate::settings::Role;
use app_core::api::build_router;
use app_core::ProductConfig;
use lan_net::LanClient;
use std::path::Path;
use tokio::runtime::Runtime;

/// Support diagnostics behind `--check`: prints PASS/FAIL per item to
/// the console (and log file) and returns false if anything failed.
/// Deliberately never prints secrets.
pub fn run_check(
    rt: &Runtime,
    config: &ProductConfig,
    data_dir: &Path,
    role: Option<Role>,
    client_base: Option<String>,
) -> bool {
    let mut all_pass = true;
    let mut check = |name: &str, ok: bool, detail: String| {
        println!("[{}] {name}: {detail}", if ok { "PASS" } else { "FAIL" });
        tracing::info!(check = name, ok, detail, "diagnostic");
        if !ok {
            all_pass = false;
        }
    };

    println!(
        "notes-starter {} diagnostic check",
        env!("CARGO_PKG_VERSION")
    );
    let dir_ok = std::fs::create_dir_all(data_dir).is_ok()
        && std::fs::write(data_dir.join(".check-write"), b"ok").is_ok();
    if dir_ok {
        let _ = std::fs::remove_file(data_dir.join(".check-write"));
    }
    check("data dir writable", dir_ok, data_dir.display().to_string());

    match role {
        None => check(
            "role",
            true,
            "none saved — first-run picker would show".into(),
        ),
        Some(Role::Standalone) => check("role", true, "standalone (no server started)".into()),
        Some(Role::Host) => {
            let addr = config.bind_addr();
            match std::net::TcpListener::bind(addr) {
                Ok(_) => check("host port bind", true, addr.to_string()),
                Err(e) => check(
                    "host port bind",
                    false,
                    format!("{addr}: {e} (port in use?)"),
                ),
            }
        }
        Some(Role::Client) => match client_base {
            Some(base) => match LanClient::new(base.clone()) {
                Ok(client) => match rt.block_on(client.health()) {
                    Ok(info) => check(
                        "host reachable",
                        info.protocol_version == lan_net::protocol::PROTOCOL_VERSION,
                        format!(
                            "{} ({}) protocol {}",
                            info.host_name, info.display_name, info.protocol_version
                        ),
                    ),
                    Err(e) => check("host reachable", false, format!("{base}: {e}")),
                },
                Err(e) => check("host reachable", false, format!("{base}: {e}")),
            },
            None => check(
                "host reachable",
                false,
                "no host address saved or given".into(),
            ),
        },
    }
    all_pass
}

/// Developer/support mode (`--serve-only --mode host`): run the host
/// HTTP server and mDNS advertisement without opening a window.
/// Used by CI smoke tests on GPU-less runners and for terminal
/// debugging; end users never need it. Blocks until killed.
pub fn serve_only(
    rt: &Runtime,
    config: &ProductConfig,
    data_dir: &Path,
    host_name: &str,
) -> anyhow::Result<()> {
    let (state, _router) = app_core::host::build_host(config.clone(), data_dir, host_name)?;
    let addr = config.bind_addr();
    let listener = rt
        .block_on(tokio::net::TcpListener::bind(addr))
        .map_err(|e| anyhow::anyhow!("Could not bind {addr}: {e}. Is the app already running?"))?;
    let advertiser =
        match lan_net::discovery::advertise(&config.lan, &state.host_id, &state.host_name) {
            Ok(advertiser) => Some(advertiser),
            Err(e) => {
                tracing::warn!("mDNS unavailable, manual address still works: {e}");
                None
            }
        };
    println!("notes-starter serve-only listening on {addr} (Ctrl+C to stop)");
    tracing::info!("serve-only listening on {addr}");
    let result = rt.block_on(lan_net::server::serve_on(listener, build_router(state)));
    if let Some(advertiser) = &advertiser {
        advertiser.shutdown();
    }
    result.map_err(|e| anyhow::anyhow!("host server stopped: {e}"))
}
