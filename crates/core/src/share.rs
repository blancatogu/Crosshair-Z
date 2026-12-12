//! Share codes: `CZ1:` followed by base64url (no padding) of compact JSON.

use crate::model::Crosshair;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

pub const PREFIX: &str = "CZ1:";
const MAX_CODE_LEN: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum ShareError {
    MissingPrefix,
    TooLong,
    BadEncoding,
    BadJson,
}

impl std::fmt::Display for ShareError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ShareError::MissingPrefix => "not a Crosshair Z code (expected it to start with CZ1:)",
            ShareError::TooLong => "code is too long",
            ShareError::BadEncoding => "code is corrupted (bad base64)",
            ShareError::BadJson => "code does not contain a valid crosshair",
        })
    }
}

impl std::error::Error for ShareError {}

pub fn encode(ch: &Crosshair) -> String {
    let json = serde_json::to_string(ch).expect("crosshair always serialises");
    format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(json))
}

/// Decode and sanitise a share code. Surrounding whitespace is ignored.
pub fn decode(code: &str) -> Result<Crosshair, ShareError> {
    let code = code.trim();
    if code.len() > MAX_CODE_LEN {
        return Err(ShareError::TooLong);
    }
    let body = code.strip_prefix(PREFIX).ok_or(ShareError::MissingPrefix)?;
    let bytes = URL_SAFE_NO_PAD
        .decode(body.trim_end_matches('='))
        .map_err(|_| ShareError::BadEncoding)?;
    let mut ch: Crosshair = serde_json::from_slice(&bytes).map_err(|_| ShareError::BadJson)?;
    ch.sanitize();
    Ok(ch)
}
