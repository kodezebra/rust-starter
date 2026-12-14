//! Product core: domain + database + services + HTTP API.
//! The `notes` modules are the worked example a cloned starter replaces.

pub mod api;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod host;
pub mod services;

pub use api::AppState;
pub use config::ProductConfig;
pub use error::{AppError, Result};
