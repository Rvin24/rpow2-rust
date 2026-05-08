//! Token Registry — persistent store using sled embedded database
//! Ensures each token can only be spent/exchanged once

use std::sync::Arc;
use sled::Db;
use crate::token::RpowToken;

#[derive(Clone)]
pub struct TokenRegistry {
    db: Arc<Db>,
}

impl TokenRegistry {
    pub fn open(path: &str) -> sled::Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db: Arc::new(db) })
    }

    /// Store a newly minted token
    pub fn store(&self, token: &RpowToken) -> sled::Result<()> {
        let value = serde_json::to_vec(token).expect("serialize token");
        self.db.insert(token.id.as_bytes(), value)?;
        Ok(())
    }

    /// Get token by ID
    pub fn get(&self, token_id: &str) -> Option<RpowToken> {
        self.db.get(token_id.as_bytes()).ok()?.map(|bytes| {
            serde_json::from_slice(&bytes).expect("deserialize token")
        })
    }

    /// Attempt to spend a token — returns new token ID if successful
    /// Returns None if token not found or already spent
    pub fn exchange(&self, token_id: &str) -> Option<RpowToken> {
        let mut token = self.get(token_id)?;

        if token.spent {
            return None; // Double-spend rejected
        }

        // Mark old token as spent
        token.spent = true;
        let value = serde_json::to_vec(&token).expect("serialize");
        self.db.insert(token.id.as_bytes(), value).ok()?;

        // Derive new token from old token's hash (chain of trust)
        let new_hash = token.derive_next();
        let new_token = RpowToken::new(
            format!("exchange:{}", token_id),
            0,
            new_hash,
            token.difficulty,
        );

        self.store(&new_token).ok()?;
        Some(new_token)
    }

    /// Check if a token exists and is unspent
    pub fn is_valid(&self, token_id: &str) -> bool {
        self.get(token_id).map(|t| !t.spent).unwrap_or(false)
    }
}
