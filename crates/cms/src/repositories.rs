use embroidery_core::error::AppError;
use crate::models::*;
use embroidery_db::connection::Database;
use sqlx::Row;

pub trait FromRow: Sized {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError>;
}

impl FromRow for Post {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Post {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            content: row.try_get("content")?,
            excerpt: row.try_get("excerpt")?,
            status: match row.try_get::<Option<String>, _>("status")?.as_deref() {
                Some("publish") => PostStatus::Publish,
                Some("private") => PostStatus::Private,
                Some("trash") => PostStatus::Trash,
                _ => PostStatus::Draft,
            },
            author_id: row.try_get("author_id")?,
            category_id: row.try_get("category_id")?,
            featured_image: row.try_get("featured_image")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            updated_at: row.try_get::<String, _>("updated_at")?.parse()?,
            published_at: row
                .try_get::<Option<String>, _>("published_at")?
                .map(|s| s.parse())
                .transpose()?,
            meta: serde_json::from_str(
                &row.try_get::<Option<String>, _>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for Page {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Page {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            content: row.try_get("content")?,
            slug: row.try_get("slug")?,
            status: match row.try_get::<Option<String>, _>("status")?.as_deref() {
                Some("publish") => PageStatus::Publish,
                Some("private") => PageStatus::Private,
                Some("trash") => PageStatus::Trash,
                _ => PageStatus::Draft,
            },
            author_id: row.try_get("author_id")?,
            parent_id: row.try_get("parent_id")?,
            template: row.try_get("template")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            updated_at: row.try_get::<String, _>("updated_at")?.parse()?,
            meta: serde_json::from_str(
                &row.try_get::<Option<String>, _>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for User {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(User {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            email: row.try_get("email")?,
            password_hash: row.try_get("password_hash")?,
            role: match row.try_get::<Option<String>, _>("role")?.as_deref() {
                Some("administrator") => UserRole::Administrator,
                Some("editor") => UserRole::Editor,
                Some("author") => UserRole::Author,
                Some("contributor") => UserRole::Contributor,
                _ => UserRole::Subscriber,
            },
            avatar: row.try_get("avatar")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            updated_at: row.try_get::<String, _>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Media {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Media {
            id: row.try_get("id")?,
            filename: row.try_get("filename")?,
            original_name: row.try_get("original_name")?,
            mime_type: row.try_get("mime_type")?,
            size: row.try_get("size")?,
            url: row.try_get("url")?,
            path: row.try_get("path")?,
            author_id: row.try_get("author_id")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            meta: serde_json::from_str(
                &row.try_get::<Option<String>, _>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for Category {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Category {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            description: row.try_get("description")?,
            parent_id: row.try_get("parent_id")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            updated_at: row.try_get::<String, _>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Tag {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Tag {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            slug: row.try_get("slug")?,
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
        })
    }
}

impl FromRow for Comment {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, AppError> {
        Ok(Comment {
            id: row.try_get("id")?,
            post_id: row.try_get("post_id")?,
            author_id: row.try_get("author_id")?,
            author_name: row.try_get("author_name")?,
            content: row.try_get("content")?,
            status: match row.try_get::<Option<String>, _>("status")?.as_deref() {
                Some("approved") => CommentStatus::Approved,
                Some("spam") => CommentStatus::Spam,
                Some("trash") => CommentStatus::Trash,
                _ => CommentStatus::Pending,
            },
            created_at: row.try_get::<String, _>("created_at")?.parse()?,
            updated_at: row.try_get::<String, _>("updated_at")?.parse()?,
        })
    }
}

pub struct PostRepository {
    db: Database,
}

impl PostRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, post: Post) -> Result<Post, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO posts (id, title, content, excerpt, status, author_id, category_id, featured_image, created_at, updated_at, published_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )
        .bind(&post.id)
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(match post.status { PostStatus::Publish => "publish", PostStatus::Private => "private", PostStatus::Trash => "trash", _ => "draft" })
        .bind(&post.author_id)
        .bind(&post.category_id)
        .bind(&post.featured_image)
        .bind(post.created_at.to_rfc3339())
        .bind(post.updated_at.to_rfc3339())
        .bind(post.published_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&post.meta)?)
        .execute(pool)
        .await?;
        Ok(post)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Post>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM posts WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Post::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_published(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM posts WHERE status = 'publish' LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Post::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn update(&self, id: &str, post: Post) -> Result<Post, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "UPDATE posts SET title = ?2, content = ?3, excerpt = ?4, status = ?5, author_id = ?6, category_id = ?7, featured_image = ?8, updated_at = ?9, published_at = ?10, meta = ?11 WHERE id = ?1",
        )
        .bind(id)
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(match post.status { PostStatus::Publish => "publish", PostStatus::Private => "private", PostStatus::Trash => "trash", _ => "draft" })
        .bind(&post.author_id)
        .bind(&post.category_id)
        .bind(&post.featured_image)
        .bind(post.updated_at.to_rfc3339())
        .bind(post.published_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&post.meta)?)
        .execute(pool)
        .await?;
        Ok(post)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let pool = self.db.pool();
        sqlx::query("DELETE FROM posts WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM posts LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Post::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM posts").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct PageRepository {
    db: Database,
}

impl PageRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, page: Page) -> Result<Page, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO pages (id, title, content, slug, status, author_id, parent_id, template, created_at, updated_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        )
        .bind(&page.id)
        .bind(&page.title)
        .bind(&page.content)
        .bind(&page.slug)
        .bind(match page.status { PageStatus::Publish => "publish", PageStatus::Private => "private", PageStatus::Trash => "trash", _ => "draft" })
        .bind(&page.author_id)
        .bind(&page.parent_id)
        .bind(&page.template)
        .bind(page.created_at.to_rfc3339())
        .bind(page.updated_at.to_rfc3339())
        .bind(serde_json::to_string(&page.meta)?)
        .execute(pool)
        .await?;
        Ok(page)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Page>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM pages WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Page::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Page>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM pages WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Page::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: &str, page: Page) -> Result<Page, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "UPDATE pages SET title = ?2, content = ?3, slug = ?4, status = ?5, author_id = ?6, parent_id = ?7, template = ?8, updated_at = ?9, meta = ?10 WHERE id = ?1",
        )
        .bind(id)
        .bind(&page.title)
        .bind(&page.content)
        .bind(&page.slug)
        .bind(match page.status { PageStatus::Publish => "publish", PageStatus::Private => "private", PageStatus::Trash => "trash", _ => "draft" })
        .bind(&page.author_id)
        .bind(&page.parent_id)
        .bind(&page.template)
        .bind(page.updated_at.to_rfc3339())
        .bind(serde_json::to_string(&page.meta)?)
        .execute(pool)
        .await?;
        Ok(page)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let pool = self.db.pool();
        sqlx::query("DELETE FROM pages WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Page>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM pages LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Page::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM pages").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct UserRepository {
    db: Database,
}

impl UserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, user: User) -> Result<User, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO users (id, name, email, password_hash, role, avatar, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&user.id)
        .bind(&user.name)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(match user.role { UserRole::Administrator => "administrator", UserRole::Editor => "editor", UserRole::Author => "author", UserRole::Contributor => "contributor", _ => "subscriber" })
        .bind(&user.avatar)
        .bind(user.created_at.to_rfc3339())
        .bind(user.updated_at.to_rfc3339())
        .execute(pool)
        .await?;
        Ok(user)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<User>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM users WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(User::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM users WHERE email = ?1 LIMIT 1")
            .bind(email)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(User::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: &str, user: User) -> Result<User, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "UPDATE users SET name = ?2, email = ?3, password_hash = ?4, role = ?5, avatar = ?6, updated_at = ?7 WHERE id = ?1",
        )
        .bind(id)
        .bind(&user.name)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(match user.role { UserRole::Administrator => "administrator", UserRole::Editor => "editor", UserRole::Author => "author", UserRole::Contributor => "contributor", _ => "subscriber" })
        .bind(&user.avatar)
        .bind(user.updated_at.to_rfc3339())
        .execute(pool)
        .await?;
        Ok(user)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let pool = self.db.pool();
        sqlx::query("DELETE FROM users WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<User>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM users LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(User::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM users").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct MediaRepository {
    db: Database,
}

impl MediaRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, media: Media) -> Result<Media, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO media (id, filename, original_name, mime_type, size, url, path, author_id, created_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )
        .bind(&media.id)
        .bind(&media.filename)
        .bind(&media.original_name)
        .bind(&media.mime_type)
        .bind(media.size)
        .bind(&media.url)
        .bind(&media.path)
        .bind(&media.author_id)
        .bind(media.created_at.to_rfc3339())
        .bind(serde_json::to_string(&media.meta)?)
        .execute(pool)
        .await?;
        Ok(media)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Media>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM media WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Media::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let pool = self.db.pool();
        sqlx::query("DELETE FROM media WHERE id = ?1")
            .bind(id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Media>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM media LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Media::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM media").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct CategoryRepository {
    db: Database,
}

impl CategoryRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, category: Category) -> Result<Category, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO categories (id, name, slug, description, parent_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&category.id)
        .bind(&category.name)
        .bind(&category.slug)
        .bind(&category.description)
        .bind(&category.parent_id)
        .bind(category.created_at.to_rfc3339())
        .bind(category.updated_at.to_rfc3339())
        .execute(pool)
        .await?;
        Ok(category)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Category>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM categories WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Category::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Category>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM categories WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Category::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Category>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM categories LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Category::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM categories").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct TagRepository {
    db: Database,
}

impl TagRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, tag: Tag) -> Result<Tag, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO tags (id, name, slug, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&tag.id)
        .bind(&tag.name)
        .bind(&tag.slug)
        .bind(tag.created_at.to_rfc3339())
        .execute(pool)
        .await?;
        Ok(tag)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Tag>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM tags WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Tag::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Tag>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM tags WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Tag::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Tag>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM tags LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Tag::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM tags").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct CommentRepository {
    db: Database,
}

impl CommentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, comment: Comment) -> Result<Comment, AppError> {
        let pool = self.db.pool();
        sqlx::query(
            "INSERT INTO comments (id, post_id, author_id, author_name, content, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&comment.id)
        .bind(&comment.post_id)
        .bind(&comment.author_id)
        .bind(&comment.author_name)
        .bind(&comment.content)
        .bind(match comment.status { CommentStatus::Approved => "approved", CommentStatus::Spam => "spam", CommentStatus::Trash => "trash", _ => "pending" })
        .bind(comment.created_at.to_rfc3339())
        .bind(comment.updated_at.to_rfc3339())
        .execute(pool)
        .await?;
        Ok(comment)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Comment>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT * FROM comments WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(Comment::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Comment>, AppError> {
        let pool = self.db.pool();
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = sqlx::query("SELECT * FROM comments LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(pool)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Comment::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT COUNT(*) as cnt FROM comments").fetch_one(pool).await?;
        let cnt: i64 = row.try_get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct SettingRepository {
    db: Database,
}

impl SettingRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn get(&self, key: &str) -> Result<Option<serde_json::Value>, AppError> {
        let pool = self.db.pool();
        let row = sqlx::query("SELECT value FROM settings WHERE key = ?1 LIMIT 1")
            .bind(key)
            .fetch_optional(pool)
            .await?;
        match row {
            Some(r) => Ok(Some(serde_json::from_str(&r.try_get::<String, _>("value")?)?)),
            None => Ok(None),
        }
    }

    pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<(), AppError> {
        let pool = self.db.pool();
        let value_str = serde_json::to_string(&value)?;
        sqlx::query(
            "INSERT INTO settings (key, value, autoload, updated_at) VALUES (?1, ?2, 1, ?3) ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
        )
        .bind(key)
        .bind(value_str)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(pool)
        .await?;
        Ok(())
    }
}
