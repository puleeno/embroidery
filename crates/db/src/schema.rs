use embroidery_core::error::AppError;
use tracing::debug;

#[derive(Debug, Clone, PartialEq)]
pub enum ColumnType {
    Integer,
    BigInteger,
    SmallInteger,
    TinyInteger,
    UnsignedInteger,
    UnsignedBigInteger,
    UnsignedSmallInteger,
    UnsignedTinyInteger,
    Float,
    Double,
    Decimal(Option<u8>, Option<u8>),
    Boolean,
    String(Option<usize>),
    Text,
    LongText,
    MediumText,
    TinyText,
    Date,
    DateTime,
    Time,
    Timestamp,
    Json,
    Uuid,
    Binary,
    Blob,
}

#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: String,
    pub column_type: ColumnType,
    pub nullable: bool,
    pub default: Option<String>,
    pub unique: bool,
    pub primary: bool,
    pub index: bool,
    pub auto_increment: bool,
    pub comment: Option<String>,
}

impl ColumnDef {
    pub fn new(name: &str, column_type: ColumnType) -> Self {
        Self {
            name: name.to_string(),
            column_type,
            nullable: true,
            default: None,
            unique: false,
            primary: false,
            index: false,
            auto_increment: false,
            comment: None,
        }
    }

    pub fn nullable(mut self) -> Self {
        self.nullable = true;
        self
    }

    pub fn not_nullable(mut self) -> Self {
        self.nullable = false;
        self
    }

    pub fn default(mut self, value: impl Into<String>) -> Self {
        self.default = Some(value.into());
        self
    }

    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    pub fn primary(mut self) -> Self {
        self.primary = true;
        self.nullable = false;
        self
    }

    pub fn indexed(mut self) -> Self {
        self.index = true;
        self
    }

    pub fn auto_increment(mut self) -> Self {
        self.auto_increment = true;
        self
    }

    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }

    pub fn sql_type(&self) -> String {
        match self.column_type {
            ColumnType::Integer => "INTEGER".to_string(),
            ColumnType::BigInteger => "BIGINT".to_string(),
            ColumnType::SmallInteger => "SMALLINT".to_string(),
            ColumnType::TinyInteger => "TINYINT".to_string(),
            ColumnType::UnsignedInteger => "INTEGER".to_string(),
            ColumnType::UnsignedBigInteger => "BIGINT".to_string(),
            ColumnType::UnsignedSmallInteger => "SMALLINT".to_string(),
            ColumnType::UnsignedTinyInteger => "TINYINT".to_string(),
            ColumnType::Float => "REAL".to_string(),
            ColumnType::Double => "REAL".to_string(),
            ColumnType::Decimal(prec, scale) => match (prec, scale) {
                (Some(p), Some(s)) => format!("DECIMAL({}, {})", p, s),
                (Some(p), None) => format!("DECIMAL({})", p),
                _ => "DECIMAL".to_string(),
            },
            ColumnType::Boolean => "BOOLEAN".to_string(),
            ColumnType::String(len) => match len {
                Some(l) => format!("VARCHAR({})", l),
                None => "TEXT".to_string(),
            },
            ColumnType::Text => "TEXT".to_string(),
            ColumnType::LongText => "TEXT".to_string(),
            ColumnType::MediumText => "TEXT".to_string(),
            ColumnType::TinyText => "TEXT".to_string(),
            ColumnType::Date => "DATE".to_string(),
            ColumnType::DateTime => "TEXT".to_string(),
            ColumnType::Time => "TEXT".to_string(),
            ColumnType::Timestamp => "TEXT".to_string(),
            ColumnType::Json => "TEXT".to_string(),
            ColumnType::Uuid => "TEXT".to_string(),
            ColumnType::Binary => "BLOB".to_string(),
            ColumnType::Blob => "BLOB".to_string(),
        }
    }

    pub fn column_sql(&self) -> String {
        // Keep definitions portable for SQLite/Postgres; dialect-specific
        // auto-increment is not emitted (runtime uses TEXT ids/UUIDs).
        let mut sql = format!("{} {}", self.name, self.sql_type());

        if self.primary {
            sql.push_str(" PRIMARY KEY");
        }
        if !self.nullable {
            sql.push_str(" NOT NULL");
        }
        if let Some(default) = &self.default {
            sql.push_str(&format!(" DEFAULT {}", default));
        }
        if self.unique {
            sql.push_str(" UNIQUE");
        }

        sql
    }
}

#[derive(Debug, Clone)]
pub struct TableBuilder {
    pub name: String,
    pub columns: Vec<ColumnDef>,
    pub foreign_keys: Vec<ForeignKeyDef>,
    pub indexes: Vec<IndexDef>,
}

#[derive(Debug, Clone)]
pub struct ForeignKeyDef {
    pub column: String,
    pub references_table: String,
    pub references_column: String,
    pub on_delete: Option<String>,
    pub on_update: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IndexDef {
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub unique: bool,
}

impl TableBuilder {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            columns: Vec::new(),
            foreign_keys: Vec::new(),
            indexes: Vec::new(),
        }
    }

    pub fn add_column(mut self, column: ColumnDef) -> Self {
        self.columns.push(column);
        self
    }

    pub fn increments(mut self, name: &str) -> Self {
        self.columns.push(
            ColumnDef::new(name, ColumnType::Integer)
                .primary()
                .auto_increment()
                .not_nullable(),
        );
        self
    }

    pub fn big_increments(mut self, name: &str) -> Self {
        self.columns.push(
            ColumnDef::new(name, ColumnType::BigInteger)
                .primary()
                .auto_increment()
                .not_nullable(),
        );
        self
    }

    pub fn uuid(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Uuid).primary().not_nullable());
        self
    }

    pub fn string(mut self, name: &str, len: Option<usize>) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::String(len)));
        self
    }

    pub fn text(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Text));
        self
    }

    pub fn integer(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Integer));
        self
    }

    pub fn big_integer(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::BigInteger));
        self
    }

    pub fn boolean(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Boolean));
        self
    }

    pub fn timestamp(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Timestamp));
        self
    }

    pub fn datetime(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::DateTime));
        self
    }

    pub fn json(mut self, name: &str) -> Self {
        self.columns.push(ColumnDef::new(name, ColumnType::Json));
        self
    }

    pub fn nullable(mut self, column: &str) -> Self {
        if let Some(col) = self.columns.iter_mut().find(|c| c.name == column) {
            col.nullable = true;
        }
        self
    }

    pub fn default(mut self, column: &str, value: impl Into<String>) -> Self {
        if let Some(col) = self.columns.iter_mut().find(|c| c.name == column) {
            col.default = Some(value.into());
        }
        self
    }

    pub fn unique(mut self, column: &str) -> Self {
        if let Some(col) = self.columns.iter_mut().find(|c| c.name == column) {
            col.unique = true;
        }
        self
    }

    pub fn index(mut self, column: &str) -> Self {
        if let Some(col) = self.columns.iter_mut().find(|c| c.name == column) {
            col.index = true;
        }
        self
    }

    pub fn foreign(mut self, column: &str, references_table: &str, references_column: &str) -> Self {
        self.foreign_keys.push(ForeignKeyDef {
            column: column.to_string(),
            references_table: references_table.to_string(),
            references_column: references_column.to_string(),
            on_delete: None,
            on_update: None,
        });
        self
    }

    pub fn index_composite(mut self, name: Option<&str>, columns: Vec<&str>, unique: bool) -> Self {
        self.indexes.push(IndexDef {
            name: name.map(|n| n.to_string()),
            columns: columns.iter().map(|s| s.to_string()).collect(),
            unique,
        });
        self
    }

    pub fn to_sql(&self) -> String {
        let mut parts: Vec<String> = Vec::new();

        for col in &self.columns {
            parts.push(col.column_sql());
        }

        for fk in &self.foreign_keys {
            let mut fk_sql = format!(
                "FOREIGN KEY ({}) REFERENCES {}({})",
                fk.column, fk.references_table, fk.references_column
            );
            if let Some(on_delete) = &fk.on_delete {
                fk_sql.push_str(&format!(" ON DELETE {}", on_delete));
            }
            if let Some(on_update) = &fk.on_update {
                fk_sql.push_str(&format!(" ON UPDATE {}", on_update));
            }
            parts.push(fk_sql);
        }

        format!("({}, {})", self.name, parts.join(", "))
    }
}

pub struct SchemaBuilder {}

impl SchemaBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn create_table(&self, name: &str) -> TableBuilder {
        TableBuilder::new(name)
    }

    pub fn drop_table_sql(table: &str) -> String {
        format!("DROP TABLE IF EXISTS {}", table)
    }

    pub fn create_table_sql(builder: &TableBuilder) -> String {
        format!("CREATE TABLE IF NOT EXISTS {} ({})", builder.name, builder.to_sql())
    }

    pub fn add_index_sql(table: &str, index: &IndexDef) -> String {
        let idx_name = match &index.name {
            Some(n) => n.clone(),
            None => format!("idx_{}_{}", table, index.columns.join("_")),
        };
        let unique = if index.unique { "UNIQUE " } else { "" };
        let cols = index.columns.join(", ");
        format!(
            "CREATE {}INDEX IF NOT EXISTS {} ON {}({})",
            unique, idx_name, table, cols
        )
    }

    pub async fn execute_create(
        &self,
        db: &crate::connection::Database,
        builder: &TableBuilder,
    ) -> Result<(), AppError> {
        let sql = Self::create_table_sql(builder);
        debug!("Executing: {}", sql);
        db.query(&sql).execute(db).await?;

        for index in &builder.indexes {
            let idx_sql = Self::add_index_sql(&builder.name, index);
            debug!("Executing: {}", idx_sql);
            db.query(&idx_sql).execute(db).await?;
        }

        Ok(())
    }
}

impl Default for SchemaBuilder {
    fn default() -> Self {
        Self::new()
    }
}
