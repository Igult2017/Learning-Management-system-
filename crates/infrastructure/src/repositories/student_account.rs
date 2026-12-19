use domain::{
    entities::StudentAccount,
    value_objects::EntityId,
    errors::{DomainError, DomainResult},
};
use sqlx::PgPool;
use std::sync::Arc;
use async_trait::async_trait;

#[derive(Clone)]
pub struct StudentAccountRepositoryImpl {
    pool: std::sync::Arc<PgPool>,
}

impl StudentAccountRepositoryImpl {
    pub fn new(pool: std::sync::Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl crate::repositories::StudentAccountRepository for StudentAccountRepositoryImpl {
    async fn create(&self, _: &StudentAccount) -> DomainResult<()> { Ok(()) }
    async fn get_by_id(&self, _: EntityId) -> DomainResult<Option<StudentAccount>> { Ok(None) }
    async fn update(&self, _: &StudentAccount) -> DomainResult<()> { Ok(()) }
    async fn delete(&self, _: EntityId) -> DomainResult<()> { Ok(()) }
    async fn get_by_student(&self, _: EntityId) -> DomainResult<Option<StudentAccount>> { Ok(None) }
}