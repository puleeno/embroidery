use embroidery_core::app::App;
use embroidery_core::error::AppError;
use embroidery_core::hooks::FilterRegistry;
use embroidery_cms::services::*;
use embroidery_db::connection::Database;
use embroidery_lua::{LuaDispatcher, ThemeEngine};
use crate::context_store::FileContextStore;
use actix_web::{web, App as ActixApp, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{info, warn};

#[derive(Clone)]
pub struct AppState {
    pub post_service: Arc<PostService>,
    pub page_service: Arc<PageService>,
    pub user_service: Arc<UserService>,
    pub media_service: Arc<MediaService>,
    pub category_service: Arc<CategoryService>,
    pub tag_service: Arc<TagService>,
    pub comment_service: Arc<CommentService>,
    pub setting_service: Arc<SettingService>,
    pub product_service: Arc<ProductService>,
    pub variant_service: Arc<VariantService>,
    pub order_service: Arc<OrderService>,
    pub line_item_service: Arc<LineItemService>,
    pub cart_service: Arc<CartService>,
    pub cart_item_service: Arc<CartItemService>,
    pub customer_service: Arc<CustomerService>,
    pub address_service: Arc<AddressService>,
    pub payment_service: Arc<PaymentService>,
    pub shipment_service: Arc<ShipmentService>,
    pub promotion_service: Arc<PromotionService>,
    pub coupon_service: Arc<CouponService>,
    pub inventory_service: Arc<InventoryService>,
    pub price_service: Arc<PriceService>,
    pub theme_engine: Arc<ThemeEngine>,
    pub document_root: PathBuf,
    pub lua_dispatcher: Option<LuaDispatcher>,
    pub context_store: Arc<FileContextStore>,
    pub active_theme: String,
    pub dashboard_registry: Arc<crate::dashboard_registry::DashboardRegistry>,
    pub filters: Arc<FilterRegistry>,
    pub app: Arc<App>,
    pub ai_provider: Arc<dyn crate::ai::AiProvider>,
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err<U>(msg: String) -> ApiResponse<U> {
        ApiResponse {
            success: false,
            data: None,
            error: Some(msg),
        }
    }
}

#[derive(Clone)]
pub struct Router {
    app: Arc<App>,
    #[allow(dead_code)]
    db: Database,
    post_service: Arc<PostService>,
    page_service: Arc<PageService>,
    user_service: Arc<UserService>,
    media_service: Arc<MediaService>,
    category_service: Arc<CategoryService>,
    tag_service: Arc<TagService>,
    comment_service: Arc<CommentService>,
    setting_service: Arc<SettingService>,
    product_service: Arc<ProductService>,
    variant_service: Arc<VariantService>,
    order_service: Arc<OrderService>,
    line_item_service: Arc<LineItemService>,
    cart_service: Arc<CartService>,
    cart_item_service: Arc<CartItemService>,
    customer_service: Arc<CustomerService>,
    address_service: Arc<AddressService>,
    payment_service: Arc<PaymentService>,
    shipment_service: Arc<ShipmentService>,
    promotion_service: Arc<PromotionService>,
    coupon_service: Arc<CouponService>,
    inventory_service: Arc<InventoryService>,
    price_service: Arc<PriceService>,
    theme_engine: Arc<ThemeEngine>,
    document_root: PathBuf,
    lua_dispatcher: Option<LuaDispatcher>,
    context_store: Arc<FileContextStore>,
    active_theme: String,
    dashboard_registry: Arc<crate::dashboard_registry::DashboardRegistry>,
    filters: Arc<FilterRegistry>,
    ai_provider: Arc<dyn crate::ai::AiProvider>,
}

impl Router {
    pub fn new(app: Arc<App>, db: Database) -> Self {
        let post_service = Arc::new(PostService::new(db.clone()));
        let page_service = Arc::new(PageService::new(db.clone()));
        let user_service = Arc::new(UserService::new(db.clone()));
        let media_service = Arc::new(MediaService::new(db.clone()));
        let category_service = Arc::new(CategoryService::new(db.clone()));
        let tag_service = Arc::new(TagService::new(db.clone()));
        let comment_service = Arc::new(CommentService::new(db.clone()));
        let setting_service = Arc::new(SettingService::new(db.clone()));
        let product_service = Arc::new(ProductService::new(db.clone()));
        let variant_service = Arc::new(VariantService::new(db.clone()));
        let order_service = Arc::new(OrderService::new(db.clone()));
        let line_item_service = Arc::new(LineItemService::new(db.clone()));
        let cart_service = Arc::new(CartService::new(db.clone()));
        let cart_item_service = Arc::new(CartItemService::new(db.clone()));
        let customer_service = Arc::new(CustomerService::new(db.clone()));
        let address_service = Arc::new(AddressService::new(db.clone()));
        let payment_service = Arc::new(PaymentService::new(db.clone()));
        let shipment_service = Arc::new(ShipmentService::new(db.clone()));
        let promotion_service = Arc::new(PromotionService::new(db.clone()));
        let coupon_service = Arc::new(CouponService::new(db.clone()));
        let inventory_service = Arc::new(InventoryService::new(db.clone()));
        let price_service = Arc::new(PriceService::new(db.clone()));

        let cfg = app.config();
        let theme_engine = Arc::new(ThemeEngine::new(
            cfg.themes_dir.clone(),
            cfg.active_theme.clone(),
            cfg.lua_modules_dir.clone(),
        ));
        let document_root = cfg.document_root.clone();
        let context_store = Arc::new(FileContextStore::new(
            cfg.themes_dir.clone(),
            cfg.storage_dir.clone(),
            cfg.active_theme.clone(),
        ));
        let active_theme = cfg.active_theme.clone();
        let dashboard_registry = Arc::new(crate::dashboard_registry::DashboardRegistry::load(
            cfg.lua_modules_dir.clone(),
        ));

        Self {
            app,
            db,
            post_service,
            page_service,
            user_service,
            media_service,
            category_service,
            tag_service,
            comment_service,
            setting_service,
            product_service,
            variant_service,
            order_service,
            line_item_service,
            cart_service,
            cart_item_service,
            customer_service,
            address_service,
            payment_service,
            shipment_service,
            promotion_service,
            coupon_service,
            inventory_service,
            price_service,
            theme_engine,
            document_root,
            lua_dispatcher: None,
            context_store,
            active_theme,
            dashboard_registry,
            filters: Arc::new(FilterRegistry::new()),
            ai_provider: Arc::new(crate::ai::EchoAiProvider),
        }
    }

    pub fn with_lua_dispatcher(mut self, dispatcher: LuaDispatcher) -> Self {
        self.lua_dispatcher = Some(dispatcher);
        self
    }

    pub fn with_filters(mut self, filters: Arc<FilterRegistry>) -> Self {
        self.filters = filters;
        self
    }

    pub fn state(&self) -> AppState {
        AppState {
            post_service: self.post_service.clone(),
            page_service: self.page_service.clone(),
            user_service: self.user_service.clone(),
            media_service: self.media_service.clone(),
            category_service: self.category_service.clone(),
            tag_service: self.tag_service.clone(),
            comment_service: self.comment_service.clone(),
            setting_service: self.setting_service.clone(),
            product_service: self.product_service.clone(),
            variant_service: self.variant_service.clone(),
            order_service: self.order_service.clone(),
            line_item_service: self.line_item_service.clone(),
            cart_service: self.cart_service.clone(),
            cart_item_service: self.cart_item_service.clone(),
            customer_service: self.customer_service.clone(),
            address_service: self.address_service.clone(),
            payment_service: self.payment_service.clone(),
            shipment_service: self.shipment_service.clone(),
            promotion_service: self.promotion_service.clone(),
            coupon_service: self.coupon_service.clone(),
            inventory_service: self.inventory_service.clone(),
            price_service: self.price_service.clone(),
            theme_engine: self.theme_engine.clone(),
            document_root: self.document_root.clone(),
            lua_dispatcher: self.lua_dispatcher.clone(),
            context_store: self.context_store.clone(),
            active_theme: self.active_theme.clone(),
            dashboard_registry: self.dashboard_registry.clone(),
            filters: self.filters.clone(),
            app: self.app.clone(),
            ai_provider: self.ai_provider.clone(),
        }
    }

    pub async fn run(self) -> Result<(), AppError> {
        let host = self.app.config().host.clone();
        let port = self.app.config().port;
        let paseto_auth = Arc::new(crate::auth::PasetoAuth::new_from_env());
        let uploads_dir = crate::editor_store::uploads_dir(&self.document_root);
        let _ = std::fs::create_dir_all(&uploads_dir);
        info!("Starting HTTP server on {}:{}", host, port);

        HttpServer::new(move || {
            let state = self.state();
            let mw_state = state.clone();
            ActixApp::new()
                .wrap(crate::middleware::logger_middleware())
                .wrap(actix_web::middleware::from_fn(move |req, next| {
                    let mw_state = mw_state.clone();
                    async move {
                        crate::document_filters::response_headers_middleware(
                            req, next, mw_state,
                        )
                        .await
                    }
                }))
                .app_data(web::Data::new(state))
                .app_data(web::Data::new(paseto_auth.clone()))
                .route("/", web::get().to(render_home))
                .route("/editor", web::get().to(render_editor))
                .route("/editor/{context_id}", web::get().to(render_editor))
                .route("/dashboard", web::get().to(crate::dashboard::render_dashboard))
                .route("/dashboard/{tail:.*}", web::get().to(crate::dashboard::render_dashboard))
                .route("/api/auth/login", web::post().to(crate::auth::login))
                .route("/api/auth/roles", web::get().to(crate::auth::roles))
                .route("/api/auth/me", web::get().to(crate::auth::me))
                .route("/health", web::get().to(health))
                .route("/api/ai/health", web::get().to(crate::ai::ai_health))
                .route("/api/ai/chat", web::post().to(crate::ai::ai_chat))
                .route("/api/ai/tools", web::get().to(crate::ai::ai_tools))
                .route("/api/content/collections", web::get().to(crate::ai::content_collections))
                .route("/api/config", web::get().to(api_config))
                // Editor (page builder) API: raw JSON shapes backed by data/store.json.
                .route("/api/pages", web::get().to(crate::editor_store::list_pages))
                .route("/api/pages", web::post().to(crate::editor_store::create_page))
                .route("/api/pages/{id}", web::get().to(crate::editor_store::get_page))
                .route("/api/pages/{id}", web::put().to(crate::editor_store::update_page))
                .route("/api/pages/{id}", web::delete().to(crate::editor_store::delete_page))
                .route(
                    "/api/pages/{id}/revisions",
                    web::get().to(crate::editor_store::list_revisions),
                )
                .route(
                    "/api/pages/{id}/revisions/{rev_id}/restore",
                    web::post().to(crate::editor_store::restore_revision),
                )
                .route("/api/templates", web::get().to(crate::editor_store::list_templates))
                .route("/api/templates", web::post().to(crate::editor_store::create_template))
                .route(
                    "/api/templates/import",
                    web::post().to(crate::editor_store::import_template),
                )
                .route(
                    "/api/templates/{id}",
                    web::delete().to(crate::editor_store::delete_template),
                )
                .route("/api/schemes", web::get().to(crate::editor_store::get_schemes))
                .route("/api/schemes", web::put().to(crate::editor_store::put_schemes))
                .route("/api/site-chrome", web::get().to(crate::editor_store::get_site_chrome))
                .route("/api/site-chrome", web::put().to(crate::editor_store::put_site_chrome))
                .route("/api/media", web::get().to(crate::editor_store::list_media))
                .route("/api/media", web::post().to(crate::editor_store::upload_media))
                .route("/api/media/{id}", web::delete().to(crate::editor_store::delete_media))
                .route("/api/media/{id}", web::put().to(crate::editor_store::update_media))
                .route("/api/shapes/{name}", web::get().to(crate::editor_store::get_shape))
                .route("/preview/{id}", web::get().to(crate::editor_store::render_preview))
                .route("/api/v1/posts", web::get().to(list_posts))
                .route("/api/v1/posts", web::post().to(create_post))
                .route("/api/v1/posts/{id}", web::get().to(get_post))
                .route("/api/v1/posts/{id}", web::put().to(update_post))
                .route("/api/v1/posts/{id}", web::delete().to(delete_post))
                .route("/api/v1/pages", web::get().to(list_pages))
                .route("/api/v1/pages", web::post().to(create_page))
                .route("/api/v1/pages/{id}", web::get().to(get_page))
                .route("/api/v1/pages/{id}", web::put().to(update_page))
                .route("/api/v1/pages/{id}", web::delete().to(delete_page))
                .route("/api/v1/pages/slug/{slug}", web::get().to(get_page_by_slug))
                .route("/api/v1/users", web::get().to(list_users))
                .route("/api/v1/users", web::post().to(create_user))
                .route("/api/v1/users/{id}", web::get().to(get_user))
                .route("/api/v1/users/{id}", web::put().to(update_user))
                .route("/api/v1/users/{id}", web::delete().to(delete_user))
                .route("/api/v1/media", web::get().to(list_media))
  .route("/api/v1/media", web::post().to(create_media))
  .route("/api/v1/media/upload", web::post().to(upload_media))
  .route("/api/v1/media/{id}", web::get().to(get_media))
                .route("/api/v1/media/{id}", web::delete().to(delete_media))
                .route("/api/v1/categories", web::get().to(list_categories))
                .route("/api/v1/categories", web::post().to(create_category))
                .route("/api/v1/categories/{id}", web::get().to(get_category))
                .route("/api/v1/tags", web::get().to(list_tags))
                .route("/api/v1/tags", web::post().to(create_tag))
                .route("/api/v1/tags/{id}", web::get().to(get_tag))
                .route("/api/v1/comments", web::get().to(list_comments))
                .route("/api/v1/comments", web::post().to(create_comment))
                .route("/api/v1/comments/{id}", web::get().to(get_comment))
  .route("/api/v1/products", web::get().to(list_products))
  .route("/api/v1/products", web::post().to(create_product))
  .route("/api/v1/products/{id}", web::get().to(get_product))
  .route("/api/v1/orders", web::get().to(list_orders))
  .route("/api/v1/orders", web::post().to(create_order))
  .route("/api/v1/orders/{id}", web::get().to(get_order))
  .route("/api/v1/carts", web::post().to(create_cart))
  .route("/api/v1/carts/{id}", web::get().to(get_cart))
  .route("/api/v1/customers", web::post().to(create_customer))
  .route("/api/v1/customers/{id}", web::get().to(get_customer))
                .route("/api/extensions/summary", web::get().to(api_extensions_summary))
                .route("/api/extensions/dispatch", web::post().to(api_extensions_dispatch))
                .route("/api/extensions/eval", web::post().to(api_extensions_eval))
                .route("/api/extensions/reload", web::post().to(api_extensions_reload))
                .route("/api/extensions/oop", web::get().to(api_extensions_oop))
                .route("/api/dashboard/registry", web::get().to(crate::dashboard::api_dashboard_registry))
                .route("/api/dashboard/refresh", web::post().to(crate::dashboard::api_dashboard_refresh))
                .route(
                    "/api/dashboard/modules/{module}/asset/{file}",
                    web::get().to(crate::dashboard::api_dashboard_asset),
                )
                .route("/api/extensions/hooks/{name}", web::post().to(api_extensions_run_hook))
                .route("/api/contexts/{context_id}", web::get().to(get_context))
                .route("/api/contexts/{context_id}", web::put().to(put_context))
                .route("/api/contexts/{context_id}/reset", web::post().to(reset_context))
                .service(actix_files::Files::new("/uploads", uploads_dir.clone()))
                .service(actix_files::Files::new("/assets", "assets"))
                .service(actix_files::Files::new("/themes", self.app.config().themes_dir.clone()))
                .service(actix_files::Files::new("/themes", self.app.config().themes_dir.clone()))
                .service(actix_files::Files::new("/", self.document_root.clone()).index_file("index.html"))
        })
        .bind((host, port))?
        .run()
        .await
        .map_err(|e| AppError::internal(format!("Server error: {}", e)))
    }
}

async fn render_home(state: web::Data<AppState>) -> impl Responder {
    let resolved = match state.context_store.resolve(Some(&state.active_theme), "home") {
        Ok(v) => v,
        Err(e) => return HttpResponse::BadRequest().body(format!("Context error: {}", e)),
    };
    let mut ctx = resolved.merged;
    if ctx.get("title").and_then(|v| v.as_str()).unwrap_or("").trim().is_empty() {
        ctx["title"] = serde_json::Value::String("Embroidery Storefront".to_string());
    }
    if !ctx.get("elements").map(|v| v.is_array()).unwrap_or(false) {
        ctx["elements"] = serde_json::json!([]);
    }
    if !ctx.get("settings").map(|v| v.is_object()).unwrap_or(false) {
        ctx["settings"] = serde_json::json!({});
    }
    ctx["document_root"] = serde_json::Value::String(state.document_root.to_string_lossy().to_string());
    ctx["context_id"] = serde_json::Value::String("home".to_string());
    ctx["theme"] = serde_json::Value::String(state.active_theme.clone());
    ctx["context_sources"] = serde_json::json!({
        "default_exists": resolved.default_exists,
        "override_exists": resolved.override_exists,
    });
    match state.theme_engine.render("index", &ctx) {
        Ok(html) => {
            let hook_ctx = embroidery_core::hooks::HookContext {
                path: "/".to_string(),
                method: "GET".to_string(),
                content_type: Some("text/html".to_string()),
                status: Some(200),
            };
            let html =
                crate::document_filters::apply_document_filters(&state, html, &hook_ctx).await;
            HttpResponse::Ok()
                .content_type("text/html; charset=utf-8")
                .body(html)
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("SSR Error: {}", e)),
    }
}

async fn render_editor(state: web::Data<AppState>) -> impl Responder {
    let editor_path = state.document_root.join("index.html");
    match std::fs::read_to_string(&editor_path) {
        Ok(html) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(html),
        Err(_) => HttpResponse::NotFound().body("Editor index.html not found in document_root"),
    }
}

async fn api_config(state: web::Data<AppState>) -> impl Responder {
    // The editor expects the raw config payload (no ApiResponse envelope).
    web::Json(crate::editor_config::build_config(&state.document_root))
}

async fn health() -> impl Responder {
    web::Json(ApiResponse::ok(serde_json::json!({"status": "ok"})))
}

#[derive(Deserialize)]
struct ContextQuery {
    theme: Option<String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct ListQuery {
    page: Option<u64>,
    per_page: Option<u64>,
    source: Option<String>,
    q: Option<String>,
    sort: Option<String>,
}

async fn get_context(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ContextQuery>,
) -> HttpResponse {
    let context_id = path.into_inner();
    let theme = query.theme.as_deref();
    match state.context_store.resolve(theme, &context_id) {
        Ok(resolved) => {
            // The editor reads the context payload itself (no ApiResponse envelope).
            let payload = if !resolved.default_exists && !resolved.override_exists {
                crate::editor_store::find_page(&state.document_root, &resolved.context_id)
                    .unwrap_or(resolved.merged)
            } else {
                resolved.merged
            };
            HttpResponse::Ok().json(payload)
        }
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() })),
    }
}

async fn put_context(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ContextQuery>,
    body: web::Json<serde_json::Value>,
) -> HttpResponse {
    let context_id = path.into_inner();
    let theme = query.theme.as_deref();
    if let Err(e) = state
        .context_store
        .save_override(theme, &context_id, body.into_inner())
    {
        return HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() }));
    }
    match state.context_store.resolve(theme, &context_id) {
        Ok(resolved) => HttpResponse::Ok().json(resolved.merged),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() })),
    }
}

async fn reset_context(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<ContextQuery>,
) -> HttpResponse {
    let context_id = path.into_inner();
    let theme = query.theme.as_deref();
    if let Err(e) = state.context_store.delete_override(theme, &context_id) {
        return HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() }));
    }
    match state.context_store.resolve(theme, &context_id) {
        Ok(resolved) => HttpResponse::Ok().json(resolved.merged),
        Err(e) => HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() })),
    }
}

#[derive(Deserialize)]
struct ExtensionDispatchBody {
    kind: String,
    provider_id: String,
    action: String,
    #[serde(default)]
    payload: serde_json::Value,
}

async fn api_extensions_summary(state: web::Data<AppState>) -> impl Responder {
    let Some(dispatcher) = &state.lua_dispatcher else {
        return HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "success": false,
            "data": null,
            "error": "Lua dispatcher is not configured"
        }));
    };
    match dispatcher.summary().await {
        Ok(summary) => HttpResponse::Ok().json(ApiResponse::ok(summary)),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "success": false,
            "data": null,
            "error": e.to_string()
        })),
    }
}

async fn api_extensions_dispatch(
    state: web::Data<AppState>,
    body: web::Json<ExtensionDispatchBody>,
) -> impl Responder {
    let Some(dispatcher) = &state.lua_dispatcher else {
        return HttpResponse::ServiceUnavailable().json(serde_json::json!({
            "success": false,
            "data": null,
            "error": "Lua dispatcher is not configured"
        }));
    };
    let req = embroidery_lua::DispatchRequest {
        kind: body.kind.clone(),
        provider_id: body.provider_id.clone(),
        action: body.action.clone(),
        payload: body.payload.clone(),
    };
    match dispatcher.dispatch(req).await {
        Ok(resp) => HttpResponse::Ok().json(ApiResponse::ok(resp)),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "success": false,
            "data": null,
            "error": e.to_string()
        })),
    }
}

#[derive(Deserialize)]
struct ExtensionEvalBody {
    code: String,
    #[serde(default = "default_script_name")]
    name: String,
}

fn default_script_name() -> String {
    "dynamic.lua".into()
}

#[derive(Deserialize)]
struct ExtensionHookBody {
    #[serde(default)]
    payload: serde_json::Value,
    #[serde(default)]
    filter: bool,
}

fn dispatcher_unavailable() -> HttpResponse {
    HttpResponse::ServiceUnavailable().json(serde_json::json!({
        "success": false,
        "data": null,
        "error": "Lua dispatcher is not configured"
    }))
}

fn dispatcher_error(e: impl std::fmt::Display) -> HttpResponse {
    HttpResponse::InternalServerError().json(serde_json::json!({
        "success": false,
        "data": null,
        "error": e.to_string()
    }))
}

async fn api_extensions_eval(
    state: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    body: web::Json<ExtensionEvalBody>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "system:manage") {
        return resp;
    }
    let Some(dispatcher) = &state.lua_dispatcher else {
        return dispatcher_unavailable();
    };
    match dispatcher
        .eval(embroidery_lua::EvalRequest {
            code: body.code.clone(),
            name: body.name.clone(),
        })
        .await
    {
        Ok(result) => HttpResponse::Ok().json(ApiResponse::ok(result)),
        Err(e) => dispatcher_error(e),
    }
}

async fn api_extensions_reload(
    state: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "system:manage") {
        return resp;
    }
    let Some(dispatcher) = &state.lua_dispatcher else {
        return dispatcher_unavailable();
    };
    match dispatcher.reload().await {
        Ok(result) => {
            // Keep dashboard module contributions in sync with Lua modules on disk.
            if let Err(e) = state.dashboard_registry.reload() {
                warn!("Dashboard registry reload failed: {}", e);
            }
            HttpResponse::Ok().json(ApiResponse::ok(result))
        }
        Err(e) => dispatcher_error(e),
    }
}

async fn api_extensions_oop(state: web::Data<AppState>) -> impl Responder {
    let Some(dispatcher) = &state.lua_dispatcher else {
        return dispatcher_unavailable();
    };
    match dispatcher.oop_summary().await {
        Ok(result) => HttpResponse::Ok().json(ApiResponse::ok(result)),
        Err(e) => dispatcher_error(e),
    }
}

async fn api_extensions_run_hook(
    state: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    name: web::Path<String>,
    body: web::Json<ExtensionHookBody>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "system:manage") {
        return resp;
    }
    let Some(dispatcher) = &state.lua_dispatcher else {
        return dispatcher_unavailable();
    };
    match dispatcher
        .run_hook(name.into_inner(), body.payload.clone(), body.filter)
        .await
    {
        Ok(result) => HttpResponse::Ok().json(ApiResponse::ok(result)),
        Err(e) => dispatcher_error(e),
    }
}

async fn list_posts(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.post_service.list_posts(page, per_page).await {
        Ok(posts) => web::Json(ApiResponse::ok(posts)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Post>>::err(e.to_string())),
    }
}

async fn create_post(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Post>,
) -> impl Responder {
    match svc.post_service.create_post(payload.into_inner()).await {
        Ok(post) => web::Json(ApiResponse::ok(post)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Post>::err(e.to_string())),
    }
}

async fn get_post(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.post_service.get_post(&id).await {
        Ok(Some(post)) => web::Json(ApiResponse::ok(post)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Post>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Post>::err(e.to_string())),
    }
}

async fn update_post(
    svc: web::Data<AppState>,
    id: web::Path<String>,
    payload: web::Json<embroidery_cms::models::Post>,
) -> impl Responder {
    match svc.post_service.update_post(&id, payload.into_inner()).await {
        Ok(post) => web::Json(ApiResponse::ok(post)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Post>::err(e.to_string())),
    }
}

async fn delete_post(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.post_service.delete_post(&id).await {
        Ok(()) => web::Json(ApiResponse::ok(())),
        Err(e) => web::Json(ApiResponse::<()>::err(e.to_string())),
    }
}

async fn list_pages(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.page_service.list_pages(page, per_page).await {
        Ok(pages) => web::Json(ApiResponse::ok(pages)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Page>>::err(e.to_string())),
    }
}

async fn create_page(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Page>,
) -> impl Responder {
    match svc.page_service.create_page(payload.into_inner()).await {
        Ok(page) => web::Json(ApiResponse::ok(page)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err(e.to_string())),
    }
}

async fn get_page(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.page_service.get_page(&id).await {
        Ok(Some(page)) => web::Json(ApiResponse::ok(page)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err(e.to_string())),
    }
}

async fn update_page(
    svc: web::Data<AppState>,
    id: web::Path<String>,
    payload: web::Json<embroidery_cms::models::Page>,
) -> impl Responder {
    match svc.page_service.update_page(&id, payload.into_inner()).await {
        Ok(page) => web::Json(ApiResponse::ok(page)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err(e.to_string())),
    }
}

async fn delete_page(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.page_service.delete_page(&id).await {
        Ok(()) => web::Json(ApiResponse::ok(())),
        Err(e) => web::Json(ApiResponse::<()>::err(e.to_string())),
    }
}

async fn get_page_by_slug(
    svc: web::Data<AppState>,
    slug: web::Path<String>,
) -> impl Responder {
    match svc.page_service.get_page_by_slug(&slug).await {
        Ok(Some(page)) => web::Json(ApiResponse::ok(page)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Page>::err(e.to_string())),
    }
}

async fn list_users(
    svc: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    query: web::Query<ListQuery>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "users:read") {
        return resp;
    }
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.user_service.list_users(page, per_page).await {
        Ok(users) => HttpResponse::Ok().json(ApiResponse::ok(users)),
        Err(e) => HttpResponse::Ok().json(ApiResponse::<Vec<embroidery_cms::models::User>>::err::<Vec<embroidery_cms::models::User>>(e.to_string())),
    }
}

async fn create_user(
    svc: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    payload: web::Json<embroidery_cms::models::User>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "users:manage") {
        return resp;
    }
    match svc.user_service.create_user(payload.into_inner()).await {
        Ok(user) => HttpResponse::Ok().json(ApiResponse::ok(user)),
        Err(e) => HttpResponse::Ok().json(ApiResponse::<embroidery_cms::models::User>::err::<embroidery_cms::models::User>(e.to_string())),
    }
}

async fn get_user(
    svc: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    id: web::Path<String>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "users:read") {
        return resp;
    }
    match svc.user_service.get_user(&id).await {
        Ok(Some(user)) => HttpResponse::Ok().json(ApiResponse::ok(user)),
        Ok(None) => HttpResponse::Ok().json(ApiResponse::<embroidery_cms::models::User>::err::<embroidery_cms::models::User>("Not found".into())),
        Err(e) => HttpResponse::Ok().json(ApiResponse::<embroidery_cms::models::User>::err::<embroidery_cms::models::User>(e.to_string())),
    }
}

async fn update_user(
    svc: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    id: web::Path<String>,
    payload: web::Json<embroidery_cms::models::User>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "users:manage") {
        return resp;
    }
    match svc.user_service.update_user(&id, payload.into_inner()).await {
        Ok(user) => HttpResponse::Ok().json(ApiResponse::ok(user)),
        Err(e) => HttpResponse::Ok().json(ApiResponse::<embroidery_cms::models::User>::err::<embroidery_cms::models::User>(e.to_string())),
    }
}

async fn delete_user(
    svc: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
    id: web::Path<String>,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "users:manage") {
        return resp;
    }
    match svc.user_service.delete_user(&id).await {
        Ok(()) => HttpResponse::Ok().json(ApiResponse::ok(())),
        Err(e) => HttpResponse::Ok().json(ApiResponse::<()>::err::<()>(e.to_string())),
    }
}

async fn list_media(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.media_service.list_media(page, per_page).await {
        Ok(media) => web::Json(ApiResponse::ok(media)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Media>>::err(e.to_string())),
    }
}

async fn create_media(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Media>,
) -> impl Responder {
    match svc.media_service.create_media(payload.into_inner()).await {
        Ok(m) => web::Json(ApiResponse::ok(m)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Media>::err(e.to_string())),
    }
}

#[derive(Deserialize)]
struct UploadMediaBody {
    filename: String,
    mime_type: String,
    data: String, // base64-encoded
}

async fn upload_media(
    svc: web::Data<AppState>,
    body: web::Json<UploadMediaBody>,
) -> impl Responder {
    use base64::Engine;
    let decoded = match base64::engine::general_purpose::STANDARD.decode(&body.data) {
        Ok(d) => d,
        Err(e) => return web::Json(ApiResponse::<embroidery_cms::models::Media>::err(format!("Invalid base64: {}", e))),
    };

    let uploads_dir = std::path::Path::new("uploads");
    let _ = std::fs::create_dir_all(uploads_dir);
    let file_path = uploads_dir.join(&body.filename);
    if let Err(e) = std::fs::write(&file_path, &decoded) {
        return web::Json(ApiResponse::<embroidery_cms::models::Media>::err(format!("Failed to write file: {}", e)));
    }

    let media = embroidery_cms::models::Media::new(
        body.filename.clone(),
        body.filename.clone(),
        body.mime_type.clone(),
        decoded.len() as i64,
        format!("/uploads/{}", body.filename),
        file_path.to_string_lossy().to_string(),
        None,
    );

    match svc.media_service.create_media(media).await {
        Ok(m) => web::Json(ApiResponse::ok(m)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Media>::err(e.to_string())),
    }
}

async fn get_media(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.media_service.get_media(&id).await {
        Ok(Some(m)) => web::Json(ApiResponse::ok(m)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Media>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Media>::err(e.to_string())),
    }
}

async fn delete_media(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.media_service.delete_media(&id).await {
        Ok(()) => web::Json(ApiResponse::ok(())),
        Err(e) => web::Json(ApiResponse::<()>::err(e.to_string())),
    }
}

async fn list_categories(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.category_service.list_categories(page, per_page).await {
        Ok(cats) => web::Json(ApiResponse::ok(cats)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Category>>::err(e.to_string())),
    }
}

async fn create_category(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Category>,
) -> impl Responder {
    match svc.category_service.create_category(payload.into_inner()).await {
        Ok(cat) => web::Json(ApiResponse::ok(cat)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Category>::err(e.to_string())),
    }
}

async fn get_category(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.category_service.get_category(&id).await {
        Ok(Some(cat)) => web::Json(ApiResponse::ok(cat)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Category>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Category>::err(e.to_string())),
    }
}

async fn list_tags(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.tag_service.list_tags(page, per_page).await {
        Ok(tags) => web::Json(ApiResponse::ok(tags)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Tag>>::err(e.to_string())),
    }
}

async fn create_tag(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Tag>,
) -> impl Responder {
    match svc.tag_service.create_tag(payload.into_inner()).await {
        Ok(tag) => web::Json(ApiResponse::ok(tag)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Tag>::err(e.to_string())),
    }
}

async fn get_tag(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.tag_service.get_tag(&id).await {
        Ok(Some(tag)) => web::Json(ApiResponse::ok(tag)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Tag>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Tag>::err(e.to_string())),
    }
}

async fn list_comments(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.comment_service.list_comments(page, per_page).await {
        Ok(comments) => web::Json(ApiResponse::ok(comments)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Comment>>::err(e.to_string())),
    }
}

async fn create_comment(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Comment>,
) -> impl Responder {
    match svc.comment_service.create_comment(payload.into_inner()).await {
        Ok(comment) => web::Json(ApiResponse::ok(comment)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Comment>::err(e.to_string())),
    }
}

async fn get_comment(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.comment_service.get_comment(&id).await {
        Ok(Some(comment)) => web::Json(ApiResponse::ok(comment)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Comment>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Comment>::err(e.to_string())),
    }
}

async fn get_setting(
    svc: web::Data<AppState>,
    key: web::Path<String>,
) -> impl Responder {
    match svc.setting_service.get(&key).await {
        Ok(Some(val)) => web::Json(ApiResponse::ok(val)),
        Ok(None) => web::Json(ApiResponse::<serde_json::Value>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<serde_json::Value>::err(e.to_string())),
    }
}

async fn set_setting(
    svc: web::Data<AppState>,
    key: web::Path<String>,
    payload: web::Json<serde_json::Value>,
) -> impl Responder {
    match svc.setting_service.set(&key, payload.into_inner()).await {
        Ok(()) => web::Json(ApiResponse::ok(())),
        Err(e) => web::Json(ApiResponse::<()>::err(e.to_string())),
    }
}

async fn list_products(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.product_service.list_products(page, per_page).await {
        Ok(products) => web::Json(ApiResponse::ok(products)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Product>>::err(e.to_string())),
    }
}

async fn create_product(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Product>,
) -> impl Responder {
    match svc.product_service.create_product(payload.into_inner()).await {
        Ok(product) => web::Json(ApiResponse::ok(product)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Product>::err(e.to_string())),
    }
}

async fn get_product(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.product_service.get_product(&id).await {
        Ok(Some(product)) => web::Json(ApiResponse::ok(product)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Product>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Product>::err(e.to_string())),
    }
}

async fn list_orders(
    svc: web::Data<AppState>,
    query: web::Query<ListQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    match svc.order_service.list_orders(page, per_page).await {
        Ok(orders) => web::Json(ApiResponse::ok(orders)),
        Err(e) => web::Json(ApiResponse::<Vec<embroidery_cms::models::Order>>::err(e.to_string())),
    }
}

async fn create_order(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Order>,
) -> impl Responder {
    match svc.order_service.create_order(payload.into_inner()).await {
        Ok(order) => web::Json(ApiResponse::ok(order)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Order>::err(e.to_string())),
    }
}

async fn get_order(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.order_service.get_order(&id).await {
        Ok(Some(order)) => web::Json(ApiResponse::ok(order)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Order>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Order>::err(e.to_string())),
    }
}

async fn create_cart(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Cart>,
) -> impl Responder {
    match svc.cart_service.create_cart(payload.into_inner()).await {
        Ok(cart) => web::Json(ApiResponse::ok(cart)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Cart>::err(e.to_string())),
    }
}

async fn get_cart(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.cart_service.get_cart(&id).await {
        Ok(Some(cart)) => web::Json(ApiResponse::ok(cart)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Cart>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Cart>::err(e.to_string())),
    }
}

async fn create_customer(
    svc: web::Data<AppState>,
    payload: web::Json<embroidery_cms::models::Customer>,
) -> impl Responder {
    match svc.customer_service.create_customer(payload.into_inner()).await {
        Ok(customer) => web::Json(ApiResponse::ok(customer)),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Customer>::err(e.to_string())),
    }
}

async fn get_customer(
    svc: web::Data<AppState>,
    id: web::Path<String>,
) -> impl Responder {
    match svc.customer_service.get_customer(&id).await {
        Ok(Some(customer)) => web::Json(ApiResponse::ok(customer)),
        Ok(None) => web::Json(ApiResponse::<embroidery_cms::models::Customer>::err("Not found".into())),
        Err(e) => web::Json(ApiResponse::<embroidery_cms::models::Customer>::err(e.to_string())),
    }
}
