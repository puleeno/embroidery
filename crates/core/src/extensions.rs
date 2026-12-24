use crate::error::AppError;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Kind of extension a Lua/Rust module can register.
/// This lets the platform treat "product", "sales", "payment" etc. uniformly
/// while still allowing domain-specific registries.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionKind {
    PostType,
    Product,
    Sales,
    Payment,
    Shipping,
    Tax,
    Billing,
    Invoice,
    TaxDeclaration,
    Custom(String),
}

impl ExtensionKind {
    pub fn as_str(&self) -> &str {
        match self {
            ExtensionKind::PostType => "post_type",
            ExtensionKind::Product => "product",
            ExtensionKind::Sales => "sales",
            ExtensionKind::Payment => "payment",
            ExtensionKind::Shipping => "shipping",
            ExtensionKind::Tax => "tax",
            ExtensionKind::Billing => "billing",
            ExtensionKind::Invoice => "invoice",
            ExtensionKind::TaxDeclaration => "tax_declaration",
            ExtensionKind::Custom(s) => s.as_str(),
        }
    }

    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "post_type" | "posttype" => ExtensionKind::PostType,
            "product" | "products" => ExtensionKind::Product,
            "sales" | "order" | "orders" => ExtensionKind::Sales,
            "payment" | "payments" => ExtensionKind::Payment,
            "shipping" => ExtensionKind::Shipping,
            "tax" | "taxes" => ExtensionKind::Tax,
            "billing" => ExtensionKind::Billing,
            "invoice" | "invoices" => ExtensionKind::Invoice,
            "tax_declaration" | "tax-declaration" | "taxdeclaration" | "tax_report" | "tax-report" => {
                ExtensionKind::TaxDeclaration
            }
            other => ExtensionKind::Custom(other.to_string()),
        }
    }
}

/// Common metadata for module-registered extensions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExtensionMeta {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub schema: BTreeMap<String, FieldDef>,
    #[serde(default)]
    pub settings: Value,
}

impl ExtensionMeta {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.id.trim().is_empty() {
            return Err(AppError::validation("extension id is required"));
        }
        if self.name.trim().is_empty() {
            return Err(AppError::validation(format!("extension '{}' name is required", self.id)));
        }
        Ok(())
    }
}

/// Schema field definition for post types / domain entities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDef {
    #[serde(rename = "type")]
    pub field_type: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub default: Option<Value>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub options: Option<Value>,
}

/// Post type registration (also used by "product" as a specialized post type).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostTypeDef {
    pub slug: String,
    pub label: String,
    #[serde(default)]
    pub plural_label: Option<String>,
    #[serde(default)]
    pub module: Option<String>,
    #[serde(default)]
    pub supports: Vec<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, FieldDef>,
    #[serde(default)]
    pub public: bool,
    #[serde(default)]
    pub show_in_admin: bool,
    #[serde(default)]
    pub settings: Value,
}

impl PostTypeDef {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.slug.trim().is_empty() {
            return Err(AppError::validation("post type slug is required"));
        }
        if self.label.trim().is_empty() {
            return Err(AppError::validation(format!("post type '{}' label is required", self.slug)));
        }
        Ok(())
    }
}

/// Strategy contract for payment providers (gateway/processor).
pub trait PaymentGateway: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn create_intent(&self, request: Value) -> Result<Value, AppError>;
    fn capture(&self, request: Value) -> Result<Value, AppError>;
    fn refund(&self, request: Value) -> Result<Value, AppError>;
    fn verify_webhook(&self, payload: Value) -> Result<Value, AppError>;
}

/// Strategy contract for shipping providers.
pub trait ShippingProvider: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn quote_rates(&self, request: Value) -> Result<Value, AppError>;
    fn create_shipment(&self, request: Value) -> Result<Value, AppError>;
    fn track(&self, request: Value) -> Result<Value, AppError>;
    fn cancel(&self, request: Value) -> Result<Value, AppError>;
}

/// Strategy contract for tax calculation.
pub trait TaxCalculator: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn calculate(&self, request: Value) -> Result<Value, AppError>;
    fn validate_tax_id(&self, request: Value) -> Result<Value, AppError>;
}

/// Strategy contract for billing/invoicing profile behavior.
pub trait BillingProvider: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn prepare_invoice_data(&self, request: Value) -> Result<Value, AppError>;
    fn issue_invoice(&self, request: Value) -> Result<Value, AppError>;
}

/// Adapter contract for search index sync (e.g. Typesense).
/// Primary DB remains source of truth; this is a secondary projection.
pub trait ProductSearchIndexer: Send + Sync {
    fn id(&self) -> &str;
    fn upsert_product(&self, doc: Value) -> Result<Value, AppError>;
    fn delete_product(&self, product_id: &str) -> Result<(), AppError>;
    fn bulk_upsert(&self, docs: Vec<Value>) -> Result<Value, AppError>;
}

/// Strategy contract for invoice numbering/rendering/export.
pub trait InvoiceProvider: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn next_number(&self, request: Value) -> Result<Value, AppError>;
    fn render(&self, request: Value) -> Result<Value, AppError>;
}

/// Strategy contract for tax declaration/reporting.
pub trait TaxDeclarationProvider: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn collect_period(&self, request: Value) -> Result<Value, AppError>;
    fn build_report(&self, request: Value) -> Result<Value, AppError>;
    fn submit(&self, request: Value) -> Result<Value, AppError>;
}

/// Adapter: declarative provider registered by Lua module metadata.
/// Actual invocation is delegated by runtime/dispatcher using module+handler names.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LuaProviderDef {
    pub id: String,
    pub name: String,
    pub module: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub handlers: BTreeMap<String, String>,
    #[serde(default)]
    pub settings: Value,
    #[serde(default)]
    pub enabled: bool,
}

impl LuaProviderDef {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.id.trim().is_empty() {
            return Err(AppError::validation("provider id is required"));
        }
        if self.name.trim().is_empty() {
            return Err(AppError::validation(format!("provider '{}' name is required", self.id)));
        }
        if self.module.trim().is_empty() {
            return Err(AppError::validation(format!("provider '{}' module is required", self.id)));
        }
        Ok(())
    }

    pub fn handler(&self, action: &str) -> Option<&str> {
        self.handlers.get(action).map(|s| s.as_str())
    }
}

/// Generic module registration record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub settings: Value,
}

impl ModuleDef {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.id.trim().is_empty() {
            return Err(AppError::validation("module id is required"));
        }
        if self.name.trim().is_empty() {
            return Err(AppError::validation(format!("module '{}' name is required", self.id)));
        }
        Ok(())
    }
}

/// Central extension registry (Registry + Facade).
/// Rust owns this; Lua modules register into it through a controlled context.
#[derive(Default)]
pub struct ExtensionRegistry {
    modules: DashMap<String, ModuleDef>,
    post_types: DashMap<String, PostTypeDef>,
    payment_gateways: DashMap<String, LuaProviderDef>,
    shipping_providers: DashMap<String, LuaProviderDef>,
    tax_calculators: DashMap<String, LuaProviderDef>,
    billing_providers: DashMap<String, LuaProviderDef>,
    invoice_providers: DashMap<String, LuaProviderDef>,
    tax_declaration_providers: DashMap<String, LuaProviderDef>,
    custom_extensions: DashMap<String, ExtensionMeta>, // key: kind:id
}

impl ExtensionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_module(&self, def: ModuleDef) -> Result<(), AppError> {
        def.validate()?;
        self.modules.insert(def.id.clone(), def);
        Ok(())
    }

    pub fn register_post_type(&self, mut def: PostTypeDef) -> Result<(), AppError> {
        def.slug = def.slug.trim().to_lowercase();
        def.validate()?;
        self.post_types.insert(def.slug.clone(), def);
        Ok(())
    }

    pub fn register_product(&self, mut def: PostTypeDef) -> Result<(), AppError> {
        if def.slug.trim().is_empty() {
            def.slug = "product".to_string();
        }
        if def.label.trim().is_empty() {
            def.label = "Product".to_string();
        }
        self.register_post_type(def)
    }

    pub fn register_payment_gateway(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.payment_gateways, "payment", def)
    }

    pub fn register_shipping_provider(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.shipping_providers, "shipping", def)
    }

    pub fn register_tax_calculator(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.tax_calculators, "tax", def)
    }

    pub fn register_billing_provider(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.billing_providers, "billing", def)
    }

    pub fn register_invoice_provider(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.invoice_providers, "invoice", def)
    }

    pub fn register_tax_declaration_provider(&self, def: LuaProviderDef) -> Result<(), AppError> {
        self.register_provider(&self.tax_declaration_providers, "tax_declaration", def)
    }

    pub fn register_custom_extension(&self, kind: &str, meta: ExtensionMeta) -> Result<(), AppError> {
        meta.validate()?;
        let key = format!("{}:{}", kind.trim().to_lowercase(), meta.id);
        self.custom_extensions.insert(key, meta);
        Ok(())
    }

    fn register_provider(
        &self,
        map: &DashMap<String, LuaProviderDef>,
        kind: &str,
        mut def: LuaProviderDef,
    ) -> Result<(), AppError> {
        if def.kind.trim().is_empty() {
            def.kind = kind.to_string();
        }
        def.validate()?;
        map.insert(def.id.clone(), def);
        Ok(())
    }

    pub fn get_post_type(&self, slug: &str) -> Option<PostTypeDef> {
        self.post_types.get(&slug.to_lowercase()).map(|v| v.clone())
    }

    pub fn get_custom_extension(&self, kind: &str, id: &str) -> Option<ExtensionMeta> {
        let key = format!("{}:{}", kind.trim().to_lowercase(), id);
        self.custom_extensions.get(&key).map(|v| v.clone())
    }

    pub fn list_custom_extensions(&self, kind: &str) -> Vec<ExtensionMeta> {
        let prefix = format!("{}:", kind.trim().to_lowercase());
        let mut items: Vec<ExtensionMeta> = self
            .custom_extensions
            .iter()
            .filter(|e| e.key().starts_with(&prefix))
            .map(|e| e.value().clone())
            .collect();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        items
    }

    pub fn list_post_types(&self) -> Vec<PostTypeDef> {
        self.post_types.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_modules(&self) -> Vec<ModuleDef> {
        self.modules.iter().map(|v| v.value().clone()).collect()
    }

    pub fn get_payment_gateway(&self, id: &str) -> Option<LuaProviderDef> {
        self.payment_gateways.get(id).map(|v| v.clone())
    }

    pub fn get_shipping_provider(&self, id: &str) -> Option<LuaProviderDef> {
        self.shipping_providers.get(id).map(|v| v.clone())
    }

    pub fn get_tax_calculator(&self, id: &str) -> Option<LuaProviderDef> {
        self.tax_calculators.get(id).map(|v| v.clone())
    }

    pub fn get_billing_provider(&self, id: &str) -> Option<LuaProviderDef> {
        self.billing_providers.get(id).map(|v| v.clone())
    }

    pub fn get_invoice_provider(&self, id: &str) -> Option<LuaProviderDef> {
        self.invoice_providers.get(id).map(|v| v.clone())
    }

    pub fn get_tax_declaration_provider(&self, id: &str) -> Option<LuaProviderDef> {
        self.tax_declaration_providers.get(id).map(|v| v.clone())
    }

    pub fn list_payment_gateways(&self) -> Vec<LuaProviderDef> {
        self.payment_gateways.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_shipping_providers(&self) -> Vec<LuaProviderDef> {
        self.shipping_providers.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_tax_calculators(&self) -> Vec<LuaProviderDef> {
        self.tax_calculators.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_billing_providers(&self) -> Vec<LuaProviderDef> {
        self.billing_providers.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_invoice_providers(&self) -> Vec<LuaProviderDef> {
        self.invoice_providers.iter().map(|v| v.value().clone()).collect()
    }

    pub fn list_tax_declaration_providers(&self) -> Vec<LuaProviderDef> {
        self.tax_declaration_providers.iter().map(|v| v.value().clone()).collect()
    }

    pub fn summary(&self) -> ExtensionRegistrySummary {
        ExtensionRegistrySummary {
            modules: self.modules.len(),
            post_types: self.post_types.len(),
            payment_gateways: self.payment_gateways.len(),
            shipping_providers: self.shipping_providers.len(),
            tax_calculators: self.tax_calculators.len(),
            billing_providers: self.billing_providers.len(),
            invoice_providers: self.invoice_providers.len(),
            tax_declaration_providers: self.tax_declaration_providers.len(),
            custom_extensions: self.custom_extensions.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExtensionRegistrySummary {
    pub modules: usize,
    pub post_types: usize,
    pub payment_gateways: usize,
    pub shipping_providers: usize,
    pub tax_calculators: usize,
    pub billing_providers: usize,
    pub invoice_providers: usize,
    pub tax_declaration_providers: usize,
    pub custom_extensions: usize,
}

/// Convenience constructor for shared registry.
pub type SharedExtensionRegistry = Arc<ExtensionRegistry>;
