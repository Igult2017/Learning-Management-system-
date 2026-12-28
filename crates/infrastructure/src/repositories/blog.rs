//! Blog Repository Implementation

use application::common::BlogListParams;
use application::ports::BlogRepository;
use async_trait::async_trait;
use domain::{
    blog::BlogPost,
    enums::BlogPostStatus,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct BlogRepositoryImpl {
    pool: PgPool,
}

impl BlogRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BlogRepository for BlogRepositoryImpl {
    async fn create(&self, post: &BlogPost) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO blog_posts (id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(uuid::Uuid::from_bytes(post.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.author_id.0.to_bytes()))
        .bind(&post.title)
        .bind(&post.slug)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(&post.featured_image)
        .bind(post.status.as_ref())
        .bind(post.published_at)
        .bind(post.created_at)
        .bind(post.updated_at)
        .bind(post.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BlogPost>> {
        let row = sqlx::query(
            "SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at, version
             FROM blog_posts WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_blog_post))
    }

    async fn get_by_slug(&self, slug: String) -> DomainResult<Option<BlogPost>> {
        let row = sqlx::query(
            "SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at, version
             FROM blog_posts WHERE slug = $1",
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_blog_post))
    }

    async fn update(&self, post: &BlogPost) -> DomainResult<()> {
        sqlx::query(
            "UPDATE blog_posts SET author_id = $2, title = $3, slug = $4, content = $5, excerpt = $6,
             featured_image = $7, status = $8, published_at = $9, updated_at = $10, version = $11
             WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(post.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.author_id.0.to_bytes()))
        .bind(&post.title)
        .bind(&post.slug)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(&post.featured_image)
        .bind(post.status.as_ref())
        .bind(post.published_at)
        .bind(post.updated_at)
        .bind(post.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM blog_posts WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: BlogListParams,
    ) -> DomainResult<domain::PaginatedResult<BlogPost>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at, version
             FROM blog_posts",
        );

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<BlogPost> = rows.into_iter().map(map_row_to_blog_post).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM blog_posts")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }
}

fn map_row_to_blog_post(row: sqlx::postgres::PgRow) -> BlogPost {
    BlogPost {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        author_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("author_id").into_bytes(),
        )),
        title: row.get("title"),
        slug: row.get("slug"),
        content: row.get("content"),
        excerpt: row.get("excerpt"),
        featured_image: row.get("featured_image"),
        author_name: row.get("author_name"),
        status: row.get::<String, _>("status").parse::<BlogPostStatus>().unwrap(),
        published_at: row.get("published_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
