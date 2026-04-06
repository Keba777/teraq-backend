use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use sea_orm::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entity::user;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: i64,
    pub role: String,
}

pub struct AuthService;

impl AuthService {
    pub fn hash_password(password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| AppError::InternalError)?
            .to_string();
        Ok(password_hash)
    }

    pub fn verify_password(password: &str, hash: &str) -> AppResult<bool> {
        let parsed_hash = PasswordHash::new(hash).map_err(|_| AppError::InternalError)?;
        let argon2 = Argon2::default();
        Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }

    pub fn generate_token(user_id: Uuid, role: &str, secret: &str) -> AppResult<String> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::days(7))
            .expect("valid timestamp")
            .timestamp();

        let claims = Claims {
            sub: user_id,
            exp: expiration,
            role: role.to_owned(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        )
        .map_err(|_| AppError::InternalError)
    }

    pub async fn register(
        db: &DatabaseConnection,
        email: String,
        password: String,
        full_name: String,
    ) -> AppResult<user::Model> {
        let password_hash = Self::hash_password(&password)?;
        
        let now = Utc::now().fixed_offset();
        
        let new_user = user::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email),
            password_hash: Set(password_hash),
            full_name: Set(full_name),
            role: Set("owner".to_owned()),
            created_at: Set(now),
            updated_at: Set(now),
        };

        new_user.insert(db).await.map_err(|e| {
            if e.to_string().contains("unique constraint") {
                AppError::BadRequest("Email already exists".into())
            } else {
                AppError::DatabaseError(e)
            }
        })
    }

    pub async fn login(
        db: &DatabaseConnection,
        email: &str,
        password: &str,
        secret: &str,
    ) -> AppResult<(user::Model, String)> {
        let user = user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(db)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credentials".into()))?;

        if !Self::verify_password(password, &user.password_hash)? {
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        let token = Self::generate_token(user.id, &user.role, secret)?;

        Ok((user, token))
    }
}
