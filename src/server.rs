//! Axum HTTP server exposing RPOW endpoints

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use std::time::Instant;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::{
    mining,
    registry::TokenRegistry,
    token::*,
};

#[derive(Clone)]
pub struct AppState {
    pub registry: TokenRegistry,
}

pub async fn run() {
    let registry = TokenRegistry::open("./rpow2.db")
        .expect("Failed to open token registry");

    let state = AppState { registry };

    let app = Router::new()
        .route("/",          get(health))
        .route("/mint",      post(mint_token))
        .route("/exchange",  post(exchange_token))
        .route("/verify",    post(verify_token))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = "0.0.0.0:3000";
    tracing::info!("🚀 Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "rpow2-rust OK"
}

/// POST /mint — Mine a new RPOW token
async fn mint_token(
    State(state): State<AppState>,
    Json(req): Json<MintRequest>,
) -> Result<Json<MintResponse>, StatusCode> {
    if req.difficulty < 4 || req.difficulty > 32 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let start = Instant::now();
    let use_parallel = req.parallel.unwrap_or(req.difficulty >= 16);

    let result = if use_parallel {
        tokio::task::spawn_blocking({
            let data = req.data.clone();
            let diff = req.difficulty;
            move || mining::mine_parallel(&data, diff)
        }).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else {
        tokio::task::spawn_blocking({
            let data = req.data.clone();
            let diff = req.difficulty;
            move || mining::mine(&data, diff)
        }).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    };

    let elapsed_ms = start.elapsed().as_millis();
    let token = RpowToken::new(req.data, result.nonce, result.hash, req.difficulty);

    state.registry.store(&token).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    tracing::info!(
        token_id = %token.id,
        difficulty = req.difficulty,
        iterations = result.iterations,
        elapsed_ms = elapsed_ms,
        "Token minted"
    );

    Ok(Json(MintResponse {
        token,
        iterations: result.iterations,
        elapsed_ms,
    }))
}

/// POST /exchange — Spend old token, receive new one (RPOW chain)
async fn exchange_token(
    State(state): State<AppState>,
    Json(req): Json<ExchangeRequest>,
) -> Result<Json<ExchangeResponse>, StatusCode> {
    let new_token = state.registry
        .exchange(&req.token_id)
        .ok_or(StatusCode::GONE)?; // 410 = token spent or not found

    tracing::info!(
        old_token = %req.token_id,
        new_token = %new_token.id,
        "Token exchanged"
    );

    Ok(Json(ExchangeResponse {
        old_token_id: req.token_id,
        new_token,
    }))
}

/// POST /verify — Verify a proof-of-work
async fn verify_token(
    Json(req): Json<VerifyRequest>,
) -> Json<VerifyResponse> {
    let valid = mining::verify(&req.data, req.nonce, req.difficulty);
    let token_id = if valid {
        use sha2::{Sha256, Digest};
        let input = format!("{}:{}", req.data, req.nonce);
        Some(hex::encode(Sha256::digest(input.as_bytes())))
    } else {
        None
    };

    Json(VerifyResponse { valid, token_id })
}
