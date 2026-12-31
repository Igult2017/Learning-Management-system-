//! Eligibility Rule Repository Implementation

use application::common::{
    EligibilityRule, EligibilityRuleFilters, EligibilityRuleListParams, EntityId,
    PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Eligibility Rule Repository Trait
#[async_trait]
pub trait EligibilityRuleRepository: Send + Sync {
    async fn create(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<EligibilityRule>>;
    async fn get_course_rules(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRule>>;
    async fn update(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: EligibilityRuleListParams) -> DomainResult<PaginatedResult<EligibilityRule>>;
}

/// Eligibility Rule Repository Implementation
pub struct EligibilityRuleRepositoryImpl {
    pool: PgPool,
}

impl EligibilityRuleRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_rule(&self, row: sqlx::postgres::PgRow) -> EligibilityRule {
        EligibilityRule {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            course_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            rule_type: row.get("rule_type"),
            rule_value: row.get("rule_value"),
            is_required: row.get("is_required"),
            description: row.get("description"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl EligibilityRuleRepository for EligibilityRuleRepositoryImpl {
    async fn create(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO eligibility_rules (id, course_id, rule_type, rule_value, is_required, description, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            id,
            Uuid::from_bytes(rule.course_id.into_bytes()),
            rule.rule_type,
            rule.rule_value,
            rule.is_required,
            rule.description,
            now,
            now,
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(EligibilityRule {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..rule.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<EligibilityRule>> {
        let row = sqlx::query!(
            "SELECT * FROM eligibility_rules WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_rule(r)))
    }

    async fn get_course_rules(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRule>> {
        let rows = sqlx::query!(
            "SELECT * FROM eligibility_rules WHERE course_id = $1 ORDER BY created_at ASC",
            Uuid::from_bytes(course_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_rule(r)).collect())
    }

    async fn update(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE eligibility_rules SET rule_type = $1, rule_value = $2, is_required = $3, description = $4, updated_at = $5, version = version + 1 WHERE id = $6",
            rule.rule_type,
            rule.rule_value,
            rule.is_required,
            rule.description,
            chrono::Utc::now(),
            Uuid::from_bytes(rule.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(rule.id).await?.ok_or(DomainError::NotFound("Eligibility rule not found".into()))
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM eligibility_rules WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, params: application::common::EligibilityRuleListParams) -> DomainResult<application::common::PaginatedResult<application::common::EligibilityRule>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM eligibility_rules ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM eligibility_rules")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::EligibilityRule> = rows.into_iter().map(|r| self.map_rule(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}