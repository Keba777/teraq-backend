use crate::domain::entities::Business;
use crate::domain::repositories::BusinessRepository;
use crate::error::AppResult;
use uuid::Uuid;
use chrono::Utc;
use std::sync::Arc;

pub struct BusinessService<R: BusinessRepository> {
    repo: Arc<R>,
}

impl<R: BusinessRepository> BusinessService<R> {
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        owner_id: Uuid,
        name: String,
        slug: String,
        timezone: String,
    ) -> AppResult<Business> {
        let now = Utc::now();
        let business = Business {
            id: Uuid::new_v4(),
            owner_user_id: owner_id,
            name,
            slug,
            timezone,
            created_at: now,
            updated_at: now,
        };

        self.repo.create(business).await
    }

    pub async fn get_by_owner(&self, owner_id: Uuid) -> AppResult<Vec<Business>> {
        self.repo.find_by_owner(owner_id).await
    }
}
