use async_trait::async_trait;
use crate::app::App;
use crate::error::AppError;
use std::any::Any;

#[async_trait]
pub trait Module: Send + Sync {
    fn name(&self) -> &str;
    async fn bootstrap(&self, app: &App) -> Result<(), AppError>;
    fn as_any(&self) -> &dyn Any;
}

#[async_trait]
pub trait Repository<T>: Send + Sync {
    async fn create(&self, item: T) -> Result<T, AppError>;
    async fn find_by_id(&self, id: &str) -> Result<Option<T>, AppError>;
    async fn update(&self, id: &str, item: T) -> Result<T, AppError>;
    async fn delete(&self, id: &str) -> Result<(), AppError>;
    async fn list(&self, page: u64, per_page: u64) -> Result<Vec<T>, AppError>;
    async fn count(&self) -> Result<u64, AppError>;
}

pub trait Entity {
    fn id(&self) -> &str;
}
