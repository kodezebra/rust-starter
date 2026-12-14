//! Small reusable LAN host/client layer.
//!
//! One product-independent HTTP server/client with mDNS discovery,
//! code pairing, and device tokens. A product supplies its identity
//! ([`LanConfig`]), its database connection, and its own Axum routes;
//! everything network-shaped is shared here.

pub mod client;
pub mod config;
pub mod connection;
pub mod discovery;
#[cfg(feature = "egui-ui")]
pub mod egui_ui;
pub mod error;
pub mod pairing;
pub mod protocol;
pub mod registry;
pub mod server;
pub mod store;

pub use client::LanClient;
pub use config::{LanConfig, DEFAULT_PORT};
pub use connection::ConnectionState;
pub use error::{NetError, Result};
pub use pairing::PairingService;
pub use server::LanState;
pub use store::TokenStore;
