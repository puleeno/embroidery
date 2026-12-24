use crate::connection::{Database, DbRow};
use embroidery_core::error::AppError;
use tracing::info;

#[derive(Debug, Clone)]
pub struct Migration {
    pub version: String,
    pub name: String,
    pub up: String,
    pub down: String,
}

pub struct MigrationRunner {
    db: Database,
}

impl MigrationRunner {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn ensure_table(&self) -> Result<(), AppError> {
        self.db
            .query(
                "CREATE TABLE IF NOT EXISTS migrations (
                    version TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    batch INTEGER NOT NULL,
                    ran_at TEXT NOT NULL
                )",
            )
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn run(&self, migrations: &[Migration], batch: i32) -> Result<(), AppError> {
        self.ensure_table().await?;

        for migration in migrations {
            let already = self
                .db
                .query("SELECT 1 FROM migrations WHERE version = ?1")
                .bind(&migration.version)
                .fetch_optional(&self.db)
                .await?;

            if already.is_some() {
                info!("Migration {} already ran, skipping", migration.version);
                continue;
            }

            info!("Running migration: {} - {}", migration.version, migration.name);

            self.db.query(&migration.up).execute(&self.db).await?;
            self.db
                .query(
                    "INSERT INTO migrations (version, name, batch, ran_at) VALUES (?1, ?2, ?3, ?4)",
                )
                .bind(&migration.version)
                .bind(&migration.name)
                .bind(batch)
                .bind(chrono::Utc::now().to_rfc3339())
                .execute(&self.db)
                .await?;
        }
        Ok(())
    }

    pub async fn rollback(&self, batch: i32) -> Result<(), AppError> {
        let rows = self
            .db
            .query("SELECT version, down FROM migrations WHERE batch = ?1 ORDER BY ran_at DESC")
            .bind(batch)
            .fetch_all(&self.db)
            .await?;

        for row in rows {
            let version: String = row.get("version")?;
            let down: String = row.get("down")?;
            info!("Rolling back migration: {}", version);
            self.db.query(&down).execute(&self.db).await?;
        }
        self.db
            .query("DELETE FROM migrations WHERE batch = ?1")
            .bind(batch)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

/// Helper for building migration SQL per dialect when DDL differs.
pub fn migration_sql<'a>(dialect: crate::connection::SqlDialect, sqlite: &'a str, postgres: &'a str) -> &'a str {
    match dialect {
        crate::connection::SqlDialect::Sqlite => sqlite,
        crate::connection::SqlDialect::Postgres => postgres,
    }
}

#[allow(dead_code)]
fn _assert_row(_: &DbRow) {}
