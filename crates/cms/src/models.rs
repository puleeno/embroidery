use embroidery_core::traits::Entity;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub status: PostStatus,
    pub author_id: String,
    pub category_id: Option<String>,
    pub featured_image: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
}

impl Entity for Post {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PostStatus {
    #[default]
    Draft,
    Publish,
    Private,
    Trash,
}

impl Post {
    pub fn new(title: String, content: String, author_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            excerpt: None,
            status: PostStatus::Draft,
            author_id,
            category_id: None,
            featured_image: None,
            created_at: now,
            updated_at: now,
            published_at: None,
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub content: String,
    pub slug: String,
    pub status: PageStatus,
    pub author_id: String,
    pub parent_id: Option<String>,
    pub template: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub meta: serde_json::Value,
}

impl Entity for Page {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PageStatus {
    #[default]
    Draft,
    Publish,
    Private,
    Trash,
}

impl Page {
    pub fn new(title: String, content: String, slug: String, author_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            content,
            slug,
            status: PageStatus::Draft,
            author_id,
            parent_id: None,
            template: None,
            created_at: now,
            updated_at: now,
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: UserRole,
    pub avatar: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for User {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum UserRole {
    Administrator,
    Editor,
    Author,
    Contributor,
    #[default]
    Subscriber,
}

impl User {
    pub fn new(name: String, email: String, password_hash: String, role: UserRole) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            email,
            password_hash,
            role,
            avatar: None,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size: i64,
    pub url: String,
    pub path: String,
    pub author_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub meta: serde_json::Value,
}

impl Entity for Media {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Media {
    pub fn new(
        filename: String,
        original_name: String,
        mime_type: String,
        size: i64,
        url: String,
        path: String,
        author_id: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            filename,
            original_name,
            mime_type,
            size,
            url,
            path,
            author_id,
            created_at: Utc::now(),
            meta: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Category {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Category {
    pub fn new(name: String, slug: String, description: Option<String>, parent_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            slug,
            description,
            parent_id,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime<Utc>,
}

impl Entity for Tag {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Tag {
    pub fn new(name: String, slug: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            slug,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub author_id: Option<String>,
    pub author_name: String,
    pub content: String,
    pub status: CommentStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Comment {
    fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum CommentStatus {
    #[default]
    Pending,
    Approved,
    Spam,
    Trash,
}

impl Comment {
    pub fn new(post_id: String, author_name: String, content: String, author_id: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            post_id,
            author_id,
            author_name,
            content,
            status: CommentStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: serde_json::Value,
    pub autoload: bool,
    pub updated_at: DateTime<Utc>,
}

impl Setting {
    pub fn new(key: String, value: serde_json::Value, autoload: bool) -> Self {
        Self {
            key,
            value,
            autoload,
            updated_at: Utc::now(),
        }
    }
}

// ============================================================
// Ecommerce models
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum ProductType {
    #[default]
    Simple,
    Variable,
    Grouped,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum ProductStatus {
    #[default]
    Draft,
    Publish,
    Private,
    Trash,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub short_description: Option<String>,
    pub sku: Option<String>,
    pub product_type: ProductType,
    pub status: ProductStatus,
    pub category_id: Option<String>,
    pub brand: Option<String>,
    pub weight: Option<f64>,
    pub dimensions: Option<serde_json::Value>,
    pub taxable: bool,
    pub shipping_required: bool,
    pub featured: bool,
    pub sale_price: Option<f64>,
    pub regular_price: f64,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Product {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Product {
    pub fn new(name: String, slug: String, regular_price: f64) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            slug,
            description: None,
            short_description: None,
            sku: None,
            product_type: ProductType::Simple,
            status: ProductStatus::Draft,
            category_id: None,
            brand: None,
            weight: None,
            dimensions: None,
            taxable: true,
            shipping_required: true,
            featured: false,
            sale_price: None,
            regular_price,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub slug: String,
    pub sku: Option<String>,
    pub regular_price: f64,
    pub sale_price: Option<f64>,
    pub stock_quantity: i32,
    pub weight: Option<f64>,
    pub attributes: serde_json::Value,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Variant {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Variant {
    pub fn new(product_id: String, name: String, regular_price: f64) -> Self {
        let now = Utc::now();
        let slug = name.to_ascii_lowercase().replace(' ', "-");
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            name,
            slug,
            sku: None,
            regular_price,
            sale_price: None,
            stock_quantity: 0,
            weight: None,
            attributes: serde_json::json!({}),
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum OrderStatus {
    #[default]
    Pending,
    Processing,
    Completed,
    Cancelled,
    Refunded,
    Failed,
    OnHold,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum OrderPaymentStatus {
    #[default]
    Unpaid,
    Paid,
    PartiallyPaid,
    Refunded,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum OrderFulfillmentStatus {
    #[default]
    Unfulfilled,
    PartiallyFulfilled,
    Fulfilled,
    Shipped,
    Delivered,
    Returned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub order_number: String,
    pub customer_id: Option<String>,
    pub customer_email: String,
    pub customer_name: String,
    pub status: OrderStatus,
    pub payment_status: OrderPaymentStatus,
    pub fulfillment_status: OrderFulfillmentStatus,
    pub currency: String,
    pub subtotal: f64,
    pub discount_total: f64,
    pub tax_total: f64,
    pub shipping_total: f64,
    pub total: f64,
    pub billing_address_id: Option<String>,
    pub shipping_address_id: Option<String>,
    pub payment_method: Option<String>,
    pub payment_method_title: Option<String>,
    pub transaction_id: Option<String>,
    pub notes: Option<String>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl Entity for Order {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Order {
    pub fn new(customer_email: String, customer_name: String, currency: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            order_number: format!("ORD-{}", now.timestamp()),
            customer_id: None,
            customer_email,
            customer_name,
            status: OrderStatus::Pending,
            payment_status: OrderPaymentStatus::Unpaid,
            fulfillment_status: OrderFulfillmentStatus::Unfulfilled,
            currency,
            subtotal: 0.0,
            discount_total: 0.0,
            tax_total: 0.0,
            shipping_total: 0.0,
            total: 0.0,
            billing_address_id: None,
            shipping_address_id: None,
            payment_method: None,
            payment_method_title: None,
            transaction_id: None,
            notes: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
            completed_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineItem {
    pub id: String,
    pub order_id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub name: String,
    pub sku: Option<String>,
    pub quantity: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub discount_total: f64,
    pub tax_total: f64,
    pub total: f64,
    pub attributes: serde_json::Value,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for LineItem {
    fn id(&self) -> &str {
        &self.id
    }
}

impl LineItem {
    pub fn new(order_id: String, product_id: String, name: String, quantity: i32, unit_price: f64) -> Self {
        let now = Utc::now();
        let subtotal = unit_price * quantity as f64;
        Self {
            id: Uuid::new_v4().to_string(),
            order_id,
            product_id,
            variant_id: None,
            name,
            sku: None,
            quantity,
            unit_price,
            subtotal,
            discount_total: 0.0,
            tax_total: 0.0,
            total: subtotal,
            attributes: serde_json::json!({}),
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cart {
    pub id: String,
    pub customer_id: Option<String>,
    pub session_id: Option<String>,
    pub currency: String,
    pub subtotal: f64,
    pub discount_total: f64,
    pub tax_total: f64,
    pub shipping_total: f64,
    pub total: f64,
    pub item_count: i32,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

impl Entity for Cart {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Cart {
    pub fn new(currency: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            customer_id: None,
            session_id: None,
            currency,
            subtotal: 0.0,
            discount_total: 0.0,
            tax_total: 0.0,
            shipping_total: 0.0,
            total: 0.0,
            item_count: 0,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
            expires_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub id: String,
    pub cart_id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub name: String,
    pub sku: Option<String>,
    pub quantity: i32,
    pub unit_price: f64,
    pub subtotal: f64,
    pub attributes: serde_json::Value,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for CartItem {
    fn id(&self) -> &str {
        &self.id
    }
}

impl CartItem {
    pub fn new(cart_id: String, product_id: String, name: String, quantity: i32, unit_price: f64) -> Self {
        let now = Utc::now();
        let subtotal = unit_price * quantity as f64;
        Self {
            id: Uuid::new_v4().to_string(),
            cart_id,
            product_id,
            variant_id: None,
            name,
            sku: None,
            quantity,
            unit_price,
            subtotal,
            attributes: serde_json::json!({}),
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: String,
    pub user_id: Option<String>,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub avatar: Option<String>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Customer {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Customer {
    pub fn new(email: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            user_id: None,
            email,
            first_name: None,
            last_name: None,
            phone: None,
            avatar: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub id: String,
    pub customer_id: String,
    pub name: String,
    pub company: Option<String>,
    pub address_line_1: String,
    pub address_line_2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub phone: Option<String>,
    pub is_billing: bool,
    pub is_shipping: bool,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Address {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Address {
    pub fn new(customer_id: String, name: String, country: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            customer_id,
            name,
            company: None,
            address_line_1: String::new(),
            address_line_2: None,
            city: String::new(),
            state: None,
            postal_code: None,
            country,
            phone: None,
            is_billing: true,
            is_shipping: true,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PaymentStatus {
    #[default]
    Pending,
    Processing,
    Paid,
    Failed,
    Refunded,
    PartiallyRefunded,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PaymentMethod {
    #[default]
    Manual,
    Stripe,
    Paypal,
    Cod,
    BankTransfer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: String,
    pub order_id: String,
    pub customer_id: Option<String>,
    pub amount: f64,
    pub currency: String,
    pub status: PaymentStatus,
    pub method: PaymentMethod,
    pub provider: String,
    pub provider_payment_id: Option<String>,
    pub provider_transaction_id: Option<String>,
    pub fee: f64,
    pub net_amount: f64,
    pub paid_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Payment {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Payment {
    pub fn new(order_id: String, amount: f64, currency: String, provider: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            order_id,
            customer_id: None,
            amount,
            currency,
            status: PaymentStatus::Pending,
            method: PaymentMethod::Manual,
            provider,
            provider_payment_id: None,
            provider_transaction_id: None,
            fee: 0.0,
            net_amount: amount,
            paid_at: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum ShipmentStatus {
    #[default]
    Pending,
    Processing,
    ReadyForShipment,
    Shipped,
    OutForDelivery,
    Delivered,
    Exception,
    Returned,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shipment {
    pub id: String,
    pub order_id: String,
    pub tracking_number: Option<String>,
    pub carrier: Option<String>,
    pub service: Option<String>,
    pub status: ShipmentStatus,
    pub shipping_address_id: Option<String>,
    pub shipping_method: Option<String>,
    pub shipping_cost: f64,
    pub shipped_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Shipment {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Shipment {
    pub fn new(order_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            order_id,
            tracking_number: None,
            carrier: None,
            service: None,
            status: ShipmentStatus::Pending,
            shipping_address_id: None,
            shipping_method: None,
            shipping_cost: 0.0,
            shipped_at: None,
            delivered_at: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PromotionType {
    #[default]
    Percentage,
    FixedAmount,
    BuyOneGetOne,
    FreeShipping,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "TEXT")]
pub enum PromotionStatus {
    #[default]
    Draft,
    Active,
    Expired,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Promotion {
    pub id: String,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub promotion_type: PromotionType,
    pub status: PromotionStatus,
    pub value: f64,
    pub minimum_spend: Option<f64>,
    pub maximum_discount: Option<f64>,
    pub usage_limit: Option<i32>,
    pub usage_count: i32,
    pub applies_to_all_products: bool,
    pub product_ids: Vec<String>,
    pub category_ids: Vec<String>,
    pub starts_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Promotion {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Promotion {
    pub fn new(name: String, code: String, promotion_type: PromotionType, value: f64) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            code,
            description: None,
            promotion_type,
            status: PromotionStatus::Draft,
            value,
            minimum_spend: None,
            maximum_discount: None,
            usage_limit: None,
            usage_count: 0,
            applies_to_all_products: true,
            product_ids: Vec::new(),
            category_ids: Vec::new(),
            starts_at: None,
            expires_at: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coupon {
    pub id: String,
    pub promotion_id: String,
    pub code: String,
    pub used_by_customer_id: Option<String>,
    pub used_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl Entity for Coupon {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Coupon {
    pub fn new(promotion_id: String, code: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            promotion_id,
            code,
            used_by_customer_id: None,
            used_at: None,
            meta: serde_json::json!({}),
            created_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub sku: Option<String>,
    pub quantity: i32,
    pub reserved_quantity: i32,
    pub low_stock_threshold: i32,
    pub track_inventory: bool,
    pub allow_backorder: bool,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for InventoryItem {
    fn id(&self) -> &str {
        &self.id
    }
}

impl InventoryItem {
    pub fn new(product_id: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            variant_id: None,
            sku: None,
            quantity: 0,
            reserved_quantity: 0,
            low_stock_threshold: 5,
            track_inventory: true,
            allow_backorder: false,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Price {
    pub id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub currency: String,
    pub regular_price: f64,
    pub sale_price: Option<f64>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub meta: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Price {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Price {
    pub fn new(product_id: String, currency: String, regular_price: f64) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            product_id,
            variant_id: None,
            currency,
            regular_price,
            sale_price: None,
            starts_at: None,
            ends_at: None,
            meta: serde_json::json!({}),
            created_at: now,
            updated_at: now,
        }
    }
}
