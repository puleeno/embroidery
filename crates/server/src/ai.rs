//! AI-first base layer.
//!
//! Headless CMS stays the source of truth. AI providers are pluggable traits so
//! the core never depends on a specific LLM vendor.

use actix_web::{web, HttpResponse, Responder};
use async_trait::async_trait;
use embroidery_core::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::auth::AuthenticatedUser;
use crate::rbac;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiChatRequest {
    #[serde(default)]
    pub messages: Vec<AiMessage>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub tools: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiToolCall {
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiChatResponse {
    pub message: AiMessage,
    #[serde(default)]
    pub tool_calls: Vec<AiToolCall>,
    pub provider: String,
}

/// Pluggable LLM provider. Implement this for OpenAI, Anthropic, local models, etc.
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn id(&self) -> &str;
    async fn chat(&self, req: AiChatRequest) -> Result<AiChatResponse, AppError>;
}

/// Default provider that requires no external service. Useful for tests and dev.
pub struct EchoAiProvider;

#[async_trait]
impl AiProvider for EchoAiProvider {
    fn id(&self) -> &str {
        "echo"
    }

    async fn chat(&self, req: AiChatRequest) -> Result<AiChatResponse, AppError> {
        let last = req
            .messages
            .last()
            .map(|m| m.content.clone())
            .unwrap_or_default();
        Ok(AiChatResponse {
            message: AiMessage {
                role: "assistant".to_string(),
                content: format!("Echo: {}", last),
            },
            tool_calls: Vec::new(),
            provider: "echo".to_string(),
        })
    }
}

/// Static list of CMS capabilities exposed to AI agents. Expand as features grow.
pub fn available_tools() -> Value {
    json!([
        { "name": "list_posts", "description": "List posts", "endpoint": "GET /api/v1/posts" },
        { "name": "get_post", "description": "Get a post by id", "endpoint": "GET /api/v1/posts/{id}" },
        { "name": "create_post", "description": "Create a post", "endpoint": "POST /api/v1/posts" },
        { "name": "update_post", "description": "Update a post", "endpoint": "PUT /api/v1/posts/{id}" },
        { "name": "delete_post", "description": "Delete a post", "endpoint": "DELETE /api/v1/posts/{id}" },
        { "name": "list_pages", "description": "List pages", "endpoint": "GET /api/v1/pages" },
        { "name": "list_media", "description": "List media", "endpoint": "GET /api/v1/media" },
        { "name": "list_products", "description": "List products", "endpoint": "GET /api/v1/products" },
        { "name": "list_orders", "description": "List orders", "endpoint": "GET /api/v1/orders" },
        { "name": "content_collections", "description": "List content collections", "endpoint": "GET /api/content/collections" }
    ])
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

pub async fn ai_health() -> impl Responder {
    web::Json(crate::router::ApiResponse::ok(json!({
        "status": "ok",
        "provider": "echo"
    })))
}

pub async fn ai_chat(
    state: web::Data<crate::router::AppState>,
    user: AuthenticatedUser,
    body: web::Json<AiChatRequest>,
) -> HttpResponse {
    if let Err(resp) = rbac::require_permission(&user.0, "ai:use") {
        return resp;
    }
    let provider: Arc<dyn AiProvider> = state.ai_provider.clone();
    match provider.chat(body.into_inner()).await {
        Ok(resp) => HttpResponse::Ok().json(crate::router::ApiResponse::ok(resp)),
        Err(e) => HttpResponse::Ok().json(crate::router::ApiResponse::<AiChatResponse>::err::<
            AiChatResponse,
        >(e.to_string())),
    }
}

pub async fn ai_tools() -> impl Responder {
    web::Json(crate::router::ApiResponse::ok(available_tools()))
}

pub async fn content_collections(state: web::Data<crate::router::AppState>) -> impl Responder {
    // Discovery: expose registered post types when available, otherwise a static list.
    let collections = json!([
        "posts", "pages", "media", "users", "categories", "tags", "comments",
        "products", "orders", "carts", "customers"
    ]);
    let _ = state;
    web::Json(crate::router::ApiResponse::ok(collections))
}
