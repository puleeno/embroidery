use embroidery_core::traits::Entity;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub status: PostStatus,
    pub author_id: String,
    pub category_id: Option<String>,
    pub featured_image: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
}

impl Entity for Post {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PostStatus {
    #[default]
    Draft,
    Publish,
    Private,
    Trash,
}

impl Post {
    pub fn new(title: String, content: String, author_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            excerpt: None,
            status: PostStatus::Draft,
            author_id,
            category_id: None,
            featured_image: None,
            created_at: now,
            updated_at: now,
            published_at: None,
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub content: String,
    pub slug: String,
    pub status: PageStatus,
    pub author_id: String,
    pub parent_id: Option<String>,
    pub template: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub meta: serde_json::Value,
}

impl Entity for Page {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PageStatus {
    #[default]
    Draft,
    Publish,
    Private,
    Trash,
}

impl Page {
    pub fn new(title: String, content: String, slug: String, author_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            slug,
            status: PageStatus::Draft,
            author_id,
            parent_id: None,
            template: None,
            created_at: now,
            updated_at: now,
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: UserRole,
    pub avatar: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for User {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum UserRole {
    Administrator,
    Editor,
    Author,
    Contributor,
    #[default]
    Subscriber,
}

impl User {
    pub fn new(name: String, email: String, password_hash: String, role: UserRole) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            email,
            password_hash,
            role,
            avatar: None,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size: i64,
    pub url: String,
    pub path: String,
    pub author_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub meta: serde_json::Value,
}

impl Entity for Media {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Media {
    pub fn new(
        filename: String,
        original_name: String,
        mime_type: String,
        size: i64,
        url: String,
        path: String,
        author_id: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            filename,
            original_name,
            mime_type,
            size,
            url,
            path,
            author_id,
            created_at: Utc::now(),
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Category {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Category {
    pub fn new(name: String, slug: String, description: Option<String>, parent_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            slug,
            description,
            parent_id,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime<Utc>,
}

impl Entity for Tag {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Tag {
    pub fn new(name: String, slug: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            slug,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub author_id: Option<String>,
    pub author_name: String,
    pub content: String,
    pub status: CommentStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Comment {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum CommentStatus {
    #[default]
    Pending,
    Approved,
    Spam,
    Trash,
}

impl Comment {
    pub fn new(post_id: String, author_name: String, content: String, author_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            post_id,
            author_id,
            author_name,
            content,
            status: CommentStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: serde_json::Value,
    pub autoload: bool,
    pub updated_at: DateTime<Utc>,
}

impl Setting {
    pub fn new(key: String, value: serde_json::Value, autoload: bool) -> Self {
        Self {
            key,
            value,
            autoload,
            updated_at: Utc::now(),
        }
    }
}
