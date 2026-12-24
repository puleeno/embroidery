use embroidery_core::error::AppError;
use crate::models::*;
use embroidery_db::connection::{Database, DbRow};

pub trait FromRow: Sized {
    fn from_row(row: &DbRow) -> Result<Self, AppError>;
}

impl FromRow for Post {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Post {
            id: row.get("id")?,
            title: row.get("title")?,
            content: row.get("content")?,
            excerpt: row.get("excerpt")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("publish") => PostStatus::Publish,
                Some("private") => PostStatus::Private,
                Some("trash") => PostStatus::Trash,
                _ => PostStatus::Draft,
            },
            author_id: row.get("author_id")?,
            category_id: row.get("category_id")?,
            featured_image: row.get("featured_image")?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
            published_at: row
                .get::<Option<String>>("published_at")?
                .map(|s| s.parse())
                .transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for Page {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Page {
            id: row.get("id")?,
            title: row.get("title")?,
            content: row.get("content")?,
            slug: row.get("slug")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("publish") => PageStatus::Publish,
                Some("private") => PageStatus::Private,
                Some("trash") => PageStatus::Trash,
                _ => PageStatus::Draft,
            },
            author_id: row.get("author_id")?,
            parent_id: row.get("parent_id")?,
            template: row.get("template")?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for User {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(User {
            id: row.get("id")?,
            name: row.get("name")?,
            email: row.get("email")?,
            password_hash: row.get("password_hash")?,
            role: match row.get::<Option<String>>("role")?.as_deref() {
                Some("administrator") => UserRole::Administrator,
                Some("editor") => UserRole::Editor,
                Some("author") => UserRole::Author,
                Some("contributor") => UserRole::Contributor,
                _ => UserRole::Subscriber,
            },
            avatar: row.get("avatar")?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Media {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Media {
            id: row.get("id")?,
            filename: row.get("filename")?,
            original_name: row.get("original_name")?,
            mime_type: row.get("mime_type")?,
            size: row.get("size")?,
            url: row.get("url")?,
            path: row.get("path")?,
            author_id: row.get("author_id")?,
            created_at: row.get::<String>("created_at")?.parse()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?
                    .unwrap_or_else(|| "{}".to_string()),
            )?,
        })
    }
}

impl FromRow for Category {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Category {
            id: row.get("id")?,
            name: row.get("name")?,
            slug: row.get("slug")?,
            description: row.get("description")?,
            parent_id: row.get("parent_id")?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Tag {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Tag {
            id: row.get("id")?,
            name: row.get("name")?,
            slug: row.get("slug")?,
            created_at: row.get::<String>("created_at")?.parse()?,
        })
    }
}

impl FromRow for Comment {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Comment {
            id: row.get("id")?,
            post_id: row.get("post_id")?,
            author_id: row.get("author_id")?,
            author_name: row.get("author_name")?,
            content: row.get("content")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("approved") => CommentStatus::Approved,
                Some("spam") => CommentStatus::Spam,
                Some("trash") => CommentStatus::Trash,
                _ => CommentStatus::Pending,
            },
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Product {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Product {
            id: row.get("id")?,
            name: row.get("name")?,
            slug: row.get("slug")?,
            description: row.get("description")?,
            short_description: row.get("short_description")?,
            sku: row.get("sku")?,
            product_type: match row.get::<Option<String>>("product_type")?.as_deref() {
                Some("variable") => ProductType::Variable,
                Some("grouped") => ProductType::Grouped,
                Some("external") => ProductType::External,
                _ => ProductType::Simple,
            },
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("publish") => ProductStatus::Publish,
                Some("private") => ProductStatus::Private,
                Some("trash") => ProductStatus::Trash,
                _ => ProductStatus::Draft,
            },
            category_id: row.get("category_id")?,
            brand: row.get("brand")?,
            weight: row.get("weight")?,
            dimensions: row.get("dimensions")?,
            taxable: row.get("taxable")?,
            shipping_required: row.get("shipping_required")?,
            featured: row.get("featured")?,
            sale_price: row.get("sale_price")?,
            regular_price: row.get("regular_price")?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Variant {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Variant {
            id: row.get("id")?,
            product_id: row.get("product_id")?,
            name: row.get("name")?,
            slug: row.get("slug")?,
            sku: row.get("sku")?,
            regular_price: row.get("regular_price")?,
            sale_price: row.get("sale_price")?,
            stock_quantity: row.get::<i64>("stock_quantity")? as i32,
            weight: row.get("weight")?,
            attributes: serde_json::from_str(
                &row.get::<Option<String>>("attributes")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Order {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Order {
            id: row.get("id")?,
            order_number: row.get("order_number")?,
            customer_id: row.get("customer_id")?,
            customer_email: row.get("customer_email")?,
            customer_name: row.get("customer_name")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("processing") => OrderStatus::Processing,
                Some("completed") => OrderStatus::Completed,
                Some("cancelled") => OrderStatus::Cancelled,
                Some("refunded") => OrderStatus::Refunded,
                Some("failed") => OrderStatus::Failed,
                Some("on_hold") => OrderStatus::OnHold,
                _ => OrderStatus::Pending,
            },
            payment_status: match row.get::<Option<String>>("payment_status")?.as_deref() {
                Some("paid") => OrderPaymentStatus::Paid,
                Some("partially_paid") => OrderPaymentStatus::PartiallyPaid,
                Some("refunded") => OrderPaymentStatus::Refunded,
                Some("failed") => OrderPaymentStatus::Failed,
                _ => OrderPaymentStatus::Unpaid,
            },
            fulfillment_status: match row.get::<Option<String>>("fulfillment_status")?.as_deref() {
                Some("partially_fulfilled") => OrderFulfillmentStatus::PartiallyFulfilled,
                Some("fulfilled") => OrderFulfillmentStatus::Fulfilled,
                Some("shipped") => OrderFulfillmentStatus::Shipped,
                Some("delivered") => OrderFulfillmentStatus::Delivered,
                Some("returned") => OrderFulfillmentStatus::Returned,
                _ => OrderFulfillmentStatus::Unfulfilled,
            },
            currency: row.get("currency")?,
            subtotal: row.get("subtotal")?,
            discount_total: row.get("discount_total")?,
            tax_total: row.get("tax_total")?,
            shipping_total: row.get("shipping_total")?,
            total: row.get("total")?,
            billing_address_id: row.get("billing_address_id")?,
            shipping_address_id: row.get("shipping_address_id")?,
            payment_method: row.get("payment_method")?,
            payment_method_title: row.get("payment_method_title")?,
            transaction_id: row.get("transaction_id")?,
            notes: row.get("notes")?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
            completed_at: row.get::<Option<String>>("completed_at")?.map(|s| s.parse()).transpose()?,
        })
    }
}

impl FromRow for LineItem {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(LineItem {
            id: row.get("id")?,
            order_id: row.get("order_id")?,
            product_id: row.get("product_id")?,
            variant_id: row.get("variant_id")?,
            name: row.get("name")?,
            sku: row.get("sku")?,
            quantity: row.get::<i64>("quantity")? as i32,
            unit_price: row.get("unit_price")?,
            subtotal: row.get("subtotal")?,
            discount_total: row.get("discount_total")?,
            tax_total: row.get("tax_total")?,
            total: row.get("total")?,
            attributes: serde_json::from_str(
                &row.get::<Option<String>>("attributes")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Cart {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Cart {
            id: row.get("id")?,
            customer_id: row.get("customer_id")?,
            session_id: row.get("session_id")?,
            currency: row.get("currency")?,
            subtotal: row.get("subtotal")?,
            discount_total: row.get("discount_total")?,
            tax_total: row.get("tax_total")?,
            shipping_total: row.get("shipping_total")?,
            total: row.get("total")?,
            item_count: row.get::<i64>("item_count")? as i32,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
            expires_at: row.get::<Option<String>>("expires_at")?.map(|s| s.parse()).transpose()?,
        })
    }
}

impl FromRow for CartItem {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(CartItem {
            id: row.get("id")?,
            cart_id: row.get("cart_id")?,
            product_id: row.get("product_id")?,
            variant_id: row.get("variant_id")?,
            name: row.get("name")?,
            sku: row.get("sku")?,
            quantity: row.get::<i64>("quantity")? as i32,
            unit_price: row.get("unit_price")?,
            subtotal: row.get("subtotal")?,
            attributes: serde_json::from_str(
                &row.get::<Option<String>>("attributes")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Customer {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Customer {
            id: row.get("id")?,
            user_id: row.get("user_id")?,
            email: row.get("email")?,
            first_name: row.get("first_name")?,
            last_name: row.get("last_name")?,
            phone: row.get("phone")?,
            avatar: row.get("avatar")?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Address {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Address {
            id: row.get("id")?,
            customer_id: row.get("customer_id")?,
            name: row.get("name")?,
            company: row.get("company")?,
            address_line_1: row.get("address_line_1")?,
            address_line_2: row.get("address_line_2")?,
            city: row.get("city")?,
            state: row.get("state")?,
            postal_code: row.get("postal_code")?,
            country: row.get("country")?,
            phone: row.get("phone")?,
            is_billing: row.get("is_billing")?,
            is_shipping: row.get("is_shipping")?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Payment {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Payment {
            id: row.get("id")?,
            order_id: row.get("order_id")?,
            customer_id: row.get("customer_id")?,
            amount: row.get("amount")?,
            currency: row.get("currency")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("processing") => PaymentStatus::Processing,
                Some("paid") => PaymentStatus::Paid,
                Some("failed") => PaymentStatus::Failed,
                Some("refunded") => PaymentStatus::Refunded,
                Some("partially_refunded") => PaymentStatus::PartiallyRefunded,
                Some("cancelled") => PaymentStatus::Cancelled,
                _ => PaymentStatus::Pending,
            },
            method: match row.get::<Option<String>>("method")?.as_deref() {
                Some("stripe") => PaymentMethod::Stripe,
                Some("paypal") => PaymentMethod::Paypal,
                Some("cod") => PaymentMethod::Cod,
                Some("bank_transfer") => PaymentMethod::BankTransfer,
                _ => PaymentMethod::Manual,
            },
            provider: row.get("provider")?,
            provider_payment_id: row.get("provider_payment_id")?,
            provider_transaction_id: row.get("provider_transaction_id")?,
            fee: row.get("fee")?,
            net_amount: row.get("net_amount")?,
            paid_at: row.get::<Option<String>>("paid_at")?.map(|s| s.parse()).transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Shipment {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Shipment {
            id: row.get("id")?,
            order_id: row.get("order_id")?,
            tracking_number: row.get("tracking_number")?,
            carrier: row.get("carrier")?,
            service: row.get("service")?,
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("processing") => ShipmentStatus::Processing,
                Some("ready_for_shipment") => ShipmentStatus::ReadyForShipment,
                Some("shipped") => ShipmentStatus::Shipped,
                Some("out_for_delivery") => ShipmentStatus::OutForDelivery,
                Some("delivered") => ShipmentStatus::Delivered,
                Some("exception") => ShipmentStatus::Exception,
                Some("returned") => ShipmentStatus::Returned,
                Some("cancelled") => ShipmentStatus::Cancelled,
                _ => ShipmentStatus::Pending,
            },
            shipping_address_id: row.get("shipping_address_id")?,
            shipping_method: row.get("shipping_method")?,
            shipping_cost: row.get("shipping_cost")?,
            shipped_at: row.get::<Option<String>>("shipped_at")?.map(|s| s.parse()).transpose()?,
            delivered_at: row.get::<Option<String>>("delivered_at")?.map(|s| s.parse()).transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Promotion {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Promotion {
            id: row.get("id")?,
            name: row.get("name")?,
            code: row.get("code")?,
            description: row.get("description")?,
            promotion_type: match row.get::<Option<String>>("promotion_type")?.as_deref() {
                Some("fixed_amount") => PromotionType::FixedAmount,
                Some("buy_one_get_one") => PromotionType::BuyOneGetOne,
                Some("free_shipping") => PromotionType::FreeShipping,
                _ => PromotionType::Percentage,
            },
            status: match row.get::<Option<String>>("status")?.as_deref() {
                Some("active") => PromotionStatus::Active,
                Some("expired") => PromotionStatus::Expired,
                Some("paused") => PromotionStatus::Paused,
                _ => PromotionStatus::Draft,
            },
            value: row.get("value")?,
            minimum_spend: row.get("minimum_spend")?,
            maximum_discount: row.get("maximum_discount")?,
            usage_limit: row.get::<Option<i64>>("usage_limit")?.map(|v| v as i32),
            usage_count: row.get::<i64>("usage_count")? as i32,
            applies_to_all_products: row.get("applies_to_all_products")?,
            product_ids: serde_json::from_str(
                &row.get::<Option<String>>("product_ids")?.unwrap_or_else(|| "[]".to_string()),
            )?,
            category_ids: serde_json::from_str(
                &row.get::<Option<String>>("category_ids")?.unwrap_or_else(|| "[]".to_string()),
            )?,
            starts_at: row.get::<Option<String>>("starts_at")?.map(|s| s.parse()).transpose()?,
            expires_at: row.get::<Option<String>>("expires_at")?.map(|s| s.parse()).transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Coupon {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Coupon {
            id: row.get("id")?,
            promotion_id: row.get("promotion_id")?,
            code: row.get("code")?,
            used_by_customer_id: row.get("used_by_customer_id")?,
            used_at: row.get::<Option<String>>("used_at")?.map(|s| s.parse()).transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
        })
    }
}

impl FromRow for InventoryItem {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(InventoryItem {
            id: row.get("id")?,
            product_id: row.get("product_id")?,
            variant_id: row.get("variant_id")?,
            sku: row.get("sku")?,
            quantity: row.get::<i64>("quantity")? as i32,
            reserved_quantity: row.get::<i64>("reserved_quantity")? as i32,
            low_stock_threshold: row.get::<i64>("low_stock_threshold")? as i32,
            track_inventory: row.get("track_inventory")?,
            allow_backorder: row.get("allow_backorder")?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

impl FromRow for Price {
    fn from_row(row: &DbRow) -> Result<Self, AppError> {
        Ok(Price {
            id: row.get("id")?,
            product_id: row.get("product_id")?,
            variant_id: row.get("variant_id")?,
            currency: row.get("currency")?,
            regular_price: row.get("regular_price")?,
            sale_price: row.get("sale_price")?,
            starts_at: row.get::<Option<String>>("starts_at")?.map(|s| s.parse()).transpose()?,
            ends_at: row.get::<Option<String>>("ends_at")?.map(|s| s.parse()).transpose()?,
            meta: serde_json::from_str(
                &row.get::<Option<String>>("meta")?.unwrap_or_else(|| "{}".to_string()),
            )?,
            created_at: row.get::<String>("created_at")?.parse()?,
            updated_at: row.get::<String>("updated_at")?.parse()?,
        })
    }
}

pub struct PostRepository {
    db: Database,
}

impl PostRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, post: Post) -> Result<Post, AppError> {
        self.db.query(
            "INSERT INTO posts (id, title, content, excerpt, status, author_id, category_id, featured_image, created_at, updated_at, published_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )
        .bind(&post.id)
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(match post.status { PostStatus::Publish => "publish", PostStatus::Private => "private", PostStatus::Trash => "trash", _ => "draft" })
        .bind(&post.author_id)
        .bind(&post.category_id)
        .bind(&post.featured_image)
        .bind(post.created_at.to_rfc3339())
        .bind(post.updated_at.to_rfc3339())
        .bind(post.published_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&post.meta)?)
        .execute(&self.db)
        .await?;
        Ok(post)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Post>, AppError> {
        let row = self.db.query("SELECT * FROM posts WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Post::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_published(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM posts WHERE status = 'publish' LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Post::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn update(&self, id: &str, post: Post) -> Result<Post, AppError> {
        self.db.query(
            "UPDATE posts SET title = ?2, content = ?3, excerpt = ?4, status = ?5, author_id = ?6, category_id = ?7, featured_image = ?8, updated_at = ?9, published_at = ?10, meta = ?11 WHERE id = ?1",
        )
        .bind(id)
        .bind(&post.title)
        .bind(&post.content)
        .bind(&post.excerpt)
        .bind(match post.status { PostStatus::Publish => "publish", PostStatus::Private => "private", PostStatus::Trash => "trash", _ => "draft" })
        .bind(&post.author_id)
        .bind(&post.category_id)
        .bind(&post.featured_image)
        .bind(post.updated_at.to_rfc3339())
        .bind(post.published_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&post.meta)?)
        .execute(&self.db)
        .await?;
        Ok(post)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM posts WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM posts LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Post::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM posts").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct PageRepository {
    db: Database,
}

impl PageRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, page: Page) -> Result<Page, AppError> {
        self.db.query(
            "INSERT INTO pages (id, title, content, slug, status, author_id, parent_id, template, created_at, updated_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        )
        .bind(&page.id)
        .bind(&page.title)
        .bind(&page.content)
        .bind(&page.slug)
        .bind(match page.status { PageStatus::Publish => "publish", PageStatus::Private => "private", PageStatus::Trash => "trash", _ => "draft" })
        .bind(&page.author_id)
        .bind(&page.parent_id)
        .bind(&page.template)
        .bind(page.created_at.to_rfc3339())
        .bind(page.updated_at.to_rfc3339())
        .bind(serde_json::to_string(&page.meta)?)
        .execute(&self.db)
        .await?;
        Ok(page)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Page>, AppError> {
        let row = self.db.query("SELECT * FROM pages WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Page::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Page>, AppError> {
        let row = self.db.query("SELECT * FROM pages WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Page::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: &str, page: Page) -> Result<Page, AppError> {
        self.db.query(
            "UPDATE pages SET title = ?2, content = ?3, slug = ?4, status = ?5, author_id = ?6, parent_id = ?7, template = ?8, updated_at = ?9, meta = ?10 WHERE id = ?1",
        )
        .bind(id)
        .bind(&page.title)
        .bind(&page.content)
        .bind(&page.slug)
        .bind(match page.status { PageStatus::Publish => "publish", PageStatus::Private => "private", PageStatus::Trash => "trash", _ => "draft" })
        .bind(&page.author_id)
        .bind(&page.parent_id)
        .bind(&page.template)
        .bind(page.updated_at.to_rfc3339())
        .bind(serde_json::to_string(&page.meta)?)
        .execute(&self.db)
        .await?;
        Ok(page)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM pages WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Page>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM pages LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Page::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM pages").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct UserRepository {
    db: Database,
}

impl UserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, user: User) -> Result<User, AppError> {
        self.db.query(
            "INSERT INTO users (id, name, email, password_hash, role, avatar, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&user.id)
        .bind(&user.name)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(match user.role { UserRole::Administrator => "administrator", UserRole::Editor => "editor", UserRole::Author => "author", UserRole::Contributor => "contributor", _ => "subscriber" })
        .bind(&user.avatar)
        .bind(user.created_at.to_rfc3339())
        .bind(user.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(user)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<User>, AppError> {
        let row = self.db.query("SELECT * FROM users WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(User::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let row = self.db.query("SELECT * FROM users WHERE email = ?1 LIMIT 1")
            .bind(email)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(User::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: &str, user: User) -> Result<User, AppError> {
        self.db.query(
            "UPDATE users SET name = ?2, email = ?3, password_hash = ?4, role = ?5, avatar = ?6, updated_at = ?7 WHERE id = ?1",
        )
        .bind(id)
        .bind(&user.name)
        .bind(&user.email)
        .bind(&user.password_hash)
        .bind(match user.role { UserRole::Administrator => "administrator", UserRole::Editor => "editor", UserRole::Author => "author", UserRole::Contributor => "contributor", _ => "subscriber" })
        .bind(&user.avatar)
        .bind(user.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(user)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM users WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<User>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM users LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(User::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM users").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct MediaRepository {
    db: Database,
}

impl MediaRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, media: Media) -> Result<Media, AppError> {
        self.db.query(
            "INSERT INTO media (id, filename, original_name, mime_type, size, url, path, author_id, created_at, meta) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )
        .bind(&media.id)
        .bind(&media.filename)
        .bind(&media.original_name)
        .bind(&media.mime_type)
        .bind(media.size)
        .bind(&media.url)
        .bind(&media.path)
        .bind(&media.author_id)
        .bind(media.created_at.to_rfc3339())
        .bind(serde_json::to_string(&media.meta)?)
        .execute(&self.db)
        .await?;
        Ok(media)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Media>, AppError> {
        let row = self.db.query("SELECT * FROM media WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Media::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM media WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Media>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM media LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Media::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM media").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct CategoryRepository {
    db: Database,
}

impl CategoryRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, category: Category) -> Result<Category, AppError> {
        self.db.query(
            "INSERT INTO categories (id, name, slug, description, parent_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&category.id)
        .bind(&category.name)
        .bind(&category.slug)
        .bind(&category.description)
        .bind(&category.parent_id)
        .bind(category.created_at.to_rfc3339())
        .bind(category.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(category)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Category>, AppError> {
        let row = self.db.query("SELECT * FROM categories WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Category::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Category>, AppError> {
        let row = self.db.query("SELECT * FROM categories WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Category::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Category>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM categories LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Category::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM categories").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct TagRepository {
    db: Database,
}

impl TagRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, tag: Tag) -> Result<Tag, AppError> {
        self.db.query(
            "INSERT INTO tags (id, name, slug, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&tag.id)
        .bind(&tag.name)
        .bind(&tag.slug)
        .bind(tag.created_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(tag)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Tag>, AppError> {
        let row = self.db.query("SELECT * FROM tags WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Tag::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Tag>, AppError> {
        let row = self.db.query("SELECT * FROM tags WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Tag::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Tag>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM tags LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Tag::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM tags").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct CommentRepository {
    db: Database,
}

impl CommentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, comment: Comment) -> Result<Comment, AppError> {
        self.db.query(
            "INSERT INTO comments (id, post_id, author_id, author_name, content, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(&comment.id)
        .bind(&comment.post_id)
        .bind(&comment.author_id)
        .bind(&comment.author_name)
        .bind(&comment.content)
        .bind(match comment.status { CommentStatus::Approved => "approved", CommentStatus::Spam => "spam", CommentStatus::Trash => "trash", _ => "pending" })
        .bind(comment.created_at.to_rfc3339())
        .bind(comment.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(comment)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Comment>, AppError> {
        let row = self.db.query("SELECT * FROM comments WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Comment::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Comment>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM comments LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Comment::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM comments").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }
}

pub struct SettingRepository {
    db: Database,
}

impl SettingRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn get(&self, key: &str) -> Result<Option<serde_json::Value>, AppError> {
        let row = self.db.query("SELECT value FROM settings WHERE key = ?1 LIMIT 1")
            .bind(key)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(serde_json::from_str(&r.get::<String>("value")?)?)),
            None => Ok(None),
        }
    }

    pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<(), AppError> {
        let value_str = serde_json::to_string(&value)?;
        self.db.query(
            "INSERT INTO settings (key, value, autoload, updated_at) VALUES (?1, ?2, 1, ?3) ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
        )
        .bind(key)
        .bind(value_str)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(())
    }
}

// ============================================================
// Ecommerce repositories
// ============================================================

pub struct ProductRepository {
    db: Database,
}

impl ProductRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, product: Product) -> Result<Product, AppError> {
        self.db.query(
            "INSERT INTO products (id, name, slug, description, short_description, sku, product_type, status, category_id, brand, weight, dimensions, taxable, shipping_required, featured, sale_price, regular_price, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
        )
        .bind(&product.id)
        .bind(&product.name)
        .bind(&product.slug)
        .bind(&product.description)
        .bind(&product.short_description)
        .bind(&product.sku)
        .bind(match product.product_type { ProductType::Simple => "simple", ProductType::Variable => "variable", ProductType::Grouped => "grouped", ProductType::External => "external" })
        .bind(match product.status { ProductStatus::Draft => "draft", ProductStatus::Publish => "publish", ProductStatus::Private => "private", ProductStatus::Trash => "trash" })
        .bind(&product.category_id)
        .bind(&product.brand)
        .bind(product.weight)
        .bind(product.dimensions.clone())
        .bind(product.taxable)
        .bind(product.shipping_required)
        .bind(product.featured)
        .bind(product.sale_price)
        .bind(product.regular_price)
        .bind(serde_json::to_string(&product.meta)?)
        .bind(product.created_at.to_rfc3339())
        .bind(product.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(product)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Product>, AppError> {
        let row = self.db.query("SELECT * FROM products WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Product::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<Product>, AppError> {
        let row = self.db.query("SELECT * FROM products WHERE slug = ?1 LIMIT 1")
            .bind(slug)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Product::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Product>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM products WHERE status = 'publish' LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Product::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM products WHERE status = 'publish'").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }

    pub async fn update(&self, id: &str, product: Product) -> Result<Product, AppError> {
        self.db.query(
            "UPDATE products SET name = ?2, slug = ?3, description = ?4, short_description = ?5, sku = ?6, product_type = ?7, status = ?8, category_id = ?9, brand = ?10, weight = ?11, dimensions = ?12, taxable = ?13, shipping_required = ?14, featured = ?15, sale_price = ?16, regular_price = ?17, meta = ?18, updated_at = ?19 WHERE id = ?1",
        )
        .bind(id)
        .bind(&product.name)
        .bind(&product.slug)
        .bind(&product.description)
        .bind(&product.short_description)
        .bind(&product.sku)
        .bind(match product.product_type { ProductType::Simple => "simple", ProductType::Variable => "variable", ProductType::Grouped => "grouped", ProductType::External => "external" })
        .bind(match product.status { ProductStatus::Draft => "draft", ProductStatus::Publish => "publish", ProductStatus::Private => "private", ProductStatus::Trash => "trash" })
        .bind(&product.category_id)
        .bind(&product.brand)
        .bind(product.weight)
        .bind(product.dimensions.clone())
        .bind(product.taxable)
        .bind(product.shipping_required)
        .bind(product.featured)
        .bind(product.sale_price)
        .bind(product.regular_price)
        .bind(serde_json::to_string(&product.meta)?)
        .bind(product.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(product)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM products WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

pub struct VariantRepository {
    db: Database,
}

impl VariantRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, variant: Variant) -> Result<Variant, AppError> {
        self.db.query(
            "INSERT INTO variants (id, product_id, name, slug, sku, regular_price, sale_price, stock_quantity, weight, attributes, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        )
        .bind(&variant.id)
        .bind(&variant.product_id)
        .bind(&variant.name)
        .bind(&variant.slug)
        .bind(&variant.sku)
        .bind(variant.regular_price)
        .bind(variant.sale_price)
        .bind(variant.stock_quantity as i64)
        .bind(variant.weight)
        .bind(serde_json::to_string(&variant.attributes)?)
        .bind(serde_json::to_string(&variant.meta)?)
        .bind(variant.created_at.to_rfc3339())
        .bind(variant.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(variant)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Variant>, AppError> {
        let row = self.db.query("SELECT * FROM variants WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Variant::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list_by_product(&self, product_id: &str) -> Result<Vec<Variant>, AppError> {
        let rows = self.db.query("SELECT * FROM variants WHERE product_id = ?1")
            .bind(product_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Variant::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct OrderRepository {
    db: Database,
}

impl OrderRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, order: Order) -> Result<Order, AppError> {
        self.db.query(
            "INSERT INTO orders (id, order_number, customer_id, customer_email, customer_name, status, payment_status, fulfillment_status, currency, subtotal, discount_total, tax_total, shipping_total, total, billing_address_id, shipping_address_id, payment_method, payment_method_title, transaction_id, notes, meta, created_at, updated_at, completed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24)",
        )
        .bind(&order.id)
        .bind(&order.order_number)
        .bind(&order.customer_id)
        .bind(&order.customer_email)
        .bind(&order.customer_name)
        .bind(match order.status { OrderStatus::Pending => "pending", OrderStatus::Processing => "processing", OrderStatus::Completed => "completed", OrderStatus::Cancelled => "cancelled", OrderStatus::Refunded => "refunded", OrderStatus::Failed => "failed", OrderStatus::OnHold => "on_hold" })
        .bind(match order.payment_status { OrderPaymentStatus::Unpaid => "unpaid", OrderPaymentStatus::Paid => "paid", OrderPaymentStatus::PartiallyPaid => "partially_paid", OrderPaymentStatus::Refunded => "refunded", OrderPaymentStatus::Failed => "failed" })
        .bind(match order.fulfillment_status { OrderFulfillmentStatus::Unfulfilled => "unfulfilled", OrderFulfillmentStatus::PartiallyFulfilled => "partially_fulfilled", OrderFulfillmentStatus::Fulfilled => "fulfilled", OrderFulfillmentStatus::Shipped => "shipped", OrderFulfillmentStatus::Delivered => "delivered", OrderFulfillmentStatus::Returned => "returned" })
        .bind(&order.currency)
        .bind(order.subtotal)
        .bind(order.discount_total)
        .bind(order.tax_total)
        .bind(order.shipping_total)
        .bind(order.total)
        .bind(&order.billing_address_id)
        .bind(&order.shipping_address_id)
        .bind(&order.payment_method)
        .bind(&order.payment_method_title)
        .bind(&order.transaction_id)
        .bind(&order.notes)
        .bind(serde_json::to_string(&order.meta)?)
        .bind(order.created_at.to_rfc3339())
        .bind(order.updated_at.to_rfc3339())
        .bind(order.completed_at.map(|d| d.to_rfc3339()))
        .execute(&self.db)
        .await?;
        Ok(order)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Order>, AppError> {
        let row = self.db.query("SELECT * FROM orders WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Order::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_order_number(&self, order_number: &str) -> Result<Option<Order>, AppError> {
        let row = self.db.query("SELECT * FROM orders WHERE order_number = ?1 LIMIT 1")
            .bind(order_number)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Order::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Order>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM orders ORDER BY created_at DESC LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Order::from_row(&r)?);
        }
        Ok(result)
    }

    pub async fn count(&self) -> Result<u64, AppError> {
        let row = self.db.query("SELECT COUNT(*) as cnt FROM orders").fetch_one(&self.db).await?;
        let cnt: i64 = row.get("cnt")?;
        Ok(cnt as u64)
    }

    pub async fn update(&self, id: &str, order: Order) -> Result<Order, AppError> {
        self.db.query(
            "UPDATE orders SET order_number = ?2, customer_id = ?3, customer_email = ?4, customer_name = ?5, status = ?6, payment_status = ?7, fulfillment_status = ?8, currency = ?9, subtotal = ?10, discount_total = ?11, tax_total = ?12, shipping_total = ?13, total = ?14, billing_address_id = ?15, shipping_address_id = ?16, payment_method = ?17, payment_method_title = ?18, transaction_id = ?19, notes = ?20, meta = ?21, updated_at = ?22, completed_at = ?23 WHERE id = ?1",
        )
        .bind(id)
        .bind(&order.order_number)
        .bind(&order.customer_id)
        .bind(&order.customer_email)
        .bind(&order.customer_name)
        .bind(match order.status { OrderStatus::Pending => "pending", OrderStatus::Processing => "processing", OrderStatus::Completed => "completed", OrderStatus::Cancelled => "cancelled", OrderStatus::Refunded => "refunded", OrderStatus::Failed => "failed", OrderStatus::OnHold => "on_hold" })
        .bind(match order.payment_status { OrderPaymentStatus::Unpaid => "unpaid", OrderPaymentStatus::Paid => "paid", OrderPaymentStatus::PartiallyPaid => "partially_paid", OrderPaymentStatus::Refunded => "refunded", OrderPaymentStatus::Failed => "failed" })
        .bind(match order.fulfillment_status { OrderFulfillmentStatus::Unfulfilled => "unfulfilled", OrderFulfillmentStatus::PartiallyFulfilled => "partially_fulfilled", OrderFulfillmentStatus::Fulfilled => "fulfilled", OrderFulfillmentStatus::Shipped => "shipped", OrderFulfillmentStatus::Delivered => "delivered", OrderFulfillmentStatus::Returned => "returned" })
        .bind(&order.currency)
        .bind(order.subtotal)
        .bind(order.discount_total)
        .bind(order.tax_total)
        .bind(order.shipping_total)
        .bind(order.total)
        .bind(&order.billing_address_id)
        .bind(&order.shipping_address_id)
        .bind(&order.payment_method)
        .bind(&order.payment_method_title)
        .bind(&order.transaction_id)
        .bind(&order.notes)
        .bind(serde_json::to_string(&order.meta)?)
        .bind(order.updated_at.to_rfc3339())
        .bind(order.completed_at.map(|d| d.to_rfc3339()))
        .execute(&self.db)
        .await?;
        Ok(order)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM orders WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

pub struct LineItemRepository {
    db: Database,
}

impl LineItemRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, item: LineItem) -> Result<LineItem, AppError> {
        self.db.query(
            "INSERT INTO line_items (id, order_id, product_id, variant_id, name, sku, quantity, unit_price, subtotal, discount_total, tax_total, total, attributes, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        )
        .bind(&item.id)
        .bind(&item.order_id)
        .bind(&item.product_id)
        .bind(&item.variant_id)
        .bind(&item.name)
        .bind(&item.sku)
        .bind(item.quantity as i64)
        .bind(item.unit_price)
        .bind(item.subtotal)
        .bind(item.discount_total)
        .bind(item.tax_total)
        .bind(item.total)
        .bind(serde_json::to_string(&item.attributes)?)
        .bind(serde_json::to_string(&item.meta)?)
        .bind(item.created_at.to_rfc3339())
        .bind(item.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(item)
    }

    pub async fn list_by_order(&self, order_id: &str) -> Result<Vec<LineItem>, AppError> {
        let rows = self.db.query("SELECT * FROM line_items WHERE order_id = ?1")
            .bind(order_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(LineItem::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct CartRepository {
    db: Database,
}

impl CartRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, cart: Cart) -> Result<Cart, AppError> {
        self.db.query(
            "INSERT INTO carts (id, customer_id, session_id, currency, subtotal, discount_total, tax_total, shipping_total, total, item_count, meta, created_at, updated_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        )
        .bind(&cart.id)
        .bind(&cart.customer_id)
        .bind(&cart.session_id)
        .bind(&cart.currency)
        .bind(cart.subtotal)
        .bind(cart.discount_total)
        .bind(cart.tax_total)
        .bind(cart.shipping_total)
        .bind(cart.total)
        .bind(cart.item_count as i64)
        .bind(serde_json::to_string(&cart.meta)?)
        .bind(cart.created_at.to_rfc3339())
        .bind(cart.updated_at.to_rfc3339())
        .bind(cart.expires_at.map(|d| d.to_rfc3339()))
        .execute(&self.db)
        .await?;
        Ok(cart)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Cart>, AppError> {
        let row = self.db.query("SELECT * FROM carts WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Cart::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_session(&self, session_id: &str) -> Result<Option<Cart>, AppError> {
        let row = self.db.query("SELECT * FROM carts WHERE session_id = ?1 LIMIT 1")
            .bind(session_id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Cart::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn update(&self, id: &str, cart: Cart) -> Result<Cart, AppError> {
        self.db.query(
            "UPDATE carts SET customer_id = ?2, session_id = ?3, currency = ?4, subtotal = ?5, discount_total = ?6, tax_total = ?7, shipping_total = ?8, total = ?9, item_count = ?10, meta = ?11, updated_at = ?12, expires_at = ?13 WHERE id = ?1",
        )
        .bind(id)
        .bind(&cart.customer_id)
        .bind(&cart.session_id)
        .bind(&cart.currency)
        .bind(cart.subtotal)
        .bind(cart.discount_total)
        .bind(cart.tax_total)
        .bind(cart.shipping_total)
        .bind(cart.total)
        .bind(cart.item_count as i64)
        .bind(serde_json::to_string(&cart.meta)?)
        .bind(cart.updated_at.to_rfc3339())
        .bind(cart.expires_at.map(|d| d.to_rfc3339()))
        .execute(&self.db)
        .await?;
        Ok(cart)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        self.db.query("DELETE FROM carts WHERE id = ?1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

pub struct CartItemRepository {
    db: Database,
}

impl CartItemRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, item: CartItem) -> Result<CartItem, AppError> {
        self.db.query(
            "INSERT INTO cart_items (id, cart_id, product_id, variant_id, name, sku, quantity, unit_price, subtotal, attributes, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        )
        .bind(&item.id)
        .bind(&item.cart_id)
        .bind(&item.product_id)
        .bind(&item.variant_id)
        .bind(&item.name)
        .bind(&item.sku)
        .bind(item.quantity as i64)
        .bind(item.unit_price)
        .bind(item.subtotal)
        .bind(serde_json::to_string(&item.attributes)?)
        .bind(serde_json::to_string(&item.meta)?)
        .bind(item.created_at.to_rfc3339())
        .bind(item.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(item)
    }

    pub async fn list_by_cart(&self, cart_id: &str) -> Result<Vec<CartItem>, AppError> {
        let rows = self.db.query("SELECT * FROM cart_items WHERE cart_id = ?1")
            .bind(cart_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(CartItem::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct CustomerRepository {
    db: Database,
}

impl CustomerRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, customer: Customer) -> Result<Customer, AppError> {
        self.db.query(
            "INSERT INTO customers (id, user_id, email, first_name, last_name, phone, avatar, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        )
        .bind(&customer.id)
        .bind(&customer.user_id)
        .bind(&customer.email)
        .bind(&customer.first_name)
        .bind(&customer.last_name)
        .bind(&customer.phone)
        .bind(&customer.avatar)
        .bind(serde_json::to_string(&customer.meta)?)
        .bind(customer.created_at.to_rfc3339())
        .bind(customer.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(customer)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Customer>, AppError> {
        let row = self.db.query("SELECT * FROM customers WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Customer::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<Customer>, AppError> {
        let row = self.db.query("SELECT * FROM customers WHERE email = ?1 LIMIT 1")
            .bind(email)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Customer::from_row(&r)?)),
            None => Ok(None),
        }
    }
}

pub struct AddressRepository {
    db: Database,
}

impl AddressRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, address: Address) -> Result<Address, AppError> {
        self.db.query(
            "INSERT INTO addresses (id, customer_id, name, company, address_line_1, address_line_2, city, state, postal_code, country, phone, is_billing, is_shipping, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        )
        .bind(&address.id)
        .bind(&address.customer_id)
        .bind(&address.name)
        .bind(&address.company)
        .bind(&address.address_line_1)
        .bind(&address.address_line_2)
        .bind(&address.city)
        .bind(&address.state)
        .bind(&address.postal_code)
        .bind(&address.country)
        .bind(&address.phone)
        .bind(address.is_billing)
        .bind(address.is_shipping)
        .bind(serde_json::to_string(&address.meta)?)
        .bind(address.created_at.to_rfc3339())
        .bind(address.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(address)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Address>, AppError> {
        let row = self.db.query("SELECT * FROM addresses WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Address::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list_by_customer(&self, customer_id: &str) -> Result<Vec<Address>, AppError> {
        let rows = self.db.query("SELECT * FROM addresses WHERE customer_id = ?1")
            .bind(customer_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Address::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct PaymentRepository {
    db: Database,
}

impl PaymentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, payment: Payment) -> Result<Payment, AppError> {
        self.db.query(
            "INSERT INTO payments (id, order_id, customer_id, amount, currency, status, method, provider, provider_payment_id, provider_transaction_id, fee, net_amount, paid_at, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        )
        .bind(&payment.id)
        .bind(&payment.order_id)
        .bind(&payment.customer_id)
        .bind(payment.amount)
        .bind(&payment.currency)
        .bind(match payment.status { PaymentStatus::Pending => "pending", PaymentStatus::Processing => "processing", PaymentStatus::Paid => "paid", PaymentStatus::Failed => "failed", PaymentStatus::Refunded => "refunded", PaymentStatus::PartiallyRefunded => "partially_refunded", PaymentStatus::Cancelled => "cancelled" })
        .bind(match payment.method { PaymentMethod::Manual => "manual", PaymentMethod::Stripe => "stripe", PaymentMethod::Paypal => "paypal", PaymentMethod::Cod => "cod", PaymentMethod::BankTransfer => "bank_transfer" })
        .bind(&payment.provider)
        .bind(&payment.provider_payment_id)
        .bind(&payment.provider_transaction_id)
        .bind(payment.fee)
        .bind(payment.net_amount)
        .bind(payment.paid_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&payment.meta)?)
        .bind(payment.created_at.to_rfc3339())
        .bind(payment.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(payment)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Payment>, AppError> {
        let row = self.db.query("SELECT * FROM payments WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Payment::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_order(&self, order_id: &str) -> Result<Vec<Payment>, AppError> {
        let rows = self.db.query("SELECT * FROM payments WHERE order_id = ?1")
            .bind(order_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Payment::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct ShipmentRepository {
    db: Database,
}

impl ShipmentRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, shipment: Shipment) -> Result<Shipment, AppError> {
        self.db.query(
            "INSERT INTO shipments (id, order_id, tracking_number, carrier, service, status, shipping_address_id, shipping_method, shipping_cost, shipped_at, delivered_at, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        )
        .bind(&shipment.id)
        .bind(&shipment.order_id)
        .bind(&shipment.tracking_number)
        .bind(&shipment.carrier)
        .bind(&shipment.service)
        .bind(match shipment.status { ShipmentStatus::Pending => "pending", ShipmentStatus::Processing => "processing", ShipmentStatus::ReadyForShipment => "ready_for_shipment", ShipmentStatus::Shipped => "shipped", ShipmentStatus::OutForDelivery => "out_for_delivery", ShipmentStatus::Delivered => "delivered", ShipmentStatus::Exception => "exception", ShipmentStatus::Returned => "returned", ShipmentStatus::Cancelled => "cancelled" })
        .bind(&shipment.shipping_address_id)
        .bind(&shipment.shipping_method)
        .bind(shipment.shipping_cost)
        .bind(shipment.shipped_at.map(|d| d.to_rfc3339()))
        .bind(shipment.delivered_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&shipment.meta)?)
        .bind(shipment.created_at.to_rfc3339())
        .bind(shipment.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(shipment)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Shipment>, AppError> {
        let row = self.db.query("SELECT * FROM shipments WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Shipment::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_order(&self, order_id: &str) -> Result<Vec<Shipment>, AppError> {
        let rows = self.db.query("SELECT * FROM shipments WHERE order_id = ?1")
            .bind(order_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Shipment::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct PromotionRepository {
    db: Database,
}

impl PromotionRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, promotion: Promotion) -> Result<Promotion, AppError> {
        self.db.query(
            "INSERT INTO promotions (id, name, code, description, promotion_type, status, value, minimum_spend, maximum_discount, usage_limit, usage_count, applies_to_all_products, product_ids, category_ids, starts_at, expires_at, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        )
        .bind(&promotion.id)
        .bind(&promotion.name)
        .bind(&promotion.code)
        .bind(&promotion.description)
        .bind(match promotion.promotion_type { PromotionType::Percentage => "percentage", PromotionType::FixedAmount => "fixed_amount", PromotionType::BuyOneGetOne => "buy_one_get_one", PromotionType::FreeShipping => "free_shipping" })
        .bind(match promotion.status { PromotionStatus::Draft => "draft", PromotionStatus::Active => "active", PromotionStatus::Expired => "expired", PromotionStatus::Paused => "paused" })
        .bind(promotion.value)
        .bind(promotion.minimum_spend)
        .bind(promotion.maximum_discount)
        .bind(promotion.usage_limit.map(|v| v as i64))
        .bind(promotion.usage_count as i64)
        .bind(promotion.applies_to_all_products)
        .bind(serde_json::to_string(&promotion.product_ids)?)
        .bind(serde_json::to_string(&promotion.category_ids)?)
        .bind(promotion.starts_at.map(|d| d.to_rfc3339()))
        .bind(promotion.expires_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&promotion.meta)?)
        .bind(promotion.created_at.to_rfc3339())
        .bind(promotion.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(promotion)
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<Promotion>, AppError> {
        let row = self.db.query("SELECT * FROM promotions WHERE id = ?1 LIMIT 1")
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Promotion::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn find_by_code(&self, code: &str) -> Result<Option<Promotion>, AppError> {
        let row = self.db.query("SELECT * FROM promotions WHERE code = ?1 LIMIT 1")
            .bind(code)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Promotion::from_row(&r)?)),
            None => Ok(None),
        }
    }

    pub async fn list(&self, page: u64, per_page: u64) -> Result<Vec<Promotion>, AppError> {
        let offset = (page.saturating_sub(1)) * per_page;
        let rows = self.db.query("SELECT * FROM promotions WHERE status = 'active' LIMIT ?1 OFFSET ?2")
            .bind(per_page as i64)
            .bind(offset as i64)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Promotion::from_row(&r)?);
        }
        Ok(result)
    }
}

pub struct CouponRepository {
    db: Database,
}

impl CouponRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, coupon: Coupon) -> Result<Coupon, AppError> {
        self.db.query(
            "INSERT INTO coupons (id, promotion_id, code, used_by_customer_id, used_at, meta, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&coupon.id)
        .bind(&coupon.promotion_id)
        .bind(&coupon.code)
        .bind(&coupon.used_by_customer_id)
        .bind(coupon.used_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&coupon.meta)?)
        .bind(coupon.created_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(coupon)
    }

    pub async fn find_by_code(&self, code: &str) -> Result<Option<Coupon>, AppError> {
        let row = self.db.query("SELECT * FROM coupons WHERE code = ?1 LIMIT 1")
            .bind(code)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(Coupon::from_row(&r)?)),
            None => Ok(None),
        }
    }
}

pub struct InventoryRepository {
    db: Database,
}

impl InventoryRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, item: InventoryItem) -> Result<InventoryItem, AppError> {
        self.db.query(
            "INSERT INTO inventory_items (id, product_id, variant_id, sku, quantity, reserved_quantity, low_stock_threshold, track_inventory, allow_backorder, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )
        .bind(&item.id)
        .bind(&item.product_id)
        .bind(&item.variant_id)
        .bind(&item.sku)
        .bind(item.quantity as i64)
        .bind(item.reserved_quantity as i64)
        .bind(item.low_stock_threshold as i64)
        .bind(item.track_inventory)
        .bind(item.allow_backorder)
        .bind(serde_json::to_string(&item.meta)?)
        .bind(item.created_at.to_rfc3339())
        .bind(item.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(item)
    }

    pub async fn find_by_product(&self, product_id: &str) -> Result<Option<InventoryItem>, AppError> {
        let row = self.db.query("SELECT * FROM inventory_items WHERE product_id = ?1 LIMIT 1")
            .bind(product_id)
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok(Some(InventoryItem::from_row(&r)?)),
            None => Ok(None),
        }
    }
}

pub struct PriceRepository {
    db: Database,
}

impl PriceRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn create(&self, price: Price) -> Result<Price, AppError> {
        self.db.query(
            "INSERT INTO prices (id, product_id, variant_id, currency, regular_price, sale_price, starts_at, ends_at, meta, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        )
        .bind(&price.id)
        .bind(&price.product_id)
        .bind(&price.variant_id)
        .bind(&price.currency)
        .bind(price.regular_price)
        .bind(price.sale_price)
        .bind(price.starts_at.map(|d| d.to_rfc3339()))
        .bind(price.ends_at.map(|d| d.to_rfc3339()))
        .bind(serde_json::to_string(&price.meta)?)
        .bind(price.created_at.to_rfc3339())
        .bind(price.updated_at.to_rfc3339())
        .execute(&self.db)
        .await?;
        Ok(price)
    }

    pub async fn find_by_product(&self, product_id: &str) -> Result<Vec<Price>, AppError> {
        let rows = self.db.query("SELECT * FROM prices WHERE product_id = ?1")
            .bind(product_id)
            .fetch_all(&self.db)
            .await?;
        let mut result = Vec::new();
        for r in rows {
            result.push(Price::from_row(&r)?);
        }
        Ok(result)
    }
}
