use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::sync::Arc;

use crate::domain::entities::User;
use crate::domain::repositories::UserRepository;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: i64,
    pub role: String,
}

pub struct AuthService<R: UserRepository> {
    repo: Arc<R>,
}

impl<R: UserRepository> AuthService<R> {
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    pub fn hash_password(&self, password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| AppError::InternalError)?
            .to_string();
        Ok(password_hash)
    }

    pub fn verify_password(&self, password: &str, hash: &str) -> AppResult<bool> {
        let parsed_hash = PasswordHash::new(hash).map_err(|_| AppError::InternalError)?;
        let argon2 = Argon2::default();
        Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }

    pub fn generate_token(&self, user_id: Uuid, role: &str, secret: &str) -> AppResult<String> {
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
        &self,
        email: String,
        password: String,
        full_name: String,
    ) -> AppResult<User> {
        let password_hash = self.hash_password(&password)?;
        let now = Utc::now();
        
        let user = User {
            id: Uuid::new_v4(),
            email,
            password_hash,
            full_name,
            role: "owner".to_owned(),
            created_at: now,
            updated_at: now,
        };

        self.repo.create(user).await.map_err(|e| {
            if e.to_string().contains("unique constraint") {
                AppError::BadRequest("Email already exists".into())
            } else {
                e
            }
        })
    }

    pub async fn login(
        &self,
        email: &str,
        password: &str,
        secret: &str,
    ) -> AppResult<(User, String)> {
        let user = self.repo.find_by_email(email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid credentials".into()))?;

        if !self.verify_password(password, &user.password_hash)? {
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        let token = self.generate_token(user.id, &user.role, secret)?;

        Ok((user, token))
    }
}
