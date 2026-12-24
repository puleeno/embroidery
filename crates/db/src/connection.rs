use embroidery_core::error::AppError;
use sqlx::{PgPool, Pool, Postgres, Row, Sqlite, SqlitePool};
use tracing::info;

/// Supported SQL backends. Queries are written with portable `?N` placeholders
/// and translated to the dialect required by the active connection (Adapter + Strategy).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlDialect {
    Sqlite,
    Postgres,
}

impl SqlDialect {
    pub fn from_url(url: &str) -> Self {
        let lower = url.to_ascii_lowercase();
        if lower.starts_with("postgres://") || lower.starts_with("postgresql://") {
            SqlDialect::Postgres
        } else {
            SqlDialect::Sqlite
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            SqlDialect::Sqlite => "sqlite",
            SqlDialect::Postgres => "postgres",
        }
    }

    /// Translate portable `?N` / `?` placeholders to native placeholders.
    /// SQLite accepts `?N` and `?` directly; PostgreSQL requires `$N`.
    /// Literals in single quotes are left untouched.
    pub fn translate(&self, sql: &str) -> String {
        if *self == SqlDialect::Sqlite {
            return sql.to_string();
        }
        let mut out = String::with_capacity(sql.len() + 8);
        let mut chars = sql.chars().peekable();
        let mut in_quote = false;
        let mut positional = 0usize;
        while let Some(c) = chars.next() {
            if c == '\'' {
                in_quote = !in_quote;
                out.push(c);
                continue;
            }
            if in_quote || c != '?' {
                out.push(c);
                continue;
            }
            if let Some(&next) = chars.peek() {
                if next.is_ascii_digit() {
                    let mut digits = String::new();
                    while let Some(&d) = chars.peek() {
                        if d.is_ascii_digit() {
                            digits.push(d);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    out.push('$');
                    out.push_str(&digits);
                    continue;
                }
            }
            positional += 1;
            out.push('$');
            out.push_str(&positional.to_string());
        }
        out
    }
}

#[derive(Clone)]
pub enum DbPool {
    Sqlite(SqlitePool),
    Postgres(PgPool),
}

impl std::fmt::Debug for DbPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbPool::Sqlite(_) => f.write_str("DbPool::Sqlite"),
            DbPool::Postgres(_) => f.write_str("DbPool::Postgres"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Database {
    pool: DbPool,
    dialect: SqlDialect,
    url: String,
}

impl Database {
    pub async fn connect(database_url: &str) -> Result<Self, AppError> {
        let dialect = SqlDialect::from_url(database_url);
        info!("Connecting to {} database: {}", dialect.name(), database_url);
        let pool = match dialect {
            SqlDialect::Sqlite => DbPool::Sqlite(Pool::<Sqlite>::connect(database_url).await?),
            SqlDialect::Postgres => {
                // sqlx accepts both postgres:// and postgresql://.
                DbPool::Postgres(Pool::<Postgres>::connect(database_url).await?)
            }
        };
        Ok(Self {
            pool,
            dialect,
            url: database_url.to_string(),
        })
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    pub fn sqlite_pool(&self) -> &SqlitePool {
        match &self.pool {
            DbPool::Sqlite(p) => p,
            DbPool::Postgres(_) => panic!("expected sqlite database pool"),
        }
    }

    pub fn postgres_pool(&self) -> &PgPool {
        match &self.pool {
            DbPool::Postgres(p) => p,
            DbPool::Sqlite(_) => panic!("expected postgres database pool"),
        }
    }

    pub fn dialect(&self) -> SqlDialect {
        self.dialect
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn query(&self, sql: &str) -> DbQuery {
        DbQuery::new(sql, self.dialect)
    }

    pub async fn close(&self) {
        match &self.pool {
            DbPool::Sqlite(p) => p.close().await,
            DbPool::Postgres(p) => p.close().await,
        }
        info!("Database connection closed");
    }
}

/// Type-erased bind value shared by SQLite and PostgreSQL queries.
#[derive(Debug, Clone)]
pub enum DbValue {
    Null,
    Text(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

impl From<&str> for DbValue {
    fn from(v: &str) -> Self {
        DbValue::Text(v.to_string())
    }
}
impl From<String> for DbValue {
    fn from(v: String) -> Self {
        DbValue::Text(v)
    }
}
impl From<&String> for DbValue {
    fn from(v: &String) -> Self {
        DbValue::Text(v.clone())
    }
}
impl From<Option<&str>> for DbValue {
    fn from(v: Option<&str>) -> Self {
        match v {
            Some(s) => DbValue::Text(s.to_string()),
            None => DbValue::Null,
        }
    }
}
impl From<Option<String>> for DbValue {
    fn from(v: Option<String>) -> Self {
        match v {
            Some(s) => DbValue::Text(s),
            None => DbValue::Null,
        }
    }
}
impl From<Option<&String>> for DbValue {
    fn from(v: Option<&String>) -> Self {
        match v {
            Some(s) => DbValue::Text(s.clone()),
            None => DbValue::Null,
        }
    }
}
impl From<&Option<String>> for DbValue {
    fn from(v: &Option<String>) -> Self {
        match v {
            Some(s) => DbValue::Text(s.clone()),
            None => DbValue::Null,
        }
    }
}
impl From<i64> for DbValue {
    fn from(v: i64) -> Self {
        DbValue::Int(v)
    }
}
impl From<i32> for DbValue {
    fn from(v: i32) -> Self {
        DbValue::Int(v as i64)
    }
}
impl From<u64> for DbValue {
    fn from(v: u64) -> Self {
        DbValue::Int(v as i64)
    }
}
impl From<bool> for DbValue {
    fn from(v: bool) -> Self {
        DbValue::Bool(v)
    }
}
impl From<f64> for DbValue {
    fn from(v: f64) -> Self {
        DbValue::Float(v)
    }
}
impl From<Option<f64>> for DbValue {
    fn from(v: Option<f64>) -> Self {
        match v {
            Some(f) => DbValue::Float(f),
            None => DbValue::Null,
        }
    }
}
impl From<serde_json::Value> for DbValue {
    fn from(v: serde_json::Value) -> Self {
        DbValue::Text(v.to_string())
    }
}
impl From<Option<serde_json::Value>> for DbValue {
    fn from(v: Option<serde_json::Value>) -> Self {
        match v {
            Some(val) => DbValue::Text(val.to_string()),
            None => DbValue::Null,
        }
    }
}
impl From<Option<i64>> for DbValue {
    fn from(v: Option<i64>) -> Self {
        match v {
            Some(i) => DbValue::Int(i),
            None => DbValue::Null,
        }
    }
}

/// Backend-neutral SQL query with translated placeholders and bound values.
#[derive(Debug, Clone)]
pub struct DbQuery {
    sql: String,
    args: Vec<DbValue>,
}

impl DbQuery {
    pub fn new(sql: &str, dialect: SqlDialect) -> Self {
        Self {
            sql: dialect.translate(sql),
            args: Vec::new(),
        }
    }

    pub fn sql(&self) -> &str {
        &self.sql
    }

    pub fn bind(mut self, value: impl Into<DbValue>) -> Self {
        self.args.push(value.into());
        self
    }

    fn build_sqlite(&self) -> sqlx::query::Query<'_, Sqlite, sqlx::sqlite::SqliteArguments<'_>> {
        let mut q = sqlx::query(&self.sql);
        for arg in &self.args {
            q = match arg {
                DbValue::Null => q.bind(Option::<String>::None),
                DbValue::Text(s) => q.bind(s.clone()),
                DbValue::Int(i) => q.bind(*i),
                DbValue::Float(f) => q.bind(*f),
                DbValue::Bool(b) => q.bind(*b),
            };
        }
        q
    }

    fn build_postgres(&self) -> sqlx::query::Query<'_, Postgres, sqlx::postgres::PgArguments> {
        let mut q = sqlx::query(&self.sql);
        for arg in &self.args {
            q = match arg {
                DbValue::Null => q.bind(Option::<String>::None),
                DbValue::Text(s) => q.bind(s.clone()),
                DbValue::Int(i) => q.bind(*i),
                DbValue::Float(f) => q.bind(*f),
                DbValue::Bool(b) => q.bind(*b),
            };
        }
        q
    }

    pub async fn execute(&self, db: &Database) -> Result<u64, AppError> {
        let affected = match db.pool() {
            DbPool::Sqlite(pool) => self.build_sqlite().execute(pool).await?.rows_affected(),
            DbPool::Postgres(pool) => self.build_postgres().execute(pool).await?.rows_affected(),
        };
        Ok(affected)
    }

    pub async fn fetch_one(&self, db: &Database) -> Result<DbRow, AppError> {
        let row = match db.pool() {
            DbPool::Sqlite(pool) => DbRow::Sqlite(self.build_sqlite().fetch_one(pool).await?),
            DbPool::Postgres(pool) => DbRow::Postgres(self.build_postgres().fetch_one(pool).await?),
        };
        Ok(row)
    }

    pub async fn fetch_optional(&self, db: &Database) -> Result<Option<DbRow>, AppError> {
        let row = match db.pool() {
            DbPool::Sqlite(pool) => self
                .build_sqlite()
                .fetch_optional(pool)
                .await?
                .map(DbRow::Sqlite),
            DbPool::Postgres(pool) => self
                .build_postgres()
                .fetch_optional(pool)
                .await?
                .map(DbRow::Postgres),
        };
        Ok(row)
    }

    pub async fn fetch_all(&self, db: &Database) -> Result<Vec<DbRow>, AppError> {
        let rows = match db.pool() {
            DbPool::Sqlite(pool) => self
                .build_sqlite()
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(DbRow::Sqlite)
                .collect(),
            DbPool::Postgres(pool) => self
                .build_postgres()
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(DbRow::Postgres)
                .collect(),
        };
        Ok(rows)
    }
}

/// Backend-neutral row wrapper.
pub enum DbRow {
    Sqlite(sqlx::sqlite::SqliteRow),
    Postgres(sqlx::postgres::PgRow),
}

impl std::fmt::Debug for DbRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbRow::Sqlite(_) => write!(f, "SqliteRow"),
            DbRow::Postgres(_) => write!(f, "PgRow"),
        }
    }
}

impl DbRow {
    /// Read a column with a type decodable by both SQLite and PostgreSQL.
    pub fn get<T>(&self, column: &str) -> Result<T, AppError>
    where
        T: for<'r> sqlx::Decode<'r, Sqlite>
            + sqlx::Type<Sqlite>
            + for<'r> sqlx::Decode<'r, Postgres>
            + sqlx::Type<Postgres>,
    {
        match self {
            DbRow::Sqlite(r) => Ok(r.try_get::<T, _>(column)?),
            DbRow::Postgres(r) => Ok(r.try_get::<T, _>(column)?),
        }
    }
}
