use dyna_queue_manager::{build_router, create_sqs_client, Config};
use tracing_subscriber;
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    // Create SQS client
    let sqs_client = create_sqs_client().await;
    
    // Create app state
    let state = dyna_queue_manager::AppState {
        sqs_client: std::sync::Arc::new(sqs_client),
        queues: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
    };

    // Build router
    let app = build_router(state);

    // Get config
    let config = Config::default();
    
    // Parse the address from the config
    let addr = format!("{}:{}", config.bind_addr, config.port).parse::<SocketAddr>()?;
    
    tracing::info!("Starting server on {}", addr);

    // Run the server using axum 0.7 API
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await?;

    Ok(())
}

async fn shutdown_signal() {
    // Simple shutdown signal - just await ctrl_c
    tokio::signal::ctrl_c().await.expect("failed to receive ctrl_c");
}