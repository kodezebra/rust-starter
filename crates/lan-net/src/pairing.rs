use crate::{NetError, Result};
use chrono::{DateTime, Duration, Utc};
use rand::{Rng, RngCore};
use sha2::{Digest, Sha256};
use std::{sync::Mutex, time::Duration as StdDuration};

const MAX_ATTEMPTS: u32 = 3;

#[derive(Clone, Debug)]
pub struct PairStartInfo {
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
struct Session {
    code: String,
    expires_at: DateTime<Utc>,
    attempts: u32,
}

/// Host-side pairing sessions. `start()` is called in-process by the
/// host UI only — the code is never exposed over HTTP. Clients prove
/// possession of the code via `POST /api/v1/pair/complete`.
pub struct PairingService {
    session: Mutex<Option<Session>>,
    ttl: Duration,
}

impl Default for PairingService {
    fn default() -> Self {
        Self::new()
    }
}

impl PairingService {
    pub fn new() -> Self {
        Self::with_ttl(StdDuration::from_secs(120))
    }

    pub fn with_ttl(ttl: StdDuration) -> Self {
        Self {
            session: Mutex::new(None),
            ttl: Duration::from_std(ttl).unwrap_or_else(|_| Duration::minutes(2)),
        }
    }

    pub fn start(&self) -> PairStartInfo {
        let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
        let expires_at = Utc::now() + self.ttl;
        let info = PairStartInfo {
            code: code.clone(),
            expires_at,
        };
        *self.session.lock().expect("pairing lock poisoned") = Some(Session {
            code,
            expires_at,
            attempts: 0,
        });
        info
    }

    pub fn verify(&self, code: &str) -> Result<()> {
        let mut guard = self.session.lock().expect("pairing lock poisoned");
        let Some(session) = guard.as_mut() else {
            return Err(NetError::pairing("no pairing in progress"));
        };
        if Utc::now() > session.expires_at {
            *guard = None;
            return Err(NetError::pairing("pairing code expired"));
        }
        if session.code == code.trim() {
            *guard = None;
            return Ok(());
        }
        session.attempts += 1;
        if session.attempts >= MAX_ATTEMPTS {
            *guard = None;
            return Err(NetError::pairing("too many attempts; start pairing again"));
        }
        Err(NetError::pairing("invalid pairing code"))
    }

    pub fn active_code(&self) -> Option<PairStartInfo> {
        let guard = self.session.lock().expect("pairing lock poisoned");
        let session = guard.as_ref()?;
        if Utc::now() > session.expires_at {
            return None;
        }
        Some(PairStartInfo {
            code: session.code.clone(),
            expires_at: session.expires_at,
        })
    }
}

/// 256-bit random token, hex-encoded. Returned to the client once.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex_encode(&bytes)
}

/// Only this hash is stored server-side.
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex_encode(&digest)
}

/// Display names come from other machines: strip control
/// characters so a hostile or buggy client can't smuggle newlines
/// or terminal escapes into logs/UI (the KDE Connect lesson).
pub fn sanitize_device_name(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_code_verifies_once() {
        let svc = PairingService::new();
        let info = svc.start();
        assert_eq!(info.code.len(), 6);
        svc.verify(&info.code).unwrap();
        assert!(svc.verify(&info.code).is_err());
    }

    #[test]
    fn wrong_codes_lock_after_three_attempts() {
        let svc = PairingService::new();
        let info = svc.start();
        let wrong = if info.code == "000000" {
            "111111"
        } else {
            "000000"
        };
        for _ in 0..3 {
            assert!(svc.verify(wrong).is_err());
        }
        assert!(svc.verify(&info.code).is_err());
    }

    #[test]
    fn expired_code_is_rejected() {
        let svc = PairingService::with_ttl(StdDuration::from_millis(1));
        let info = svc.start();
        std::thread::sleep(StdDuration::from_millis(10));
        assert!(svc.verify(&info.code).is_err());
    }

    #[test]
    fn device_names_are_sanitized() {
        assert_eq!(sanitize_device_name("  Desk PC\n"), "Desk PC");
        assert_eq!(sanitize_device_name("a\u{1b}[31mb"), "a[31mb");
        assert_eq!(sanitize_device_name("\u{0}\u{7}"), "");
    }

    #[test]
    fn tokens_are_long_and_hashed() {
        let token = new_token();
        assert_eq!(token.len(), 64);
        assert_eq!(hash_token(&token).len(), 64);
        assert_ne!(hash_token(&token), token);
        assert_ne!(new_token(), new_token());
    }
}
