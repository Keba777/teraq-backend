use crate::domain::entities::{Queue, QueueSession};
use crate::error::AppResult;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait QueueRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Queue>>;
    async fn find_by_public_code(&self, code: &str) -> AppResult<Option<Queue>>;
    async fn find_by_business(&self, business_id: Uuid) -> AppResult<Vec<Queue>>;
    async fn create(&self, queue: Queue) -> AppResult<Queue>;
    async fn update(&self, queue: Queue) -> AppResult<Queue>;
    
    // Session management
    async fn create_session(&self, session: QueueSession) -> AppResult<QueueSession>;
    async fn find_session_by_id(&self, id: Uuid) -> AppResult<Option<QueueSession>>;
    async fn find_active_session(&self, queue_id: Uuid) -> AppResult<Option<QueueSession>>;
    async fn update_session(&self, session: QueueSession) -> AppResult<QueueSession>;
}
