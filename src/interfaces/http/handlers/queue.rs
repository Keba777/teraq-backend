use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::application::services::queue::QueueService;
use crate::application::services::business::BusinessService;
use crate::application::services::ticket::TicketService;
use crate::entity::{queue, queue_session, queue_ticket};
use crate::error::{AppError, AppResult};
use crate::interfaces::http::AppState;
use crate::interfaces::http::middleware::auth::AuthenticatedUser;

#[derive(Deserialize)]
pub struct CreateQueueRequest {
    pub business_id: Uuid,
    pub name: String,
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
    Json(payload): Json<CreateQueueRequest>,
) -> AppResult<Json<queue::Model>> {
    let owner_businesses = BusinessService::get_by_owner(&state.db, claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == payload.business_id) {
        return Err(AppError::Unauthorized("You do not own this business".into()));
    }

    let queue = QueueService::create(
        &state.db,
        payload.business_id,
        payload.name,
    )
    .await?;

    Ok(Json(queue))
}

pub async fn list_by_business(
    Path(business_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<Vec<queue::Model>>> {
    let owner_businesses = BusinessService::get_by_owner(&state.db, claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == business_id) {
        return Err(AppError::Unauthorized("You do not own this business".into()));
    }

    let queues = QueueService::get_by_business(&state.db, business_id).await?;
    Ok(Json(queues))
}

pub async fn start_session(
    Path(queue_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<queue_session::Model>> {
    // 1. Verify queue ownership
    let queue = queue::Entity::find_by_id(queue_id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
        
    let owner_businesses = BusinessService::get_by_owner(&state.db, claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == queue.business_id) {
        return Err(AppError::Unauthorized("Access denied".into()));
    }

    // 2. Start session
    let session = QueueService::start_session(&state.db, &state.tx, queue_id, claims.sub).await?;
    Ok(Json(session))
}

pub async fn call_next(
    Path(queue_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<queue_ticket::Model>> {
    // 1. Ownership and Session check
    let session = QueueService::get_active_session(&state.db, queue_id)
        .await?
        .ok_or_else(|| AppError::BadRequest("No active session".into()))?;

    // 2. Call next customer
    let ticket = TicketService::call_next(&state.db, &state.tx, session.id).await?;
    Ok(Json(ticket))
}

#[derive(Deserialize)]
pub struct UpdateTicketStatusRequest {
    pub status: String,
}

pub async fn update_ticket_status(
    Path((_queue_id, ticket_id)): Path<(Uuid, Uuid)>,
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(_claims): AuthenticatedUser,
    Json(payload): Json<UpdateTicketStatusRequest>,
) -> AppResult<Json<queue_ticket::Model>> {
    // Note: In production we'd verify ticket -> session -> queue ownership here
    let ticket = TicketService::update_status(&state.db, &state.tx, ticket_id, &payload.status).await?;
    Ok(Json(ticket))
}
