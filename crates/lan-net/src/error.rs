use thiserror::Error;

pub type Result<T> = std::result::Result<T, NetError>;

#[derive(Debug, Error)]
pub enum NetError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("database: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("discovery: {0}")]
    Discovery(String),
    #[error("pairing: {0}")]
    Pairing(String),
    #[error("token store: {0}")]
    TokenStore(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("remote {status}: {message}")]
    Remote { status: u16, message: String },
    #[error("invalid address: {0}")]
    InvalidAddress(String),
}

impl NetError {
    pub fn discovery(message: impl Into<String>) -> Self {
        Self::Discovery(message.into())
    }

    pub fn pairing(message: impl Into<String>) -> Self {
        Self::Pairing(message.into())
    }
}
