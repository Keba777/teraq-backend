pub mod handlers;
pub mod middleware;

use axum::{
    routing::{get, post, patch}, 
    Router,
    http::{header, Method}
};
use tower_http::cors::{Any, CorsLayer};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tokio::sync::broadcast;
use axum::extract::FromRef;

use crate::config::AppConfig;
use crate::application::events::QueueEvent;
use crate::application::services::auth::AuthService;
use crate::application::services::business::BusinessService;
use crate::application::services::queue::QueueService;
use crate::application::services::ticket::TicketService;
use crate::infrastructure::db::postgres::{
    PostgresUserRepository, PostgresBusinessRepository, 
    PostgresQueueRepository, PostgresTicketRepository
};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: AppConfig,
    pub tx: broadcast::Sender<QueueEvent>,
    pub auth_service: Arc<AuthService<PostgresUserRepository>>,
    pub business_service: Arc<BusinessService<PostgresBusinessRepository>>,
    pub queue_service: Arc<QueueService<PostgresQueueRepository>>,
    pub ticket_service: Arc<TicketService<PostgresTicketRepository, PostgresQueueRepository>>,
}

// AppState already implements Clone, so State<AppState> will work perfectly.
// We don't need to manually implement FromRef if we use AppState directly as the state.

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(|| async { "Kinetic Terminal: Active" }))
        .nest("/auth", auth_routes(state.clone()))
        .nest("/businesses", business_routes(state.clone()))
        .nest("/queues", queue_routes(state.clone()))
        .nest("/public", public_routes(state.clone()))
        .layer(cors)
}

fn auth_routes(state: AppState) -> Router {
    Router::new()
        .route("/register", post(handlers::auth::register))
        .route("/login", post(handlers::auth::login))
        .with_state(state)
}

fn business_routes(state: AppState) -> Router {
    Router::new()
        .route("/", post(handlers::business::create).get(handlers::business::list))
        .with_state(state)
}

fn queue_routes(state: AppState) -> Router {
    Router::new()
        .route("/", post(handlers::queue::create))
        .route("/business/{business_id}", get(handlers::queue::list_by_business))
        .route("/{id}/start", post(handlers::queue::start_session))
        .route("/{id}/next", patch(handlers::queue::call_next))
        .route("/{id}/tickets/{ticket_id}", patch(handlers::queue::update_ticket_status))
        .with_state(state)
}

fn public_routes(state: AppState) -> Router {
    Router::new()
        .route("/queues/{code}", get(handlers::public::get_queue_by_code))
        .route("/sessions/{session_id}/join", post(handlers::public::join_session))
        .route("/tickets/{ticket_id}/status", get(handlers::public::get_ticket_status))
        .route("/queues/{id}/events", get(handlers::events::events_handler))
        .with_state(state)
}
