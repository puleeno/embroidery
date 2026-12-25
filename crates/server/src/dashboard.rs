use crate::dashboard_registry::DashboardRegistry;
use crate::router::{ApiResponse, AppState};
use actix_web::{web, HttpResponse, Responder};
use std::sync::Arc;

const DASHBOARD_INDEX_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/dashboard/index.html"
));

/// Serves the dashboard SPA shell. All `/dashboard/*` routes resolve to the
/// same shell; the SPA router owns the client-side routes.
pub async fn render_dashboard() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(DASHBOARD_INDEX_HTML)
}

/// `GET /api/dashboard/registry` — aggregated menus/screens/widgets registered
/// by modules through their manifests.
pub async fn api_dashboard_registry(state: web::Data<AppState>) -> impl Responder {
    HttpResponse::Ok().json(ApiResponse::ok(state.dashboard_registry.snapshot()))
}

/// `POST /api/dashboard/refresh` — rescan module manifests from disk.
pub async fn api_dashboard_refresh(
    state: web::Data<AppState>,
    user: crate::auth::AuthenticatedUser,
) -> impl Responder {
    if let Err(resp) = crate::rbac::require_permission(&user.0, "system:manage") {
        return resp;
    }
    match state.dashboard_registry.reload() {
        Ok(snapshot) => HttpResponse::Ok().json(ApiResponse::ok(snapshot)),
        Err(e) => HttpResponse::InternalServerError()
            .json(ApiResponse::<serde_json::Value>::err::<serde_json::Value>(e.to_string())),
    }
}

/// `GET /api/dashboard/modules/{module}/asset/{file}` — serves an allow-listed
/// module script for isolated execution inside the dashboard sandbox.
pub async fn api_dashboard_asset(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> impl Responder {
    let (module, file) = path.into_inner();
    match state.dashboard_registry.read_script(&module, &file) {
        Ok(code) => HttpResponse::Ok()
            .content_type("application/javascript; charset=utf-8")
            .insert_header(("Cache-Control", "no-cache"))
            .body(code),
        Err(e) => HttpResponse::NotFound()
            .json(ApiResponse::<serde_json::Value>::err::<serde_json::Value>(e.to_string())),
    }
}

/// Convenience for wiring the registry into app state.
pub type SharedDashboardRegistry = Arc<DashboardRegistry>;
