use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;
use rand::{distributions::Alphanumeric, Rng};
use tokio::sync::broadcast;

use crate::entity::{queue, queue_session};
use crate::error::{AppError, AppResult};
use crate::application::events::QueueEvent;

pub struct QueueService;

impl QueueService {
    pub async fn create(
        db: &DatabaseConnection,
        business_id: Uuid,
        name: String,
    ) -> AppResult<queue::Model> {
        let now = Utc::now().fixed_offset();
        let public_code: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(8)
            .map(char::from)
            .collect();
            
        let new_queue = queue::ActiveModel {
            id: Set(Uuid::new_v4()),
            business_id: Set(business_id),
            name: Set(name),
            status: Set("active".to_owned()),
            public_code: Set(public_code),
            allow_anonymous_join: Set(true),
            created_at: Set(now),
            updated_at: Set(now),
        };

        new_queue.insert(db).await.map_err(|e| e.into())
    }

    pub async fn get_by_business(
        db: &DatabaseConnection,
        business_id: Uuid,
    ) -> AppResult<Vec<queue::Model>> {
        queue::Entity::find()
            .filter(queue::Column::BusinessId.eq(business_id))
            .all(db)
            .await
            .map_err(|e| e.into())
    }

    pub async fn get_by_public_code(
        db: &DatabaseConnection,
        public_code: &str,
    ) -> AppResult<queue::Model> {
        queue::Entity::find()
            .filter(queue::Column::PublicCode.eq(public_code))
            .one(db)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn start_session(
        db: &DatabaseConnection,
        tx: &broadcast::Sender<QueueEvent>,
        queue_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<queue_session::Model> {
        // 1. Check if there's already an active session
        let existing = Self::get_active_session(db, queue_id).await?;
        if existing.is_some() {
            return Err(AppError::BadRequest("A session is already active for this queue".into()));
        }

        // 2. Create new session
        let now = Utc::now().fixed_offset();
        let session = queue_session::ActiveModel {
            id: Set(Uuid::new_v4()),
            queue_id: Set(queue_id),
            started_by_user_id: Set(user_id),
            started_at: Set(now),
            status: Set("active".to_owned()),
            created_at: Set(now),
            ..Default::default()
        };

        let result = session.insert(db).await.map_err(|e| e.into())?;

        // 3. Broadcast Event
        let _ = tx.send(QueueEvent::SessionStarted {
            queue_id,
            session_id: result.id,
        });

        Ok(result)
    }

    pub async fn get_active_session(
        db: &DatabaseConnection,
        queue_id: Uuid,
    ) -> AppResult<Option<queue_session::Model>> {
        queue_session::Entity::find()
            .filter(queue_session::Column::QueueId.eq(queue_id))
            .filter(queue_session::Column::Status.eq("active"))
            .one(db)
            .await
            .map_err(|e| e.into())
    }

    pub async fn update_status(
        db: &DatabaseConnection,
        queue_id: Uuid,
        status: &str,
    ) -> AppResult<queue::Model> {
        let queue = queue::Entity::find_by_id(queue_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;

        let mut queue: queue::ActiveModel = queue.into();
        queue.status = Set(status.to_owned());
        queue.updated_at = Set(Utc::now().fixed_offset());
        
        queue.update(db).await.map_err(|e| e.into())
    }
}
