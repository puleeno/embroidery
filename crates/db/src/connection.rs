use embroidery_core::error::AppError;
use sqlx::Pool;
use sqlx::Sqlite;
use tracing::info;

pub type DbPool = Pool<Sqlite>;

pub struct Database {
    pool: DbPool,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self, AppError> {
        info!("Connecting to database: {}", database_url);
        let pool = Pool::<Sqlite>::connect(database_url)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    pub async fn close(&self) {
        self.pool.close().await;
        info!("Database connection closed");
    }
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
        }
    }
}
