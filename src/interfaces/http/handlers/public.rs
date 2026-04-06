use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::domain::entities::{Queue, QueueTicket};
use crate::error::AppResult;
use crate::interfaces::http::AppState;

#[derive(Serialize)]
pub struct PublicQueueResponse {
    pub queue: Queue,
    pub active_session_id: Option<Uuid>,
}

pub async fn get_queue_by_code(
    Path(code): Path<String>,
    State(state): State<AppState>,
) -> AppResult<Json<PublicQueueResponse>> {
    // Correct call to get_by_public_code
    let queue = state.queue_service.get_by_public_code(&code).await?;
    let session = state.queue_service.get_active_session(queue.id).await?;
    
    Ok(Json(PublicQueueResponse {
        queue,
        active_session_id: session.map(|s| s.id),
    }))
}

#[derive(Deserialize)]
pub struct JoinQueueRequest {
    pub display_name: String,
    pub phone_number: Option<String>,
}

pub async fn join_session(
    Path(session_id): Path<Uuid>,
    State(state): State<AppState>,
    Json(payload): Json<JoinQueueRequest>,
) -> AppResult<Json<QueueTicket>> {
    let ticket = state.ticket_service.join(
        &state.tx,
        session_id,
        payload.display_name,
        payload.phone_number,
    )
    .await?;
    
    Ok(Json(ticket))
}

#[derive(Serialize)]
pub struct TicketStatusResponse {
    pub ticket: QueueTicket,
    pub ahead_count: i64,
}

pub async fn get_ticket_status(
    Path(ticket_id): Path<Uuid>,
    State(state): State<AppState>,
) -> AppResult<Json<TicketStatusResponse>> {
    let (ticket, ahead_count) = state.ticket_service.get_ticket_status(ticket_id).await?;
    
    Ok(Json(TicketStatusResponse {
        ticket,
        ahead_count,
    }))
}
