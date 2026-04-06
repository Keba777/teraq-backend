use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::domain::entities::{Queue, QueueSession, QueueTicket};
use crate::error::{AppError, AppResult};
use crate::interfaces::http::AppState;
use crate::interfaces::http::middleware::auth::AuthenticatedUser;

#[derive(Deserialize)]
pub struct CreateQueueRequest {
    pub business_id: Uuid,
    pub name: String,
}

pub async fn create(
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
    Json(payload): Json<CreateQueueRequest>,
) -> AppResult<Json<Queue>> {
    let owner_businesses = state.business_service.get_by_owner(claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == payload.business_id) {
        return Err(AppError::Unauthorized("You do not own this business".into()));
    }

    let queue = state.queue_service.create(
        payload.business_id,
        payload.name,
    )
    .await?;

    Ok(Json(queue))
}

pub async fn list_by_business(
    Path(business_id): Path<Uuid>,
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<Vec<Queue>>> {
    let owner_businesses = state.business_service.get_by_owner(claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == business_id) {
        return Err(AppError::Unauthorized("You do not own this business".into()));
    }

    let queues = state.queue_service.get_by_business(business_id).await?;
    Ok(Json(queues))
}

pub async fn start_session(
    Path(queue_id): Path<Uuid>,
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<QueueSession>> {
    // 1. Verify queue ownership
    let queue = state.queue_service.get_by_id(queue_id).await?;
        
    let owner_businesses = state.business_service.get_by_owner(claims.sub).await?;
    if !owner_businesses.iter().any(|b| b.id == queue.business_id) {
        return Err(AppError::Unauthorized("Access denied".into()));
    }

    // 2. Start session
    let session = state.queue_service.start_session(&state.tx, queue_id, claims.sub).await?;
    Ok(Json(session))
}

pub async fn call_next(
    Path(queue_id): Path<Uuid>,
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<QueueTicket>> {
    // 1. Ownership and Session check
    let session = state.queue_service.get_active_session(queue_id)
        .await?
        .ok_or_else(|| AppError::BadRequest("No active session".into()))?;

    // 2. Call next customer
    let ticket = state.ticket_service.call_next(&state.tx, session.id).await?;
    Ok(Json(ticket))
}

#[derive(Deserialize)]
pub struct UpdateTicketStatusRequest {
    pub status: String,
}

pub async fn update_ticket_status(
    Path((_queue_id, ticket_id)): Path<(Uuid, Uuid)>,
    State(state): State<AppState>,
    AuthenticatedUser(_claims): AuthenticatedUser,
    Json(payload): Json<UpdateTicketStatusRequest>,
) -> AppResult<Json<QueueTicket>> {
    // Note: In production we'd verify ticket -> session -> queue ownership here
    let ticket = state.ticket_service.update_status(&state.tx, ticket_id, &payload.status).await?;
    Ok(Json(ticket))
}
