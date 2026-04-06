use crate::domain::entities::Business;
use crate::domain::repositories::BusinessRepository;
use crate::entity::business;
use crate::error::AppResult;
use async_trait::async_trait;
use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;

pub struct PostgresBusinessRepository {
    db: DatabaseConnection,
}

impl PostgresBusinessRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BusinessRepository for PostgresBusinessRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Business>> {
        let model = business::Entity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(|m| Business {
            id: m.id,
            owner_user_id: m.owner_user_id,
            name: m.name,
            slug: m.slug,
            timezone: m.timezone,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn find_by_owner(&self, owner_id: Uuid) -> AppResult<Vec<Business>> {
        let models = business::Entity::find()
            .filter(business::Column::OwnerUserId.eq(owner_id))
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(|m| Business {
            id: m.id,
            owner_user_id: m.owner_user_id,
            name: m.name,
            slug: m.slug,
            timezone: m.timezone,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }).collect())
    }

    async fn find_by_slug(&self, slug: &str) -> AppResult<Option<Business>> {
        let model = business::Entity::find()
            .filter(business::Column::Slug.eq(slug))
            .one(&self.db)
            .await?;
        Ok(model.map(|m| Business {
            id: m.id,
            owner_user_id: m.owner_user_id,
            name: m.name,
            slug: m.slug,
            timezone: m.timezone,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn create(&self, business: Business) -> AppResult<Business> {
        let now = Utc::now().fixed_offset();
        let active_model = business::ActiveModel {
            id: Set(business.id),
            owner_user_id: Set(business.owner_user_id),
            name: Set(business.name),
            slug: Set(business.slug),
            timezone: Set(business.timezone),
            created_at: Set(now),
            updated_at: Set(now),
        };

        let m = active_model.insert(&self.db).await?;
        Ok(Business {
            id: m.id,
            owner_user_id: m.owner_user_id,
            name: m.name,
            slug: m.slug,
            timezone: m.timezone,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn update(&self, business: Business) -> AppResult<Business> {
        let now = Utc::now().fixed_offset();
        let active_model = business::ActiveModel {
            id: Set(business.id),
            name: Set(business.name),
            slug: Set(business.slug),
            timezone: Set(business.timezone),
            updated_at: Set(now),
            ..Default::default()
        };

        let m = active_model.update(&self.db).await?;
        Ok(Business {
            id: m.id,
            owner_user_id: m.owner_user_id,
            name: m.name,
            slug: m.slug,
            timezone: m.timezone,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }
}
