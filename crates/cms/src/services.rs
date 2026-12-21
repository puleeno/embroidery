use embroidery_core::error::AppError;
use crate::models::*;
use crate::repositories::*;
use embroidery_db::connection::Database;
use tracing::{debug, info};

pub struct PostService {
    repo: PostRepository,
}

impl PostService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: PostRepository::new(db),
        }
    }

    pub async fn create_post(&self, post: Post) -> Result<Post, AppError> {
        debug!("Creating post: {}", post.title);
        let post = self.repo.create(post).await?;
        info!("Post created: {}", post.id);
        Ok(post)
    }

    pub async fn get_post(&self, id: &str) -> Result<Option<Post>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_posts(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn list_published(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        self.repo.find_published(page, per_page).await
    }

    pub async fn update_post(&self, id: &str, post: Post) -> Result<Post, AppError> {
        self.repo.update(id, post).await
    }

    pub async fn delete_post(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_posts(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct PageService {
    repo: PageRepository,
}

impl PageService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: PageRepository::new(db),
        }
    }

    pub async fn create_page(&self, page: Page) -> Result<Page, AppError> {
        debug!("Creating page: {}", page.title);
        let page = self.repo.create(page).await?;
        info!("Page created: {}", page.id);
        Ok(page)
    }

    pub async fn get_page(&self, id: &str) -> Result<Option<Page>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_page_by_slug(&self, slug: &str) -> Result<Option<Page>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_pages(&self, page: u64, per_page: u64) -> Result<Vec<Page>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn update_page(&self, id: &str, page: Page) -> Result<Page, AppError> {
        self.repo.update(id, page).await
    }

    pub async fn delete_page(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_pages(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct UserService {
    repo: UserRepository,
}

impl UserService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: UserRepository::new(db),
        }
    }

    pub async fn create_user(&self, user: User) -> Result<User, AppError> {
        debug!("Creating user: {}", user.email);
        let existing = self.repo.find_by_email(&user.email).await?;
        if existing.is_some() {
            return Err(AppError::validation(format!("Email already exists: {}", user.email)));
        }
        let user = self.repo.create(user).await?;
        info!("User created: {}", user.id);
        Ok(user)
    }

    pub async fn get_user(&self, id: &str) -> Result<Option<User>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        self.repo.find_by_email(email).await
    }

    pub async fn list_users(&self, page: u64, per_page: u64) -> Result<Vec<User>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn update_user(&self, id: &str, user: User) -> Result<User, AppError> {
        self.repo.update(id, user).await
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_users(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct MediaService {
    repo: MediaRepository,
}

impl MediaService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: MediaRepository::new(db),
        }
    }

    pub async fn create_media(&self, media: Media) -> Result<Media, AppError> {
        debug!("Creating media: {}", media.original_name);
        let media = self.repo.create(media).await?;
        info!("Media created: {}", media.id);
        Ok(media)
    }

    pub async fn get_media(&self, id: &str) -> Result<Option<Media>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_media(&self, page: u64, per_page: u64) -> Result<Vec<Media>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn delete_media(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_media(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: CategoryRepository::new(db),
        }
    }

    pub async fn create_category(&self, category: Category) -> Result<Category, AppError> {
        let category = self.repo.create(category).await?;
        Ok(category)
    }

    pub async fn get_category(&self, id: &str) -> Result<Option<Category>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_category_by_slug(&self, slug: &str) -> Result<Option<Category>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_categories(&self, page: u64, per_page: u64) -> Result<Vec<Category>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_categories(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct TagService {
    repo: TagRepository,
}

impl TagService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: TagRepository::new(db),
        }
    }

    pub async fn create_tag(&self, tag: Tag) -> Result<Tag, AppError> {
        let tag = self.repo.create(tag).await?;
        Ok(tag)
    }

    pub async fn get_tag(&self, id: &str) -> Result<Option<Tag>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_tag_by_slug(&self, slug: &str) -> Result<Option<Tag>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_tags(&self, page: u64, per_page: u64) -> Result<Vec<Tag>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_tags(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct CommentService {
    repo: CommentRepository,
}

impl CommentService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: CommentRepository::new(db),
        }
    }

    pub async fn create_comment(&self, comment: Comment) -> Result<Comment, AppError> {
        let comment = self.repo.create(comment).await?;
        Ok(comment)
    }

    pub async fn get_comment(&self, id: &str) -> Result<Option<Comment>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_comments(&self, page: u64, per_page: u64) -> Result<Vec<Comment>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_comments(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct SettingService {
    repo: SettingRepository,
}

impl SettingService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: SettingRepository::new(db),
        }
    }

    pub async fn get(&self, key: &str) -> Result<Option<serde_json::Value>, AppError> {
        self.repo.get(key).await
    }

    pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<(), AppError> {
        self.repo.set(key, value).await
    }
}
