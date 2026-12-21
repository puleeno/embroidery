use embroidery_core::error::AppError;
use crate::connection::DbPool;
use sqlx::Row;
use tracing::info;

#[derive(Debug, Clone)]
pub struct Migration {
    pub version: String,
    pub name: String,
    pub up: String,
    pub down: String,
}

pub struct MigrationRunner {
    pool: DbPool,
}

impl MigrationRunner {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    pub async fn ensure_table(&self) -> Result<(), AppError> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS migrations (
                version TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                batch INTEGER NOT NULL,
                ran_at TEXT NOT NULL
            )",
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub async fn run(&self, migrations: &[Migration], batch: i32) -> Result<(), AppError> {
        self.ensure_table().await?;

        for migration in migrations {
            let already = sqlx::query("SELECT 1 FROM migrations WHERE version = ?1")
                .bind(&migration.version)
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;

            if already.is_some() {
                info!("Migration {} already ran, skipping", migration.version);
                continue;
            }

            info!("Running migration: {} - {}", migration.version, migration.name);

            let mut tx = self
                .pool
                .begin()
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
            sqlx::query(&migration.up)
                .execute(&mut *tx)
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;

            let ran_at = chrono::Utc::now().to_rfc3339();
            sqlx::query(
                "INSERT INTO migrations (version, name, batch, ran_at) VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(&migration.version)
            .bind(&migration.name)
            .bind(batch)
            .bind(ran_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

            tx.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        }
        Ok(())
    }

    pub async fn rollback(&self, batch: i32) -> Result<(), AppError> {
        let rows = sqlx::query("SELECT version, down FROM migrations WHERE batch = ?1 ORDER BY ran_at DESC")
            .bind(batch)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        for row in rows {
            let version: String = row.try_get("version").unwrap();
            let down: String = row.try_get("down").unwrap();
            info!("Rolling back migration: {}", version);
            sqlx::query(&down)
                .execute(&mut *tx)
                .await
                .map_err(|e| AppError::Database(e.to_string()))?;
        }
        sqlx::query("DELETE FROM migrations WHERE batch = ?1")
            .bind(batch)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;
        tx.commit().await.map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
