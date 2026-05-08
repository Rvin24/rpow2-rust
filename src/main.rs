mod mining;
mod token;
mod server;
mod registry;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🔨 rpow2-rust — Reusable Proofs of Work (Rust Edition)");
    tracing::info!("Tribute to Hal Finney's original RPOW (2004)");

    server::run().await;
}
