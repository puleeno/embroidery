//! Editor (page builder) API handlers backed by `data/store.json`.
//!
//! The editor client (`public/editor.js`) expects raw JSON payloads: arrays for
//! list endpoints, objects for resources, and `{ "error": "..." }` with a real
//! HTTP error status on failure. The original Node editor server used the same
//! contract, so these handlers follow it and persist to the same store file.

use crate::router::AppState;
use actix_web::{web, HttpResponse};
use base64::Engine;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

static STORE_LOCK: Mutex<()> = Mutex::new(());
static ID_SEQ: AtomicU64 = AtomicU64::new(0);

// ---------- Paths ----------

/// Project root next to the document root (`public` -> project folder).
pub fn project_root(document_root: &Path) -> PathBuf {
    match document_root.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

pub fn store_path(document_root: &Path) -> PathBuf {
    project_root(document_root)
        .join("data")
        .join("store.json")
}

pub fn uploads_dir(document_root: &Path) -> PathBuf {
    project_root(document_root).join("data").join("uploads")
}

fn shapes_dir(document_root: &Path) -> PathBuf {
    project_root(document_root).join("assets").join("shapes")
}

fn images_dir(document_root: &Path) -> PathBuf {
    project_root(document_root).join("assets").join("images")
}

// ---------- Small helpers ----------

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn uid(prefix: &str) -> String {
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = Utc::now().timestamp_nanos_opt().unwrap_or(0) as u64;
    format!("{}_{:x}{:x}", prefix, nanos, seq)
}

fn short_hex() -> String {
    let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = Utc::now().timestamp_subsec_nanos();
    let secs = Utc::now().timestamp() as u32;
    format!("{:08x}{:08x}", nanos, secs ^ seq as u32)
}

fn json_error(status: actix_web::http::StatusCode, message: &str) -> HttpResponse {
    HttpResponse::build(status).json(json!({ "error": message }))
}

fn bad_request(message: &str) -> HttpResponse {
    json_error(actix_web::http::StatusCode::BAD_REQUEST, message)
}

fn not_found(message: &str) -> HttpResponse {
    json_error(actix_web::http::StatusCode::NOT_FOUND, message)
}

fn truncate_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

fn catalog() -> &'static Value {
    static CATALOG: OnceLock<Value> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("editor_catalog.json")).unwrap_or_else(|_| json!({}))
    })
}

// ---------- Store access ----------

fn default_store() -> Value {
    json!({
        "version": 1,
        "savedAt": now_iso(),
        "pages": [],
        "revisions": [],
        "templates": [],
        "mediaItems": [],
        "globalSchemes": crate::editor_config::default_schemes(),
        "siteChrome": { "header": {}, "footer": {} }
    })
}

fn normalize_store(raw: Value) -> Value {
    let mut store = match raw {
        Value::Object(map) => map,
        _ => return default_store(),
    };
    for key in ["pages", "revisions", "templates", "mediaItems"] {
        if !store.get(key).map(Value::is_array).unwrap_or(false) {
            store.insert(key.to_string(), json!([]));
        }
    }
    if !store.get("globalSchemes").map(Value::is_object).unwrap_or(false) {
        store.insert(
            "globalSchemes".to_string(),
            crate::editor_config::default_schemes(),
        );
    }
    if !store.get("siteChrome").map(Value::is_object).unwrap_or(false) {
        store.insert("siteChrome".to_string(), json!({ "header": {}, "footer": {} }));
    }
    Value::Object(store)
}

fn read_store(path: &Path) -> Value {
    match std::fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(value) => normalize_store(value),
            Err(_) => default_store(),
        },
        Err(_) => default_store(),
    }
}

fn write_store(path: &Path, store: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create store dir {}: {}", parent.display(), e))?;
    }
    let json =
        serde_json::to_string_pretty(store).map_err(|e| format!("Store serialization: {}", e))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| format!("Failed to write {}: {}", tmp.display(), e))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| format!("Failed to replace {}: {}", path.display(), e))?;
    Ok(())
}

fn with_store_mut<T>(
    document_root: &Path,
    apply: impl FnOnce(&mut Value) -> Result<T, HttpResponse>,
) -> Result<T, HttpResponse> {
    let path = store_path(document_root);
    let _guard = STORE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = read_store(&path);
    let result = apply(&mut store)?;
    if let Some(obj) = store.as_object_mut() {
        obj.insert("savedAt".to_string(), Value::String(now_iso()));
        obj.insert("version".to_string(), json!(1));
    }
    write_store(&path, &store)
        .map_err(|e| json_error(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, &e))?;
    Ok(result)
}

// ---------- Pair-map helpers (`[[key, value], ...]`) ----------

fn pairs_get<'a>(store: &'a Value, key: &str, id: &str) -> Option<&'a Value> {
    store.get(key)?.as_array()?.iter().find_map(|pair| {
        let pair = pair.as_array()?;
        let k = pair.first()?.as_str()?;
        if k == id {
            pair.get(1)
        } else {
            None
        }
    })
}

fn pairs_values(store: &Value, key: &str) -> Vec<Value> {
    store
        .get(key)
        .and_then(Value::as_array)
        .map(|pairs| {
            pairs
                .iter()
                .filter_map(|pair| pair.as_array().and_then(|p| p.get(1)).cloned())
                .collect()
        })
        .unwrap_or_default()
}

fn pairs_set(store: &mut Value, key: &str, id: &str, value: Value) {
    let Some(obj) = store.as_object_mut() else {
        return;
    };
    let entry = obj
        .entry(key.to_string())
        .or_insert_with(|| Value::Array(vec![]));
    if !entry.is_array() {
        *entry = Value::Array(vec![]);
    }
    let Some(arr) = entry.as_array_mut() else {
        return;
    };
    let entry_json = json!([id, value]);
    if let Some(slot) = arr.iter_mut().find(|pair| {
        pair.as_array()
            .and_then(|p| p.first())
            .and_then(Value::as_str)
            == Some(id)
    }) {
        *slot = entry_json;
    } else {
        arr.push(entry_json);
    }
}

fn pairs_remove(store: &mut Value, key: &str, id: &str) -> Option<Value> {
    let arr = store.get_mut(key)?.as_array_mut()?;
    let index = arr.iter().position(|pair| {
        pair.as_array()
            .and_then(|p| p.first())
            .and_then(Value::as_str)
            == Some(id)
    })?;
    let removed = arr.remove(index);
    removed.as_array().and_then(|p| p.get(1)).cloned()
}

fn merge_object_field(parent: &mut Value, key: &str, incoming: &Map<String, Value>) {
    if !parent.get(key).map(Value::is_object).unwrap_or(false) {
        parent[key] = json!({});
    }
    if let Some(target) = parent[key].as_object_mut() {
        for (k, v) in incoming {
            target.insert(k.clone(), v.clone());
        }
    }
}

// ---------- Pages ----------

/// Public read used by the context lookup (raw store page, if any).
pub fn find_page(document_root: &Path, id: &str) -> Option<Value> {
    let store = read_store(&store_path(document_root));
    pairs_get(&store, "pages", id).cloned()
}

pub async fn list_pages(state: web::Data<AppState>) -> HttpResponse {
    let store = read_store(&store_path(&state.document_root));
    let list: Vec<Value> = pairs_values(&store, "pages")
        .into_iter()
        .map(|page| {
            json!({
                "id": page.get("id").cloned().unwrap_or(Value::Null),
                "title": page.get("title").cloned().unwrap_or(Value::Null),
                "status": page.get("status").cloned().unwrap_or(Value::Null),
                "updatedAt": page.get("updatedAt").cloned().unwrap_or(Value::Null),
                "sectionCount": page
                    .get("elements")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0)
            })
        })
        .collect();
    HttpResponse::Ok().json(list)
}

pub async fn create_page(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let raw_title = body
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Untitled Page")
        .trim();
    let title = if raw_title.is_empty() {
        "Untitled Page".to_string()
    } else {
        truncate_chars(raw_title, 120)
    };
    let id = uid("page");
    let timestamp = now_iso();
    let elements = body
        .get("elements")
        .and_then(Value::as_array)
        .cloned()
        .map(Value::Array)
        .unwrap_or_else(|| json!([]));
    let page = json!({
        "id": id,
        "title": title,
        "status": "draft",
        "settings": {
            "page_background": "#ffffff",
            "canvas_mode": true,
            "hide_title": false
        },
        "elements": elements,
        "updatedAt": timestamp,
        "createdAt": timestamp
    });
    let revision = json!({
        "id": uid("rev"),
        "label": "Created Page",
        "author": "Editor",
        "createdAt": timestamp,
        "status": "draft",
        "elements": elements
    });
    let result = with_store_mut(&state.document_root, |store| {
        pairs_set(store, "pages", &id, page.clone());
        pairs_set(store, "revisions", &id, json!([revision]));
        Ok(page.clone())
    });
    match result {
        Ok(created) => HttpResponse::Created().json(created),
        Err(response) => response,
    }
}

pub async fn get_page(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    let store = read_store(&store_path(&state.document_root));
    match pairs_get(&store, "pages", &id) {
        Some(page) => HttpResponse::Ok().json(page.clone()),
        None => not_found("Page not found"),
    }
}

pub async fn update_page(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<Value>,
) -> HttpResponse {
    let id = path.into_inner();
    let body = body.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let Some(mut page) = pairs_get(store, "pages", &id).cloned() else {
            return Err(not_found("Page not found"));
        };
        if let Some(title) = body.get("title").and_then(Value::as_str) {
            let title = title.trim();
            if !title.is_empty() {
                page["title"] = json!(truncate_chars(title, 120));
            }
        }
        if let Some(status) = body.get("status").and_then(Value::as_str) {
            if status == "publish" || status == "draft" {
                page["status"] = json!(status);
            }
        }
        if let Some(settings) = body.get("settings").and_then(Value::as_object) {
            merge_object_field(&mut page, "settings", settings);
        }
        if let Some(elements) = body.get("elements").and_then(Value::as_array) {
            page["elements"] = Value::Array(elements.clone());
        }
        let timestamp = now_iso();
        page["updatedAt"] = json!(timestamp);

        let create_revision = body
            .get("createRevision")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        if create_revision {
            let status = page
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("draft")
                .to_string();
            let label = if status == "publish" {
                "Published Update"
            } else {
                "Saved Draft"
            };
            let revision = json!({
                "id": uid("rev"),
                "label": label,
                "author": "Editor",
                "createdAt": timestamp,
                "status": status,
                "elements": page.get("elements").cloned().unwrap_or_else(|| json!([]))
            });
            let mut list = pairs_get(store, "revisions", &id)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            list.insert(0, revision);
            list.truncate(20);
            pairs_set(store, "revisions", &id, Value::Array(list));
        }

        pairs_set(store, "pages", &id, page.clone());
        Ok(page)
    });
    match result {
        Ok(updated) => HttpResponse::Ok().json(updated),
        Err(response) => response,
    }
}

pub async fn delete_page(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    if id == "home" {
        return bad_request("Cannot delete the primary page");
    }
    let result = with_store_mut(&state.document_root, |store| {
        if pairs_get(store, "pages", &id).is_none() {
            return Err(not_found("Page not found"));
        }
        pairs_remove(store, "pages", &id);
        pairs_remove(store, "revisions", &id);
        Ok(())
    });
    match result {
        Ok(()) => {
            let _ = state.context_store.delete_override(None, &id);
            HttpResponse::Ok().json(json!({ "deleted": true }))
        }
        Err(response) => response,
    }
}

pub async fn list_revisions(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    let store = read_store(&store_path(&state.document_root));
    if pairs_get(&store, "pages", &id).is_none() {
        return not_found("Page not found");
    }
    let list: Vec<Value> = pairs_get(&store, "revisions", &id)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|rev| {
            json!({
                "id": rev.get("id").cloned().unwrap_or(Value::Null),
                "label": rev.get("label").cloned().unwrap_or(Value::Null),
                "author": rev.get("author").cloned().unwrap_or(Value::Null),
                "createdAt": rev.get("createdAt").cloned().unwrap_or(Value::Null),
                "status": rev.get("status").cloned().unwrap_or(Value::Null),
                "sectionCount": rev
                    .get("elements")
                    .and_then(Value::as_array)
                    .map(Vec::len)
                    .unwrap_or(0)
            })
        })
        .collect();
    HttpResponse::Ok().json(list)
}

pub async fn restore_revision(
    state: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> HttpResponse {
    let (id, rev_id) = path.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let Some(mut page) = pairs_get(store, "pages", &id).cloned() else {
            return Err(not_found("Page not found"));
        };
        let revisions = pairs_get(store, "revisions", &id)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(revision) = revisions
            .iter()
            .find(|rev| rev.get("id").and_then(Value::as_str) == Some(rev_id.as_str()))
        else {
            return Err(not_found("Revision not found"));
        };
        page["elements"] = revision
            .get("elements")
            .cloned()
            .unwrap_or_else(|| json!([]));
        page["updatedAt"] = json!(now_iso());
        pairs_set(store, "pages", &id, page.clone());
        Ok(page)
    });
    match result {
        Ok(restored) => {
            // Keep the file-based context override in sync so reopening shows it.
            let _ = state
                .context_store
                .save_override(None, &id, restored.clone());
            HttpResponse::Ok().json(restored)
        }
        Err(response) => response,
    }
}

// ---------- Templates ----------

pub async fn list_templates(state: web::Data<AppState>) -> HttpResponse {
    let store = read_store(&store_path(&state.document_root));
    HttpResponse::Ok().json(pairs_values(&store, "templates"))
}

pub async fn create_template(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let title = truncate_chars(
        body.get("title").and_then(Value::as_str).unwrap_or("").trim(),
        120,
    );
    if title.is_empty() {
        return bad_request("Template title is required");
    }
    let id = uid("tpl");
    let template_type = match body.get("type").and_then(Value::as_str) {
        Some("section") | Some("block") => "section",
        _ => "page",
    };
    let description = body
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("Saved from Embroidery editor");
    let elements = body
        .get("elements")
        .and_then(Value::as_array)
        .cloned()
        .map(Value::Array)
        .unwrap_or_else(|| json!([]));
    let template = json!({
        "id": id,
        "title": title,
        "source": "local",
        "type": template_type,
        "author": "You",
        "favorite": false,
        "date": Utc::now().format("%Y-%m-%d").to_string(),
        "trendIndex": 50,
        "popularityIndex": 50,
        "description": truncate_chars(description, 200),
        "elements": elements
    });
    let result = with_store_mut(&state.document_root, |store| {
        pairs_set(store, "templates", &id, template.clone());
        Ok(template.clone())
    });
    match result {
        Ok(created) => HttpResponse::Created().json(created),
        Err(response) => response,
    }
}

pub async fn import_template(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let title = truncate_chars(
        body.get("title")
            .and_then(Value::as_str)
            .unwrap_or("Imported Template")
            .trim(),
        120,
    );
    let Some(elements) = body.get("elements").and_then(Value::as_array).cloned() else {
        return bad_request("Template JSON must include an elements array");
    };
    let id = uid("tpl");
    let template_type = if body.get("type").and_then(Value::as_str) == Some("section") {
        "section"
    } else {
        "page"
    };
    let template = json!({
        "id": id,
        "title": title,
        "source": "local",
        "type": template_type,
        "author": "Imported",
        "favorite": false,
        "date": Utc::now().format("%Y-%m-%d").to_string(),
        "trendIndex": 40,
        "popularityIndex": 40,
        "description": "Imported JSON template",
        "elements": Value::Array(elements)
    });
    let result = with_store_mut(&state.document_root, |store| {
        pairs_set(store, "templates", &id, template.clone());
        Ok(template.clone())
    });
    match result {
        Ok(created) => HttpResponse::Created().json(created),
        Err(response) => response,
    }
}

pub async fn delete_template(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let Some(template) = pairs_get(store, "templates", &id).cloned() else {
            return Err(not_found("Template not found"));
        };
        if template.get("source").and_then(Value::as_str) != Some("local") {
            return Err(bad_request("Predesigned templates cannot be deleted"));
        }
        pairs_remove(store, "templates", &id);
        Ok(())
    });
    match result {
        Ok(()) => HttpResponse::Ok().json(json!({ "deleted": true })),
        Err(response) => response,
    }
}

// ---------- Schemes & site chrome ----------

pub async fn get_schemes(state: web::Data<AppState>) -> HttpResponse {
    let store = read_store(&store_path(&state.document_root));
    let schemes = store
        .get("globalSchemes")
        .cloned()
        .unwrap_or_else(crate::editor_config::default_schemes);
    HttpResponse::Ok().json(schemes)
}

pub async fn put_schemes(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let mut schemes = store
            .get("globalSchemes")
            .cloned()
            .filter(Value::is_object)
            .unwrap_or_else(crate::editor_config::default_schemes);
        if let Some(colors) = body.get("colors").and_then(Value::as_object) {
            merge_object_field(&mut schemes, "colors", colors);
        }
        if let Some(typography) = body.get("typography").and_then(Value::as_object) {
            merge_object_field(&mut schemes, "typography", typography);
        }
        store["globalSchemes"] = schemes.clone();
        Ok(schemes)
    });
    match result {
        Ok(schemes) => HttpResponse::Ok().json(schemes),
        Err(response) => response,
    }
}

pub async fn get_site_chrome(state: web::Data<AppState>) -> HttpResponse {
    let store = read_store(&store_path(&state.document_root));
    let chrome = store
        .get("siteChrome")
        .cloned()
        .unwrap_or_else(|| json!({ "header": {}, "footer": {} }));
    HttpResponse::Ok().json(chrome)
}

pub async fn put_site_chrome(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        if !store.get("siteChrome").map(Value::is_object).unwrap_or(false) {
            store["siteChrome"] = json!({ "header": {}, "footer": {} });
        }
        if let Some(header) = body.get("header").filter(|v| v.is_object()) {
            store["siteChrome"]["header"] = header.clone();
        }
        if let Some(footer) = body.get("footer").filter(|v| v.is_object()) {
            store["siteChrome"]["footer"] = footer.clone();
        }
        Ok(store["siteChrome"].clone())
    });
    match result {
        Ok(chrome) => HttpResponse::Ok().json(chrome),
        Err(response) => response,
    }
}

// ---------- Media ----------

#[derive(Deserialize)]
pub struct MediaQuery {
    source: Option<String>,
    q: Option<String>,
    sort: Option<String>,
}

fn builtin_media(document_root: &Path) -> Vec<Value> {
    let Ok(entries) = std::fs::read_dir(images_dir(document_root)) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let ext = Path::new(&name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => continue,
        };
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let created_at = meta
            .modified()
            .map(|t| DateTime::<Utc>::from(t).to_rfc3339_opts(SecondsFormat::Millis, true))
            .unwrap_or_else(|_| now_iso());
        let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&name);
        let alt: String = stem
            .chars()
            .map(|c| if c == '-' || c == '_' { ' ' } else { c })
            .collect();
        items.push(json!({
            "id": format!("builtin_{}", name),
            "name": name,
            "url": format!("/assets/images/{}", name),
            "mime": mime,
            "size": meta.len(),
            "source": "builtin",
            "alt": alt,
            "createdAt": created_at
        }));
    }
    items
}

pub async fn list_media(state: web::Data<AppState>, query: web::Query<MediaQuery>) -> HttpResponse {
    let store = read_store(&store_path(&state.document_root));
    let mut items: Vec<Value> = pairs_values(&store, "mediaItems")
        .into_iter()
        .filter(|item| item.get("url").and_then(Value::as_str).is_some())
        .collect();
    items.extend(builtin_media(&state.document_root));

    let source_filter = query
        .source
        .clone()
        .unwrap_or_else(|| "all".into())
        .to_lowercase();
    if source_filter == "upload" || source_filter == "builtin" {
        items.retain(|item| {
            item.get("source").and_then(Value::as_str) == Some(source_filter.as_str())
        });
    }
    let search = query.q.clone().unwrap_or_default().trim().to_lowercase();
    if !search.is_empty() {
        items.retain(|item| {
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            let alt = item
                .get("alt")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            name.contains(&search) || alt.contains(&search)
        });
    }
    let sort = query.sort.clone().unwrap_or_default().to_lowercase();
    match sort.as_str() {
        "name" => items.sort_by(|a, b| {
            let left = a.get("name").and_then(Value::as_str).unwrap_or("");
            let right = b.get("name").and_then(Value::as_str).unwrap_or("");
            left.to_lowercase().cmp(&right.to_lowercase())
        }),
        "size" => items.sort_by(|a, b| {
            let left = a.get("size").and_then(Value::as_f64).unwrap_or(0.0);
            let right = b.get("size").and_then(Value::as_f64).unwrap_or(0.0);
            right.total_cmp(&left)
        }),
        _ => items.sort_by(|a, b| {
            let left = a.get("createdAt").and_then(Value::as_str).unwrap_or("");
            let right = b.get("createdAt").and_then(Value::as_str).unwrap_or("");
            right.cmp(left)
        }),
    }

    let total = items.len();
    HttpResponse::Ok().json(json!({ "items": items, "total": total }))
}

fn sanitize_upload_filename(raw: &str) -> String {
    let mut name = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-' {
            name.push(ch);
            last_dash = false;
        } else if !last_dash {
            name.push('-');
            last_dash = true;
        }
        if name.len() >= 80 {
            break;
        }
    }
    if name.is_empty() {
        "image".to_string()
    } else {
        name
    }
}

fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
}

fn detect_image_mime(buffer: &[u8]) -> Option<(&'static str, &'static str)> {
    if buffer.len() < 12 {
        return None;
    }
    if buffer[0] == 0x89 && buffer[1] == 0x50 && buffer[2] == 0x4e && buffer[3] == 0x47 {
        return Some(("image/png", ".png"));
    }
    if buffer[0] == 0xff && buffer[1] == 0xd8 && buffer[2] == 0xff {
        return Some(("image/jpeg", ".jpg"));
    }
    if buffer.starts_with(b"GIF8") {
        return Some(("image/gif", ".gif"));
    }
    if buffer.starts_with(b"RIFF") && &buffer[8..12] == b"WEBP" {
        return Some(("image/webp", ".webp"));
    }
    None
}

pub async fn upload_media(state: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let body = body.into_inner();
    let data_url = body.get("dataUrl").and_then(Value::as_str).unwrap_or("");
    let raw_name = sanitize_upload_filename(
        body.get("filename")
            .and_then(Value::as_str)
            .unwrap_or("image"),
    );
    let alt_default = raw_name
        .rsplit_once('.')
        .map(|(s, _)| s.to_string())
        .unwrap_or_else(|| raw_name.clone());
    let alt = truncate_chars(
        body.get("alt")
            .and_then(Value::as_str)
            .map(|s| s.to_string())
            .as_deref()
            .unwrap_or(&alt_default),
        140,
    );

    let Some((header, encoded)) = data_url.split_once(',') else {
        return bad_request("Only PNG, JPEG, GIF, and WebP base64 image uploads are supported");
    };
    let header_ok = matches!(
        header,
        "data:image/png;base64"
            | "data:image/jpeg;base64"
            | "data:image/jpg;base64"
            | "data:image/gif;base64"
            | "data:image/webp;base64"
    );
    if !header_ok {
        return bad_request("Only PNG, JPEG, GIF, and WebP base64 image uploads are supported");
    }
    let cleaned: String = encoded.chars().filter(|c| !c.is_whitespace()).collect();
    let Ok(buffer) = base64::engine::general_purpose::STANDARD.decode(cleaned.as_bytes()) else {
        return bad_request("Only PNG, JPEG, GIF, and WebP base64 image uploads are supported");
    };
    if buffer.is_empty() || buffer.len() > 8 * 1024 * 1024 {
        return bad_request("Image must be between 1 byte and 8 MB");
    }
    let Some((mime, ext)) = detect_image_mime(&buffer) else {
        return bad_request(
            "Uploaded file signature does not match a valid PNG, JPEG, GIF, or WebP image",
        );
    };

    let id = format!("med_{}", short_hex());
    let stored_name = format!("{}{}", id, ext);
    let dir = uploads_dir(&state.document_root);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return json_error(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Failed to create uploads dir: {}", e),
        );
    }
    if let Err(e) = std::fs::write(dir.join(&stored_name), &buffer) {
        return json_error(
            actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            &format!("Failed to write upload: {}", e),
        );
    }

    let width = body
        .get("width")
        .filter(|v| v.is_number())
        .cloned()
        .unwrap_or(Value::Null);
    let height = body
        .get("height")
        .filter(|v| v.is_number())
        .cloned()
        .unwrap_or(Value::Null);
    let item = json!({
        "id": id,
        "name": raw_name,
        "storedName": stored_name,
        "url": format!("/uploads/{}", stored_name),
        "mime": mime,
        "size": buffer.len(),
        "width": width,
        "height": height,
        "alt": alt,
        "source": "upload",
        "createdAt": now_iso()
    });
    let result = with_store_mut(&state.document_root, |store| {
        pairs_set(store, "mediaItems", &id, item.clone());
        Ok(item.clone())
    });
    match result {
        Ok(created) => HttpResponse::Created().json(created),
        Err(response) => response,
    }
}

pub async fn delete_media(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let id = path.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let Some(item) = pairs_get(store, "mediaItems", &id).cloned() else {
            return Err(not_found("Uploaded media item not found"));
        };
        pairs_remove(store, "mediaItems", &id);
        Ok(item)
    });
    match result {
        Ok(item) => {
            if let Some(stored) = item.get("storedName").and_then(Value::as_str) {
                if is_safe_filename(stored) {
                    let _ = std::fs::remove_file(uploads_dir(&state.document_root).join(stored));
                }
            }
            HttpResponse::Ok().json(json!({ "deleted": true }))
        }
        Err(response) => response,
    }
}

pub async fn update_media(
    state: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<Value>,
) -> HttpResponse {
    let id = path.into_inner();
    let body = body.into_inner();
    let result = with_store_mut(&state.document_root, |store| {
        let Some(mut item) = pairs_get(store, "mediaItems", &id).cloned() else {
            return Err(not_found("Uploaded media item not found"));
        };
        if let Some(name) = body.get("name").and_then(Value::as_str) {
            let name = truncate_chars(name.trim(), 140);
            if !name.is_empty() {
                item["name"] = Value::String(name);
            }
        }
        if let Some(alt) = body.get("alt").and_then(Value::as_str) {
            item["alt"] = Value::String(truncate_chars(alt.trim(), 200));
        }
        pairs_set(store, "mediaItems", &id, item.clone());
        Ok(item)
    });
    match result {
        Ok(updated) => HttpResponse::Ok().json(updated),
        Err(response) => response,
    }
}

// ---------- Shapes & preview ----------

pub async fn get_shape(state: web::Data<AppState>, path: web::Path<String>) -> HttpResponse {
    let requested = path.into_inner();
    let raw = if requested.to_ascii_lowercase().ends_with(".svg") {
        requested[..requested.len() - 4].to_string()
    } else {
        requested
    };
    let base = raw.strip_suffix("-negative").unwrap_or(&raw);
    let known = catalog()
        .get("shapes")
        .and_then(|shapes| shapes.get(base))
        .is_some();
    if !known {
        return not_found("Shape not found");
    }
    if !is_safe_filename(&raw) {
        return not_found("Shape file missing");
    }
    let file = shapes_dir(&state.document_root).join(format!("{}.svg", raw));
    match std::fs::read(&file) {
        Ok(bytes) => HttpResponse::Ok()
            .content_type("image/svg+xml")
            .body(bytes),
        Err(_) => not_found("Shape file missing"),
    }
}

pub async fn render_preview(state: web::Data<AppState>) -> HttpResponse {
    let preview_path = state.document_root.join("preview.html");
    match std::fs::read_to_string(&preview_path) {
        Ok(html) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(html),
        Err(_) => not_found("Preview page not found"),
    }
}
