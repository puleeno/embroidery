use embroidery_core::error::AppError;
use crate::models::*;
use crate::repositories::*;
use embroidery_db::connection::Database;
use tracing::{debug, info};

pub struct PostService {
    repo: PostRepository,
}

impl PostService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: PostRepository::new(db),
        }
    }

    pub async fn create_post(&self, post: Post) -> Result<Post, AppError> {
        debug!("Creating post: {}", post.title);
        let post = self.repo.create(post).await?;
        info!("Post created: {}", post.id);
        Ok(post)
    }

    pub async fn get_post(&self, id: &str) -> Result<Option<Post>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_posts(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn list_published(&self, page: u64, per_page: u64) -> Result<Vec<Post>, AppError> {
        self.repo.find_published(page, per_page).await
    }

    pub async fn update_post(&self, id: &str, post: Post) -> Result<Post, AppError> {
        self.repo.update(id, post).await
    }

    pub async fn delete_post(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_posts(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct PageService {
    repo: PageRepository,
}

impl PageService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: PageRepository::new(db),
        }
    }

    pub async fn create_page(&self, page: Page) -> Result<Page, AppError> {
        debug!("Creating page: {}", page.title);
        let page = self.repo.create(page).await?;
        info!("Page created: {}", page.id);
        Ok(page)
    }

    pub async fn get_page(&self, id: &str) -> Result<Option<Page>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_page_by_slug(&self, slug: &str) -> Result<Option<Page>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_pages(&self, page: u64, per_page: u64) -> Result<Vec<Page>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn update_page(&self, id: &str, page: Page) -> Result<Page, AppError> {
        self.repo.update(id, page).await
    }

    pub async fn delete_page(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_pages(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct UserService {
    repo: UserRepository,
}

impl UserService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: UserRepository::new(db),
        }
    }

    pub async fn create_user(&self, user: User) -> Result<User, AppError> {
        debug!("Creating user: {}", user.email);
        let existing = self.repo.find_by_email(&user.email).await?;
        if existing.is_some() {
            return Err(AppError::validation(format!("Email already exists: {}", user.email)));
        }
        let user = self.repo.create(user).await?;
        info!("User created: {}", user.id);
        Ok(user)
    }

    pub async fn get_user(&self, id: &str) -> Result<Option<User>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        self.repo.find_by_email(email).await
    }

    pub async fn list_users(&self, page: u64, per_page: u64) -> Result<Vec<User>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn update_user(&self, id: &str, user: User) -> Result<User, AppError> {
        self.repo.update(id, user).await
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_users(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct MediaService {
    repo: MediaRepository,
}

impl MediaService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: MediaRepository::new(db),
        }
    }

    pub async fn create_media(&self, media: Media) -> Result<Media, AppError> {
        debug!("Creating media: {}", media.original_name);
        let media = self.repo.create(media).await?;
        info!("Media created: {}", media.id);
        Ok(media)
    }

    pub async fn get_media(&self, id: &str) -> Result<Option<Media>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_media(&self, page: u64, per_page: u64) -> Result<Vec<Media>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn delete_media(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    pub async fn count_media(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: CategoryRepository::new(db),
        }
    }

    pub async fn create_category(&self, category: Category) -> Result<Category, AppError> {
        let category = self.repo.create(category).await?;
        Ok(category)
    }

    pub async fn get_category(&self, id: &str) -> Result<Option<Category>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_category_by_slug(&self, slug: &str) -> Result<Option<Category>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_categories(&self, page: u64, per_page: u64) -> Result<Vec<Category>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_categories(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct TagService {
    repo: TagRepository,
}

impl TagService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: TagRepository::new(db),
        }
    }

    pub async fn create_tag(&self, tag: Tag) -> Result<Tag, AppError> {
        let tag = self.repo.create(tag).await?;
        Ok(tag)
    }

    pub async fn get_tag(&self, id: &str) -> Result<Option<Tag>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_tag_by_slug(&self, slug: &str) -> Result<Option<Tag>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_tags(&self, page: u64, per_page: u64) -> Result<Vec<Tag>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_tags(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct CommentService {
    repo: CommentRepository,
}

impl CommentService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: CommentRepository::new(db),
        }
    }

    pub async fn create_comment(&self, comment: Comment) -> Result<Comment, AppError> {
        let comment = self.repo.create(comment).await?;
        Ok(comment)
    }

    pub async fn get_comment(&self, id: &str) -> Result<Option<Comment>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_comments(&self, page: u64, per_page: u64) -> Result<Vec<Comment>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_comments(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }
}

pub struct SettingService {
    repo: SettingRepository,
}

impl SettingService {
    pub fn new(db: Database) -> Self {
        Self {
            repo: SettingRepository::new(db),
        }
    }

    pub async fn get(&self, key: &str) -> Result<Option<serde_json::Value>, AppError> {
        self.repo.get(key).await
    }

    pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<(), AppError> {
        self.repo.set(key, value).await
    }
}


pub struct ProductService {
    repo: ProductRepository,
}

impl ProductService {
    pub fn new(db: Database) -> Self {
        Self { repo: ProductRepository::new(db) }
    }

    pub async fn create_product(&self, product: Product) -> Result<Product, AppError> {
        debug!("Creating product: {}", product.name);
        let product = self.repo.create(product).await?;
        info!("Product created: {}", product.id);
        Ok(product)
    }

    pub async fn get_product(&self, id: &str) -> Result<Option<Product>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_product_by_slug(&self, slug: &str) -> Result<Option<Product>, AppError> {
        self.repo.find_by_slug(slug).await
    }

    pub async fn list_products(&self, page: u64, per_page: u64) -> Result<Vec<Product>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_products(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }

    pub async fn update_product(&self, id: &str, product: Product) -> Result<Product, AppError> {
        self.repo.update(id, product).await
    }

    pub async fn delete_product(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}

pub struct VariantService {
    repo: VariantRepository,
}

impl VariantService {
    pub fn new(db: Database) -> Self {
        Self { repo: VariantRepository::new(db) }
    }

    pub async fn create_variant(&self, variant: Variant) -> Result<Variant, AppError> {
        debug!("Creating variant: {}", variant.name);
        let variant = self.repo.create(variant).await?;
        info!("Variant created: {}", variant.id);
        Ok(variant)
    }

    pub async fn get_variant(&self, id: &str) -> Result<Option<Variant>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_variants_by_product(&self, product_id: &str) -> Result<Vec<Variant>, AppError> {
        self.repo.list_by_product(product_id).await
    }
}

pub struct OrderService {
    repo: OrderRepository,
}

impl OrderService {
    pub fn new(db: Database) -> Self {
        Self { repo: OrderRepository::new(db) }
    }

    pub async fn create_order(&self, order: Order) -> Result<Order, AppError> {
        debug!("Creating order: {}", order.order_number);
        let order = self.repo.create(order).await?;
        info!("Order created: {}", order.id);
        Ok(order)
    }

    pub async fn get_order(&self, id: &str) -> Result<Option<Order>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_order_by_number(&self, number: &str) -> Result<Option<Order>, AppError> {
        self.repo.find_by_order_number(number).await
    }

    pub async fn list_orders(&self, page: u64, per_page: u64) -> Result<Vec<Order>, AppError> {
        self.repo.list(page, per_page).await
    }

    pub async fn count_orders(&self) -> Result<u64, AppError> {
        self.repo.count().await
    }

    pub async fn update_order(&self, id: &str, order: Order) -> Result<Order, AppError> {
        self.repo.update(id, order).await
    }

    pub async fn delete_order(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}

pub struct LineItemService {
    repo: LineItemRepository,
}

impl LineItemService {
    pub fn new(db: Database) -> Self {
        Self { repo: LineItemRepository::new(db) }
    }

    pub async fn create_line_item(&self, item: LineItem) -> Result<LineItem, AppError> {
        debug!("Creating line item: {}", item.name);
        let item = self.repo.create(item).await?;
        info!("Line item created: {}", item.id);
        Ok(item)
    }

    pub async fn list_line_items_by_order(&self, order_id: &str) -> Result<Vec<LineItem>, AppError> {
        self.repo.list_by_order(order_id).await
    }
}

pub struct CartService {
    repo: CartRepository,
}

impl CartService {
    pub fn new(db: Database) -> Self {
        Self { repo: CartRepository::new(db) }
    }

    pub async fn create_cart(&self, cart: Cart) -> Result<Cart, AppError> {
        debug!("Creating cart: {}", cart.id);
        let cart = self.repo.create(cart).await?;
        info!("Cart created: {}", cart.id);
        Ok(cart)
    }

    pub async fn get_cart(&self, id: &str) -> Result<Option<Cart>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_cart_by_session(&self, session_id: &str) -> Result<Option<Cart>, AppError> {
        self.repo.find_by_session(session_id).await
    }

    pub async fn update_cart(&self, id: &str, cart: Cart) -> Result<Cart, AppError> {
        self.repo.update(id, cart).await
    }

    pub async fn delete_cart(&self, id: &str) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}

pub struct CartItemService {
    repo: CartItemRepository,
}

impl CartItemService {
    pub fn new(db: Database) -> Self {
        Self { repo: CartItemRepository::new(db) }
    }

    pub async fn create_cart_item(&self, item: CartItem) -> Result<CartItem, AppError> {
        debug!("Creating cart item: {}", item.name);
        let item = self.repo.create(item).await?;
        info!("Cart item created: {}", item.id);
        Ok(item)
    }

    pub async fn list_cart_items_by_cart(&self, cart_id: &str) -> Result<Vec<CartItem>, AppError> {
        self.repo.list_by_cart(cart_id).await
    }
}

pub struct CustomerService {
    repo: CustomerRepository,
}

impl CustomerService {
    pub fn new(db: Database) -> Self {
        Self { repo: CustomerRepository::new(db) }
    }

    pub async fn create_customer(&self, customer: Customer) -> Result<Customer, AppError> {
        debug!("Creating customer: {}", customer.email);
        let customer = self.repo.create(customer).await?;
        info!("Customer created: {}", customer.id);
        Ok(customer)
    }

    pub async fn get_customer(&self, id: &str) -> Result<Option<Customer>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_customer_by_email(&self, email: &str) -> Result<Option<Customer>, AppError> {
        self.repo.find_by_email(email).await
    }
}

pub struct AddressService {
    repo: AddressRepository,
}

impl AddressService {
    pub fn new(db: Database) -> Self {
        Self { repo: AddressRepository::new(db) }
    }

    pub async fn create_address(&self, address: Address) -> Result<Address, AppError> {
        debug!("Creating address: {}", address.name);
        let address = self.repo.create(address).await?;
        info!("Address created: {}", address.id);
        Ok(address)
    }

    pub async fn get_address(&self, id: &str) -> Result<Option<Address>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_addresses_by_customer(&self, customer_id: &str) -> Result<Vec<Address>, AppError> {
        self.repo.list_by_customer(customer_id).await
    }
}

pub struct PaymentService {
    repo: PaymentRepository,
}

impl PaymentService {
    pub fn new(db: Database) -> Self {
        Self { repo: PaymentRepository::new(db) }
    }

    pub async fn create_payment(&self, payment: Payment) -> Result<Payment, AppError> {
        debug!("Creating payment: {}", payment.id);
        let payment = self.repo.create(payment).await?;
        info!("Payment created: {}", payment.id);
        Ok(payment)
    }

    pub async fn get_payment(&self, id: &str) -> Result<Option<Payment>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_payments_by_order(&self, order_id: &str) -> Result<Vec<Payment>, AppError> {
        self.repo.find_by_order(order_id).await
    }
}

pub struct ShipmentService {
    repo: ShipmentRepository,
}

impl ShipmentService {
    pub fn new(db: Database) -> Self {
        Self { repo: ShipmentRepository::new(db) }
    }

    pub async fn create_shipment(&self, shipment: Shipment) -> Result<Shipment, AppError> {
        debug!("Creating shipment: {}", shipment.id);
        let shipment = self.repo.create(shipment).await?;
        info!("Shipment created: {}", shipment.id);
        Ok(shipment)
    }

    pub async fn get_shipment(&self, id: &str) -> Result<Option<Shipment>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list_shipments_by_order(&self, order_id: &str) -> Result<Vec<Shipment>, AppError> {
        self.repo.find_by_order(order_id).await
    }
}

pub struct PromotionService {
    repo: PromotionRepository,
}

impl PromotionService {
    pub fn new(db: Database) -> Self {
        Self { repo: PromotionRepository::new(db) }
    }

    pub async fn create_promotion(&self, promotion: Promotion) -> Result<Promotion, AppError> {
        debug!("Creating promotion: {}", promotion.name);
        let promotion = self.repo.create(promotion).await?;
        info!("Promotion created: {}", promotion.id);
        Ok(promotion)
    }

    pub async fn get_promotion(&self, id: &str) -> Result<Option<Promotion>, AppError> {
        self.repo.find_by_id(id).await
    }

    pub async fn get_promotion_by_code(&self, code: &str) -> Result<Option<Promotion>, AppError> {
        self.repo.find_by_code(code).await
    }

    pub async fn list_promotions(&self, page: u64, per_page: u64) -> Result<Vec<Promotion>, AppError> {
        self.repo.list(page, per_page).await
    }
}

pub struct CouponService {
    repo: CouponRepository,
}

impl CouponService {
    pub fn new(db: Database) -> Self {
        Self { repo: CouponRepository::new(db) }
    }

    pub async fn create_coupon(&self, coupon: Coupon) -> Result<Coupon, AppError> {
        debug!("Creating coupon: {}", coupon.code);
        let coupon = self.repo.create(coupon).await?;
        info!("Coupon created: {}", coupon.id);
        Ok(coupon)
    }

    pub async fn get_coupon_by_code(&self, code: &str) -> Result<Option<Coupon>, AppError> {
        self.repo.find_by_code(code).await
    }
}

pub struct InventoryService {
    repo: InventoryRepository,
}

impl InventoryService {
    pub fn new(db: Database) -> Self {
        Self { repo: InventoryRepository::new(db) }
    }

    pub async fn create_inventory_item(&self, item: InventoryItem) -> Result<InventoryItem, AppError> {
        debug!("Creating inventory item: {:?}", item.sku);
        let item = self.repo.create(item).await?;
        info!("Inventory item created: {}", item.id);
        Ok(item)
    }

    pub async fn get_inventory_by_product(&self, product_id: &str) -> Result<Option<InventoryItem>, AppError> {
        self.repo.find_by_product(product_id).await
    }
}

pub struct PriceService {
    repo: PriceRepository,
}

impl PriceService {
    pub fn new(db: Database) -> Self {
        Self { repo: PriceRepository::new(db) }
    }

    pub async fn create_price(&self, price: Price) -> Result<Price, AppError> {
        debug!("Creating price: {}", price.id);
        let price = self.repo.create(price).await?;
        info!("Price created: {}", price.id);
        Ok(price)
    }

    pub async fn list_prices_by_product(&self, product_id: &str) -> Result<Vec<Price>, AppError> {
        self.repo.find_by_product(product_id).await
    }
}
