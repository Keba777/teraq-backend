use crate::domain::entities::{Queue, QueueSession};
use crate::domain::repositories::QueueRepository;
use crate::entity::{queue, queue_session};
use crate::error::AppResult;
use async_trait::async_trait;
use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;

pub struct PostgresQueueRepository {
    db: DatabaseConnection,
}

impl PostgresQueueRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl QueueRepository for PostgresQueueRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Queue>> {
        let model = queue::Entity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(|m| Queue {
            id: m.id,
            business_id: m.business_id,
            name: m.name,
            status: m.status,
            public_code: m.public_code,
            allow_anonymous_join: m.allow_anonymous_join,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn find_by_public_code(&self, code: &str) -> AppResult<Option<Queue>> {
        let model = queue::Entity::find()
            .filter(queue::Column::PublicCode.eq(code))
            .one(&self.db)
            .await?;
        Ok(model.map(|m| Queue {
            id: m.id,
            business_id: m.business_id,
            name: m.name,
            status: m.status,
            public_code: m.public_code,
            allow_anonymous_join: m.allow_anonymous_join,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn find_by_business(&self, business_id: Uuid) -> AppResult<Vec<Queue>> {
        let models = queue::Entity::find()
            .filter(queue::Column::BusinessId.eq(business_id))
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(|m| Queue {
            id: m.id,
            business_id: m.business_id,
            name: m.name,
            status: m.status,
            public_code: m.public_code,
            allow_anonymous_join: m.allow_anonymous_join,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }).collect())
    }

    async fn create(&self, q: Queue) -> AppResult<Queue> {
        let now = Utc::now().fixed_offset();
        let active_model = queue::ActiveModel {
            id: Set(q.id),
            business_id: Set(q.business_id),
            name: Set(q.name),
            status: Set(q.status),
            public_code: Set(q.public_code),
            allow_anonymous_join: Set(q.allow_anonymous_join),
            created_at: Set(now),
            updated_at: Set(now),
        };

        let m = active_model.insert(&self.db).await?;
        Ok(Queue {
            id: m.id,
            business_id: m.business_id,
            name: m.name,
            status: m.status,
            public_code: m.public_code,
            allow_anonymous_join: m.allow_anonymous_join,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn update(&self, q: Queue) -> AppResult<Queue> {
        let now = Utc::now().fixed_offset();
        let active_model = queue::ActiveModel {
            id: Set(q.id),
            name: Set(q.name),
            status: Set(q.status),
            public_code: Set(q.public_code),
            allow_anonymous_join: Set(q.allow_anonymous_join),
            updated_at: Set(now),
            ..Default::default()
        };

        let m = active_model.update(&self.db).await?;
        Ok(Queue {
            id: m.id,
            business_id: m.business_id,
            name: m.name,
            status: m.status,
            public_code: m.public_code,
            allow_anonymous_join: m.allow_anonymous_join,
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn create_session(&self, s: QueueSession) -> AppResult<QueueSession> {
        let now = Utc::now().fixed_offset();
        let active_model = queue_session::ActiveModel {
            id: Set(s.id),
            queue_id: Set(s.queue_id),
            started_by_user_id: Set(s.started_by_user_id),
            started_at: Set(s.started_at.fixed_offset()),
            ended_at: Set(s.ended_at.map(|d| d.fixed_offset())),
            status: Set(s.status),
            created_at: Set(now),
        };

        let m = active_model.insert(&self.db).await?;
        Ok(QueueSession {
            id: m.id,
            queue_id: m.queue_id,
            started_by_user_id: m.started_by_user_id,
            started_at: m.started_at.into(),
            ended_at: m.ended_at.map(|d| d.into()),
            status: m.status,
            created_at: m.created_at.into(),
        })
    }

    async fn find_session_by_id(&self, id: Uuid) -> AppResult<Option<QueueSession>> {
        let model = queue_session::Entity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(|m| QueueSession {
            id: m.id,
            queue_id: m.queue_id,
            started_by_user_id: m.started_by_user_id,
            started_at: m.started_at.into(),
            ended_at: m.ended_at.map(|d| d.into()),
            status: m.status,
            created_at: m.created_at.into(),
        }))
    }

    async fn find_active_session(&self, queue_id: Uuid) -> AppResult<Option<QueueSession>> {
        let model = queue_session::Entity::find()
            .filter(queue_session::Column::QueueId.eq(queue_id))
            .filter(queue_session::Column::Status.eq("active"))
            .one(&self.db)
            .await?;
        Ok(model.map(|m| QueueSession {
            id: m.id,
            queue_id: m.queue_id,
            started_by_user_id: m.started_by_user_id,
            started_at: m.started_at.into(),
            ended_at: m.ended_at.map(|d| d.into()),
            status: m.status,
            created_at: m.created_at.into(),
        }))
    }

    async fn update_session(&self, s: QueueSession) -> AppResult<QueueSession> {
        let active_model = queue_session::ActiveModel {
            id: Set(s.id),
            ended_at: Set(s.ended_at.map(|d| d.fixed_offset())),
            status: Set(s.status),
            ..Default::default()
        };

        let m = active_model.update(&self.db).await?;
        Ok(QueueSession {
            id: m.id,
            queue_id: m.queue_id,
            started_by_user_id: m.started_by_user_id,
            started_at: m.started_at.into(),
            ended_at: m.ended_at.map(|d| d.into()),
            status: m.status,
            created_at: m.created_at.into(),
        })
    }
}
