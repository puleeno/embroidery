//! Request/response filter integration for the HTTP layer.
//!
//! The filter registry is lazy: every hook point is skipped completely (no Lua
//! call, no allocation) when no module registered a filter for that point.
//! Document filters append HTML fragments into `<head>`, body start, body end
//! and footer scripts. The response middleware filters response headers.

use crate::router::AppState;
use actix_web::body::MessageBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::header::{HeaderName, HeaderValue, CONTENT_TYPE};
use actix_web::middleware::Next;
use embroidery_core::error::AppError;
use embroidery_core::hooks::{points, FilterRegistry, HookContext};
use serde_json::Value;
use tracing::warn;

const DOCUMENT_POINTS: [&str; 4] = [
    points::DOCUMENT_HEAD,
    points::DOCUMENT_BODY_START,
    points::DOCUMENT_BODY_END,
    points::DOCUMENT_FOOTER_SCRIPTS,
];

/// Applies a filter chain for one hook point.
///
/// Fast path: if the hook is not registered, returns `value` untouched.
pub async fn apply_filter(
    state: &AppState,
    hook: &str,
    value: Value,
    ctx: &HookContext,
) -> Result<Value, AppError> {
    if !state.filters.is_hooked(hook) {
        return Ok(value);
    }
    let dispatcher = state.lua_dispatcher.clone();
    state
        .filters
        .apply(state.app.as_ref(), hook, value, ctx, move |hook, value, ctx, ids| {
            let dispatcher = dispatcher.clone();
            async move {
                let Some(dispatcher) = dispatcher else {
                    return Ok(value);
                };
                let ctx_json = serde_json::to_value(&ctx)
                    .map_err(|e| AppError::internal(format!("serialize hook context: {}", e)))?;
                dispatcher.apply_filter(hook, value, ctx_json, ids).await
            }
        })
        .await
}

fn run_fragment<'a>(
    state: &'a AppState,
    point: &'static str,
    ctx: &'a HookContext,
) -> impl std::future::Future<Output = Result<Option<String>, AppError>> + 'a {
    async move {
        let result = apply_filter(state, point, Value::String(String::new()), ctx).await?;
        Ok(match result {
            Value::String(fragment) if !fragment.is_empty() => Some(fragment),
            _ => None,
        })
    }
}

/// Applies document fragment filters to SSR HTML.
///
/// Lazy: when no document point is registered, returns the original HTML with
/// no scanning or copying.
pub async fn apply_document_filters(
    state: &AppState,
    mut html: String,
    ctx: &HookContext,
) -> String {
    let filters: &FilterRegistry = &state.filters;
    if !DOCUMENT_POINTS.iter().any(|point| filters.is_hooked(point)) {
        return html;
    }

    if filters.is_hooked(points::DOCUMENT_HEAD) {
        match run_fragment(state, points::DOCUMENT_HEAD, ctx).await {
            Ok(Some(fragment)) => html = insert_before(&html, "</head>", &fragment),
            Ok(None) => {}
            Err(e) => warn!("Filter '{}' failed: {}", points::DOCUMENT_HEAD, e),
        }
    }
    if filters.is_hooked(points::DOCUMENT_BODY_START) {
        match run_fragment(state, points::DOCUMENT_BODY_START, ctx).await {
            Ok(Some(fragment)) => html = insert_after_body_open(&html, &fragment),
            Ok(None) => {}
            Err(e) => warn!("Filter '{}' failed: {}", points::DOCUMENT_BODY_START, e),
        }
    }
    if filters.is_hooked(points::DOCUMENT_BODY_END) {
        match run_fragment(state, points::DOCUMENT_BODY_END, ctx).await {
            Ok(Some(fragment)) => html = insert_before(&html, "</body>", &fragment),
            Ok(None) => {}
            Err(e) => warn!("Filter '{}' failed: {}", points::DOCUMENT_BODY_END, e),
        }
    }
    if filters.is_hooked(points::DOCUMENT_FOOTER_SCRIPTS) {
        match run_fragment(state, points::DOCUMENT_FOOTER_SCRIPTS, ctx).await {
            Ok(Some(fragment)) => html = insert_before(&html, "</body>", &fragment),
            Ok(None) => {}
            Err(e) => warn!("Filter '{}' failed: {}", points::DOCUMENT_FOOTER_SCRIPTS, e),
        }
    }
    html
}

fn insert_before(html: &str, marker: &str, fragment: &str) -> String {
    let Some(pos) = html.rfind(marker) else {
        return html.to_string();
    };
    let mut out = String::with_capacity(html.len() + fragment.len());
    out.push_str(&html[..pos]);
    out.push_str(fragment);
    out.push_str(&html[pos..]);
    out
}

fn insert_after_body_open(html: &str, fragment: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let Some(start) = lower.find("<body") else {
        return html.to_string();
    };
    let Some(rel_end) = html[start..].find('>') else {
        return html.to_string();
    };
    let pos = start + rel_end + 1;
    let mut out = String::with_capacity(html.len() + fragment.len());
    out.push_str(&html[..pos]);
    out.push_str(fragment);
    out.push_str(&html[pos..]);
    out
}

/// Applies the lazy `response.headers` filter chain to every HTTP response.
///
/// The filter receives a JSON object of current response headers and returns
/// the updated object. A `null` value removes a header.
pub async fn response_headers_middleware<B: MessageBody>(
    req: ServiceRequest,
    next: Next<B>,
    state: AppState,
) -> Result<ServiceResponse<B>, actix_web::Error> {
    let path = req.path().to_string();
    let method = req.method().as_str().to_string();
    let mut res = next.call(req).await?;

    if !state.filters.is_hooked(points::RESPONSE_HEADERS) {
        return Ok(res);
    }

    let mut ctx = HookContext::new(path, method);
    ctx.status = Some(res.status().as_u16());
    ctx.content_type = res
        .response()
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    let mut headers = serde_json::Map::new();
    for (name, value) in res.response().headers() {
        if let Ok(text) = value.to_str() {
            headers.insert(name.as_str().to_string(), Value::String(text.to_string()));
        }
    }

    match apply_filter(
        &state,
        points::RESPONSE_HEADERS,
        Value::Object(headers),
        &ctx,
    )
    .await
    {
        Ok(Value::Object(updated)) => {
            let headers = res.response_mut().headers_mut();
            for (name, value) in updated {
                let Ok(header_name) = HeaderName::from_bytes(name.as_bytes()) else {
                    continue;
                };
                match value {
                    Value::Null => {
                        headers.remove(&header_name);
                    }
                    Value::String(text) => {
                        if let Ok(header_value) = HeaderValue::from_str(&text) {
                            headers.insert(header_name, header_value);
                        }
                    }
                    other => {
                        if let Ok(header_value) = HeaderValue::from_str(&other.to_string()) {
                            headers.insert(header_name, header_value);
                        }
                    }
                }
            }
        }
        Ok(_) => {}
        Err(e) => warn!("Filter '{}' failed: {}", points::RESPONSE_HEADERS, e),
    }
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_fragments_at_document_markers() {
        let html = "<!DOCTYPE html><html><head><title>x</title></head><body class=\"a\"><main></main></body></html>";
        let head = insert_before(html, "</head>", "<meta name=\"x\">");
        assert!(head.contains("<meta name=\"x\"></head>"));
        let body_start = insert_after_body_open(html, "<div id=\"slot\"></div>");
        assert!(body_start.contains("<body class=\"a\"><div id=\"slot\"></div>"));
        let footer = insert_before(html, "</body>", "<script src=\"/x.js\"></script>");
        assert!(footer.contains("<script src=\"/x.js\"></script></body>"));
    }

    #[test]
    fn missing_marker_keeps_html_unchanged() {
        let html = "<html><body></body></html>";
        assert_eq!(insert_before(html, "</head>", "<meta>"), html);
        assert_eq!(insert_after_body_open("<div></div>", "<p>"), "<div></div>");
    }
}
