use crate::api::{build_router, AppState};
use crate::config::ProductConfig;
use crate::db;
use crate::error::{AppError, Result};
use crate::services::notes_service::NotesService;
use axum::Router;
use lan_net::discovery;
use lan_net::pairing::PairingService;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

pub fn build_state_with_connection(
    config: ProductConfig,
    conn: Connection,
    host_name: impl Into<String>,
    host_id: impl Into<String>,
) -> AppState {
    let db = Arc::new(Mutex::new(conn));
    AppState {
        service: NotesService::new(db.clone()),
        pairing: Arc::new(PairingService::new()),
        db,
        config,
        host_id: host_id.into(),
        host_name: host_name.into(),
    }
}

pub fn build_state(
    config: ProductConfig,
    db_path: &Path,
    host_name: impl Into<String>,
) -> Result<AppState> {
    let conn = db::open(db_path)?;
    db::init_schema(&conn)?;
    let host_id = host_id_for(db_path.parent().unwrap_or(Path::new(".")))?;
    Ok(build_state_with_connection(
        config, conn, host_name, host_id,
    ))
}

/// In-memory state for tests: fixed host id, no files, no mDNS.
pub fn build_state_in_memory(config: ProductConfig) -> AppState {
    let conn = Connection::open_in_memory().expect("in-memory db");
    db::init_schema(&conn).expect("schema");
    build_state_with_connection(
        config,
        conn,
        "Test Host",
        "11111111-1111-1111-1111-111111111111",
    )
}

pub fn build_host(
    config: ProductConfig,
    data_dir: &Path,
    host_name: impl Into<String>,
) -> Result<(AppState, Router)> {
    let db_path = config.db_path(data_dir);
    let state = build_state(config, &db_path, host_name)?;
    let router = build_router(state.clone());
    Ok((state, router))
}

pub async fn serve_host(
    config: ProductConfig,
    data_dir: &Path,
    host_name: impl Into<String>,
) -> Result<()> {
    let host_name = host_name.into();
    let (state, router) = build_host(config.clone(), data_dir, host_name.clone())?;
    let advertiser = if config.lan.port != 0 {
        discovery::advertise(&config.lan, &state.host_id, &host_name).ok()
    } else {
        None
    };
    lan_net::server::serve(router, config.bind_addr())
        .await
        .map_err(AppError::from)?;
    if let Some(advertiser) = &advertiser {
        advertiser.shutdown();
    }
    Ok(())
}

pub async fn serve_on_listener(
    listener: tokio::net::TcpListener,
    state: AppState,
) -> std::result::Result<(), lan_net::NetError> {
    lan_net::server::serve_on(listener, build_router(state)).await
}

fn host_id_for(data_dir: &Path) -> Result<String> {
    let path: PathBuf = data_dir.join("host_id.txt");
    if let Ok(text) = std::fs::read_to_string(&path) {
        let trimmed = text.trim();
        if Uuid::parse_str(trimmed).is_ok() {
            return Ok(trimmed.to_string());
        }
    }
    let id = Uuid::new_v4().to_string();
    std::fs::create_dir_all(data_dir)?;
    std::fs::write(&path, format!("{id}\n"))?;
    Ok(id)
}
