use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;

use crate::entity::business;
use crate::error::AppResult;

pub struct BusinessService;

impl BusinessService {
    pub async fn create(
        db: &DatabaseConnection,
        owner_id: Uuid,
        name: String,
        slug: String,
        timezone: String,
    ) -> AppResult<business::Model> {
        let now = Utc::now().fixed_offset();
        
        let new_business = business::ActiveModel {
            id: Set(Uuid::new_v4()),
            owner_user_id: Set(owner_id),
            name: Set(name),
            slug: Set(slug),
            timezone: Set(timezone),
            created_at: Set(now),
            updated_at: Set(now),
        };

        new_business.insert(db).await.map_err(|e| e.into())
    }

    pub async fn get_by_owner(
        db: &DatabaseConnection,
        owner_id: Uuid,
    ) -> AppResult<Vec<business::Model>> {
        business::Entity::find()
            .filter(business::Column::OwnerUserId.eq(owner_id))
            .all(db)
            .await
            .map_err(|e| e.into())
    }
}
