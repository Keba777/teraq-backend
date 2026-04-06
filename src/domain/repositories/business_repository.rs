use crate::domain::entities::Business;
use crate::error::AppResult;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait BusinessRepository: Send + Sync {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Business>>;
    async fn find_by_owner(&self, owner_id: Uuid) -> AppResult<Vec<Business>>;
    async fn find_by_slug(&self, slug: &str) -> AppResult<Option<Business>>;
    async fn create(&self, business: Business) -> AppResult<Business>;
    async fn update(&self, business: Business) -> AppResult<Business>;
}
