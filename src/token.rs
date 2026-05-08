//! RPOW Token structure — hashcash-style token that can be redeemed once
//! and exchanged for a new token (sequential reuse)

use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpowToken {
    pub id: String,           // hex-encoded SHA-256 hash
    pub data: String,         // original input data / challenge
    pub nonce: u64,           // winning nonce
    pub difficulty: u8,       // bits of difficulty
    pub created_at: DateTime<Utc>,
    pub spent: bool,
}

impl RpowToken {
    pub fn new(data: String, nonce: u64, hash: [u8; 32], difficulty: u8) -> Self {
        Self {
            id: hex::encode(hash),
            data,
            nonce,
            difficulty,
            created_at: Utc::now(),
            spent: false,
        }
    }

    /// Derive the next token by hashing this token's ID (chain of trust)
    pub fn derive_next(&self) -> [u8; 32] {
        let bytes = hex::decode(&self.id).expect("valid hex");
        Sha256::digest(&bytes).into()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MintRequest {
    pub data: String,
    pub difficulty: u8,
    pub parallel: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MintResponse {
    pub token: RpowToken,
    pub iterations: u64,
    pub elapsed_ms: u128,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExchangeRequest {
    pub token_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExchangeResponse {
    pub old_token_id: String,
    pub new_token: RpowToken,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyRequest {
    pub data: String,
    pub nonce: u64,
    pub difficulty: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyResponse {
    pub valid: bool,
    pub token_id: Option<String>,
}
