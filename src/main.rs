use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use backend::{config::AppConfig, setup_database, interfaces::http::{create_router, AppState}};

#[tokio::main]
async fn main() {
    // 1. Initialize Tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "backend=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 2. Load Configuration
    let config = AppConfig::from_env();
    tracing::info!("Config loaded: {:?}", config);

    // 3. Setup Database and Run Migrations
    let db = setup_database(&config.database_url)
        .await
        .expect("Failed to setup database");
    tracing::info!("Database connected and migrations applied.");

    // 4. Build Shared AppState and Router
    let (tx, _) = tokio::sync::broadcast::channel(1024);
    let state = Arc::new(AppState {
        db,
        config: config.clone(),
        tx,
    });

    let app = create_router(state);

    // 5. Start Server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.expect("Failed to start server");
}
