//! Reuse proof: a brand-new "product" is just a state implementing
//! `LanState` plus its own route merged next to lan-net's routes.

use axum::routing::get;
use axum::{Json, Router};
use lan_net::config::LanConfig;
use lan_net::pairing::PairingService;
use lan_net::server::AuthedDevice;
use lan_net::{LanClient, LanState};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
struct EchoState {
    config: LanConfig,
    pairing: Arc<PairingService>,
    db: Arc<Mutex<Connection>>,
}

impl LanState for EchoState {
    fn lan_config(&self) -> &LanConfig {
        &self.config
    }
    fn host_id(&self) -> &str {
        "echo-host"
    }
    fn host_name(&self) -> &str {
        "Echo Host"
    }
    fn pairing(&self) -> &Arc<PairingService> {
        &self.pairing
    }
    fn lan_db(&self) -> &Arc<Mutex<Connection>> {
        &self.db
    }
}

async fn echo(_device: AuthedDevice) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "echo": true }))
}

#[tokio::test]
async fn new_product_plugs_in_with_one_protected_route() {
    let conn = Connection::open_in_memory().unwrap();
    lan_net::registry::init_devices(&conn).unwrap();
    let state = EchoState {
        config: LanConfig::new("com.example.echo", "Echo", "_echo._tcp"),
        pairing: Arc::new(PairingService::new()),
        db: Arc::new(Mutex::new(conn)),
    };
    let router = Router::new()
        .merge(lan_net::server::routes::<EchoState>())
        .route("/api/v1/echo", get(echo))
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(lan_net::server::serve_on(listener, router));

    let client = LanClient::new(format!("http://{addr}")).unwrap();
    let health = client.health().await.unwrap();
    assert_eq!(health.app_id, "com.example.echo");
    assert_eq!(health.protocol_version, lan_net::protocol::PROTOCOL_VERSION);

    let denied = client.get_json::<serde_json::Value>("/api/v1/echo").await;
    assert!(denied.is_err());

    let code = state.pairing.start().code;
    let pair = client
        .pair(&code, &Uuid::new_v4().to_string(), "Echo Tester")
        .await
        .unwrap();
    let authed = LanClient::new(format!("http://{addr}"))
        .unwrap()
        .with_token(pair.token);
    let value = authed
        .get_json::<serde_json::Value>("/api/v1/echo")
        .await
        .unwrap();
    assert_eq!(value["echo"], true);

    server.abort();
}
