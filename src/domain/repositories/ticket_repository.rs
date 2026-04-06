use crate::domain::entities::QueueTicket;
use crate::error::AppResult;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait TicketRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<QueueTicket>>;
    async fn find_by_session(&self, session_id: Uuid) -> AppResult<Vec<QueueTicket>>;
    async fn find_active_tickets_by_session(&self, session_id: Uuid) -> AppResult<Vec<QueueTicket>>;
    async fn find_next_waiting_ticket_by_session(&self, session_id: Uuid) -> AppResult<Option<QueueTicket>>;
    async fn create(&self, ticket: QueueTicket) -> AppResult<QueueTicket>;
    async fn update(&self, ticket: QueueTicket) -> AppResult<QueueTicket>;
    async fn get_last_ticket_number(&self, session_id: Uuid) -> AppResult<i32>;
}
