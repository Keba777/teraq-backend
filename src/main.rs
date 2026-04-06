use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use backend::{
    config::AppConfig, 
    setup_database, 
    interfaces::http::{create_router, AppState},
    infrastructure::db::postgres::{
        PostgresUserRepository, PostgresBusinessRepository, 
        PostgresQueueRepository, PostgresTicketRepository
    },
    application::services::{
        auth::AuthService, business::BusinessService, 
        queue::QueueService, ticket::TicketService
    }
};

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

    // 4. Initialize Repositories (Infrastructure Layer)
    let user_repo = Arc::new(PostgresUserRepository::new(db.clone()));
    let business_repo = Arc::new(PostgresBusinessRepository::new(db.clone()));
    let queue_repo = Arc::new(PostgresQueueRepository::new(db.clone()));
    let ticket_repo = Arc::new(PostgresTicketRepository::new(db.clone()));

    // 5. Initialize Services (Application Layer) with concrete repository types
    let auth_service = Arc::new(AuthService::new(user_repo.clone()));
    let business_service = Arc::new(BusinessService::new(business_repo.clone()));
    let queue_service = Arc::new(QueueService::new(queue_repo.clone()));
    let ticket_service = Arc::new(TicketService::new(ticket_repo.clone(), queue_repo.clone()));

    // 6. Build Shared AppState and Router
    let (tx, _) = tokio::sync::broadcast::channel(1024);
    let state = AppState {
        db: db.clone(),
        config: config.clone(),
        tx,
        auth_service,
        business_service,
        queue_service,
        ticket_service,
    };

    let app = create_router(state);

    // 7. Start Server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.expect("Failed to start server");
}
