//! Core Proof-of-Work mining engine using SHA-256

use sha2::{Sha256, Digest};
use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct MineResult {
    pub nonce: u64,
    pub hash: [u8; 32],
    pub difficulty: u8,
    pub iterations: u64,
}

/// Single-threaded mining (low difficulty)
pub fn mine(data: &str, difficulty: u8) -> MineResult {
    let target_bytes = (difficulty / 8) as usize;
    let target_bits  = difficulty % 8;

    for nonce in 0u64..u64::MAX {
        let input = format!("{}:{}", data, nonce);
        let hash: [u8; 32] = Sha256::digest(input.as_bytes()).into();

        if meets_difficulty(&hash, target_bytes, target_bits) {
            return MineResult { nonce, hash, difficulty, iterations: nonce + 1 };
        }
    }
    unreachable!()
}

/// Parallel mining using rayon — scales to all CPU cores
pub fn mine_parallel(data: &str, difficulty: u8) -> MineResult {
    let target_bytes = (difficulty / 8) as usize;
    let target_bits  = difficulty % 8;
    let data = data.to_string();

    let chunk_size = 1_000_000u64;

    for chunk_start in (0u64..).step_by(chunk_size as usize) {
        let result = (chunk_start..chunk_start + chunk_size)
            .into_par_iter()
            .find_any(|&nonce| {
                let input = format!("{}:{}", data, nonce);
                let hash: [u8; 32] = Sha256::digest(input.as_bytes()).into();
                meets_difficulty(&hash, target_bytes, target_bits)
            });

        if let Some(nonce) = result {
            let input = format!("{}:{}", data, nonce);
            let hash: [u8; 32] = Sha256::digest(input.as_bytes()).into();
            return MineResult {
                nonce,
                hash,
                difficulty,
                iterations: nonce + 1,
            };
        }
    }
    unreachable!()
}

/// Verify a proof-of-work token
pub fn verify(data: &str, nonce: u64, difficulty: u8) -> bool {
    let target_bytes = (difficulty / 8) as usize;
    let target_bits  = difficulty % 8;
    let input = format!("{}:{}", data, nonce);
    let hash: [u8; 32] = Sha256::digest(input.as_bytes()).into();
    meets_difficulty(&hash, target_bytes, target_bits)
}

fn meets_difficulty(hash: &[u8; 32], target_bytes: usize, target_bits: u8) -> bool {
    // Check full zero bytes
    if !hash[..target_bytes].iter().all(|&b| b == 0) {
        return false;
    }
    // Check remaining bits
    if target_bits > 0 {
        let mask = 0xFF_u8 >> target_bits;
        return hash[target_bytes] <= mask;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mine_and_verify_difficulty_8() {
        let result = mine("test-data", 8);
        assert!(verify("test-data", result.nonce, 8));
    }

    #[test]
    fn test_parallel_mine() {
        let result = mine_parallel("parallel-test", 8);
        assert!(verify("parallel-test", result.nonce, 8));
    }

    #[test]
    fn test_verify_rejects_wrong_nonce() {
        let result = mine("hello", 8);
        assert!(!verify("hello", result.nonce + 1, 8));
    }
}
