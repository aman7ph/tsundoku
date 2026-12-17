use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::utils::metadata::LinkMetadata;

// One shared column list, joined into each query at compile time (SQLx needs literals)
macro_rules! columns {
    () => {
        "id, category_id, url, title, description, visited, shareable, image_url, icon_url, created_at, updated_at"
    };
}

#[derive(Serialize, FromRow, ToSchema)]
pub struct Resource {
    pub id: Uuid,
    pub category_id: Uuid,
    #[schema(example = "https://docs.rs/axum")]
    pub url: String,
    #[schema(example = "axum documentation")]
    pub title: Option<String>,
    #[schema(example = "Good reference for extractors and routing")]
    pub description: Option<String>,
    /// You have actually opened and read it
    pub visited: bool,
    /// Worth sharing with other people
    pub shareable: bool,
    /// The page's own picture, found when the link was saved
    pub image_url: Option<String>,
    /// The site's icon, found when the link was saved
    pub icon_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateResource {
    #[schema(example = "https://docs.rs/axum")]
    pub url: String,
    /// Leave out to use the page's own title
    #[schema(example = "axum documentation")]
    pub title: Option<String>,
    #[schema(example = "Good reference for extractors and routing")]
    pub description: Option<String>,
    #[serde(default)]
    pub visited: bool,
    #[serde(default)]
    pub shareable: bool,
}

/// Every field is optional: a missing field stays unchanged.
/// For `title` and `description`, an empty string clears the value.
#[derive(Deserialize, ToSchema)]
pub struct UpdateResource {
    pub url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub visited: Option<bool>,
    pub shareable: Option<bool>,
}

impl Resource {
    pub async fn list(
        pool: &PgPool,
        user_id: Uuid,
        category_id: Uuid,
        visited: Option<bool>,
        shareable: Option<bool>,
    ) -> Result<Vec<Resource>, sqlx::Error> {
        sqlx::query_as::<_, Resource>(concat!(
            "SELECT ",
            columns!(),
            " FROM resources
             WHERE user_id = $1
               AND category_id = $2
               AND ($3::boolean IS NULL OR visited = $3)
               AND ($4::boolean IS NULL OR shareable = $4)
             ORDER BY created_at DESC"
        ))
        .bind(user_id)
        .bind(category_id)
        .bind(visited)
        .bind(shareable)
        .fetch_all(pool)
        .await
    }

    // Returns None when the category does not belong to this user.
    // A title sent by the app wins over the page's own title.
    pub async fn create(
        pool: &PgPool,
        user_id: Uuid,
        category_id: Uuid,
        input: &CreateResource,
        metadata: &LinkMetadata,
    ) -> Result<Option<Resource>, sqlx::Error> {
        sqlx::query_as::<_, Resource>(concat!(
            "INSERT INTO resources
                 (user_id, category_id, url, title, description, visited, shareable,
                  image_url, icon_url)
             SELECT $1::uuid, c.id, $3::text, $4::text, $5::text, $6::boolean, $7::boolean,
                    $8::text, $9::text
             FROM categories c
             WHERE c.id = $2 AND c.user_id = $1
             RETURNING ",
            columns!()
        ))
        .bind(user_id)
        .bind(category_id)
        .bind(&input.url)
        .bind(input.title.as_deref().or(metadata.title.as_deref()))
        .bind(&input.description)
        .bind(input.visited)
        .bind(input.shareable)
        .bind(&metadata.image_url)
        .bind(&metadata.icon_url)
        .fetch_optional(pool)
        .await
    }

    /// Adds a title, image or icon that arrived after the link was saved.
    /// Values that are already there are kept.
    pub async fn fill_metadata(
        pool: &PgPool,
        id: Uuid,
        metadata: &LinkMetadata,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE resources SET
                 title     = COALESCE(title, $2::text),
                 image_url = COALESCE(image_url, $3::text),
                 icon_url  = COALESCE(icon_url, $4::text)
             WHERE id = $1",
        )
        .bind(id)
        .bind(&metadata.title)
        .bind(&metadata.image_url)
        .bind(&metadata.icon_url)
        .execute(pool)
        .await?;

        Ok(())
    }

    // Returns None when the resource does not exist or is not this user's
    pub async fn update(
        pool: &PgPool,
        user_id: Uuid,
        id: Uuid,
        input: &UpdateResource,
    ) -> Result<Option<Resource>, sqlx::Error> {
        sqlx::query_as::<_, Resource>(concat!(
            "UPDATE resources SET
                 url         = COALESCE($3::text, url),
                 title       = CASE WHEN $4::text IS NULL THEN title
                                    ELSE NULLIF($4::text, '') END,
                 description = CASE WHEN $5::text IS NULL THEN description
                                    ELSE NULLIF($5::text, '') END,
                 visited     = COALESCE($6::boolean, visited),
                 shareable   = COALESCE($7::boolean, shareable),
                 updated_at  = now()
             WHERE id = $1 AND user_id = $2
             RETURNING ",
            columns!()
        ))
        .bind(id)
        .bind(user_id)
        .bind(&input.url)
        .bind(&input.title)
        .bind(&input.description)
        .bind(input.visited)
        .bind(input.shareable)
        .fetch_optional(pool)
        .await
    }

    // Returns true when a row was deleted
    pub async fn delete(pool: &PgPool, user_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM resources WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
