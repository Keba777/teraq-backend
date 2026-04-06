use crate::domain::entities::User;
use crate::domain::repositories::UserRepository;
use crate::entity::user;
use crate::error::AppResult;
use async_trait::async_trait;
use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;

pub struct PostgresUserRepository {
    db: DatabaseConnection,
}

impl PostgresUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<User>> {
        let model = user::Entity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(|m| User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            full_name: m.full_name,
            role: m.role,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn find_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let model = user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await?;
        Ok(model.map(|m| User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            full_name: m.full_name,
            role: m.role,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn create(&self, user: User) -> AppResult<User> {
        let now = Utc::now().fixed_offset();
        let active_model = user::ActiveModel {
            id: Set(user.id),
            email: Set(user.email),
            password_hash: Set(user.password_hash),
            full_name: Set(user.full_name),
            role: Set(user.role),
            created_at: Set(now),
            updated_at: Set(now),
        };

        let m = active_model.insert(&self.db).await?;
        Ok(User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            full_name: m.full_name,
            role: m.role,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn update(&self, user: User) -> AppResult<User> {
        let now = Utc::now().fixed_offset();
        let active_model = user::ActiveModel {
            id: Set(user.id),
            email: Set(user.email),
            password_hash: Set(user.password_hash),
            full_name: Set(user.full_name),
            role: Set(user.role),
            updated_at: Set(now),
            ..Default::default()
        };

        let m = active_model.update(&self.db).await?;
        Ok(User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            full_name: m.full_name,
            role: m.role,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }
}
