use crate::error::AppError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// Storage role split for low-RAM VPS deployments.
///
/// Pattern: Strategy + Abstract Factory (storage router selects backend by domain).
/// - Primary store (embedded SurrealDB/SQLite/Turso): source of truth
///   for catalog/products/customers/inventory/orders.
/// - Search index (Typesense): storefront search/filter projection only.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StorageDomain {
    Catalog,
    ProductMetadata,
    PostTypeMetadata,
    Cart,
    Session,
    SearchProjection,
    Orders,
    Inventory,
    Accounting,
    Payments,
    Billing,
    Invoice,
    TaxDeclaration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchDocument {
    pub id: String,
    pub collection: String,
    pub fields: Value,
}

/// Primary transactional/document store (source of truth).
#[async_trait]
pub trait PrimaryStore: Send + Sync {
    fn name(&self) -> &str;
    async fn get(&self, domain: StorageDomain, id: &str) -> Result<Option<Value>, AppError>;
    async fn put(&self, domain: StorageDomain, id: &str, value: Value) -> Result<Value, AppError>;
    async fn delete(&self, domain: StorageDomain, id: &str) -> Result<(), AppError>;
    async fn query(&self, domain: StorageDomain, query: Value) -> Result<Vec<Value>, AppError>;
}

/// Search projection store (Typesense etc.). Not source of truth.
#[async_trait]
pub trait SearchIndex: Send + Sync {
    fn name(&self) -> &str;
    async fn upsert(&self, doc: SearchDocument) -> Result<(), AppError>;
    async fn delete(&self, collection: &str, id: &str) -> Result<(), AppError>;
    async fn search(&self, collection: &str, query: Value) -> Result<Value, AppError>;
}

/// Command payload for async sync worker (primary -> search index).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SearchSyncCommand {
    UpsertProduct { product_id: String },
    DeleteProduct { product_id: String },
    BulkReindexProducts,
}

#[async_trait]
pub trait SearchSyncQueue: Send + Sync {
    async fn enqueue(&self, cmd: SearchSyncCommand) -> Result<(), AppError>;
}

/// No-op search index for low-RAM/default setups.
pub struct NoopSearchIndex;

#[async_trait]
impl SearchIndex for NoopSearchIndex {
    fn name(&self) -> &str {
        "noop"
    }

    async fn upsert(&self, _doc: SearchDocument) -> Result<(), AppError> {
        Ok(())
    }

    async fn delete(&self, _collection: &str, _id: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn search(&self, _collection: &str, _query: Value) -> Result<Value, AppError> {
        Ok(serde_json::json!({ "hits": [], "found": 0, "disabled": true }))
    }
}

/// Routes data operations by domain (Facade over stores).
#[derive(Clone)]
pub struct StorageRouter {
    primary: Arc<dyn PrimaryStore>,
    search: Arc<dyn SearchIndex>,
}

impl StorageRouter {
    pub fn new(primary: Arc<dyn PrimaryStore>, search: Arc<dyn SearchIndex>) -> Self {
        Self { primary, search }
    }

    pub fn primary(&self) -> Arc<dyn PrimaryStore> {
        self.primary.clone()
    }

    pub fn search(&self) -> Arc<dyn SearchIndex> {
        self.search.clone()
    }

    pub fn is_search_backed(&self) -> bool {
        self.search.name() != "noop"
    }
}
