# rpow2-rust 🔨

**Reusable Proofs of Work — rebuilt in Rust**

A tribute to [Hal Finney's original RPOW (2004)](https://nakamotoinstitute.org/finney/rpow/index.html), reimplemented in Rust for maximum performance.

> "RPOW works by creating tokens representing proof that work was done — they can be passed from person to person and exchanged, but never double-spent." — Hal Finney

---

## Why Rust?

| | JavaScript | C (original) | Rust (this) |
|---|---|---|---|
| SHA-256 speed | ~1x | ~3x | ~3-5x |
| Multi-core | Limited | Manual threads | `rayon` auto |
| Memory safety | GC pauses | Unsafe | Zero-cost |
| Throughput (diff=20) | ~500K H/s | ~2M H/s | ~8M+ H/s |

---

## Features

- ⛏️ **Single & parallel mining** — `rayon` scales to all CPU cores automatically
- 🔗 **Token exchange chain** — spend a token, receive a new one (original RPOW concept)
- 🛡️ **Double-spend protection** — `sled` embedded database tracks spent tokens
- 🌐 **REST API** — `axum`-based async HTTP server
- ✅ **Verification endpoint** — validate any proof-of-work

---

## Quick Start

```bash
# Clone & run
git clone https://github.com/YOUR_USERNAME/rpow2-rust
cd rpow2-rust
cargo run --release

# Server starts at http://localhost:3000
```

---

## API

### `POST /mint` — Mine a new token
```json
// Request
{ "data": "hello-world", "difficulty": 16, "parallel": true }

// Response
{
  "token": {
    "id": "0000abcd...",
    "data": "hello-world",
    "nonce": 38291,
    "difficulty": 16,
    "created_at": "2026-05-08T07:55:00Z",
    "spent": false
  },
  "iterations": 38292,
  "elapsed_ms": 42
}
```

### `POST /exchange` — Exchange token (RPOW chain)
```json
// Request
{ "token_id": "0000abcd..." }

// Response — old token marked spent, new token issued
{
  "old_token_id": "0000abcd...",
  "new_token": { "id": "0000ef12...", ... }
}
```

### `POST /verify` — Verify a proof-of-work
```json
// Request
{ "data": "hello-world", "nonce": 38291, "difficulty": 16 }

// Response
{ "valid": true, "token_id": "0000abcd..." }
```

---

## Difficulty Guide

| Difficulty | Expected iterations | Use case |
|---|---|---|
| 8 | ~256 | Testing |
| 16 | ~65,536 | Anti-spam |
| 20 | ~1,048,576 | Rate limiting |
| 24 | ~16,777,216 | High-value tokens |

---

## Project Structure

```
src/
├── main.rs      — Entry point
├── mining.rs    — SHA-256 PoW engine (single + parallel)
├── token.rs     — Token structs & serialization
├── registry.rs  — Sled DB token store + double-spend guard
└── server.rs    — Axum HTTP routes
```

---

## License

MIT — Dedicated to the memory of Hal Finney (1956–2014)
