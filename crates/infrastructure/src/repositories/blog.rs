//! Blog Repository Implementation

use application::common::BlogListParams;
use async_trait::async_trait;
use domain::{
    enums::BlogPostStatus,
    errors::{DomainError, DomainResult},
    value_objects::{EntityId, PaginatedResult},
    BlogPost, BlogPostStatus,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

/// Blog Repository Implementation
pub struct BlogRepositoryImpl {
    pool: PgPool,
}

impl BlogRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl application::ports::BlogRepository for BlogRepositoryImpl {
    async fn create(&self, post: &BlogPost) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO blog_posts (id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            post.id.0 as uuid::Uuid,
            post.author_id.0 as uuid::Uuid,
            post.title,
            post.slug,
            post.content,
            post.excerpt,
            post.featured_image,
            post.status as BlogPostStatus,
            post.published_at,
            post.created_at,
            post.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BlogPost>> {
        let row = sqlx::query!(
            r#"
            SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at
            FROM blog_posts WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_blog_post))
    }

    async fn get_by_slug(&self, slug: String) -> DomainResult<Option<BlogPost>> {
        let row = sqlx::query!(
            r#"
            SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at
            FROM blog_posts WHERE slug = $1
            "#,
            slug
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_blog_post))
    }

    async fn update(&self, post: &BlogPost) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE blog_posts
            SET title = $2, slug = $3, content = $4, excerpt = $5, featured_image = $6,
                status = $7, published_at = $8, updated_at = $9
            WHERE id = $1
            "#,
            post.id.0 as uuid::Uuid,
            post.title,
            post.slug,
            post.content,
            post.excerpt,
            post.featured_image,
            post.status as BlogPostStatus,
            post.published_at,
            post.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM blog_posts WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(&self, params: BlogListParams) -> DomainResult<PaginatedResult<BlogPost>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            r#"
            SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at
            FROM blog_posts
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.search {
            param_count += 1;
            conditions.push(format!(
                "(title ILIKE ${} OR content ILIKE ${} OR excerpt ILIKE ${})",
                param_count, param_count + 1, param_count + 2
            ));
        }
        if let Some(status) = &params.status {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }
        if let Some(author_id) = &params.author_id {
            param_count += 1;
            conditions.push(format!("author_id = ${}", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<BlogPost> = rows.into_iter().map(map_row_to_blog_post).collect();

        let count_query = if conditions.is_empty() {
            "SELECT COUNT(*) FROM blog_posts".to_string()
        } else {
            format!("SELECT COUNT(*) FROM blog_posts WHERE {}", conditions.join(" AND "))
        };

        let total = sqlx::query_scalar::<_, i64>(&count_query)
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_published_posts(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>> {
        let params = BlogListParams {
            status: Some("published".to_string()),
            ..params
        };
        self.list(params).await
    }
}

fn map_row_to_blog_post(row: sqlx::postgres::PgRow) -> BlogPost {
    BlogPost {
        id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        author_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("author_id").into_bytes(),
        )),
        title: row.get("title"),
        slug: row.get("slug"),
        content: row.get("content"),
        excerpt: row.get("description"), // Note: blog.rs uses 'description' but domain uses 'excerpt'
        featured_image: row.get("featured_image"),
        status: row.get("status"),
        published_at: row.get("published_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: 1,
    }
}
