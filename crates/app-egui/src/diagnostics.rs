use crate::settings::Role;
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
