//! Editor (page builder) configuration provider.
//!
//! The widget catalog is ported from the original Node editor server
//! (`editor/server.js`). Schemes and site chrome stay data-driven: they are
//! read from the editor store (`data/store.json`) on every request.

use serde_json::{json, Value};
use std::path::Path;

const CATALOG_JSON: &str = include_str!("editor_catalog.json");
const EDITOR_VERSION: &str = "1.0.0";

pub(crate) fn default_schemes() -> Value {
    json!({
        "colors": {
            "primary": "#495157",
            "secondary": "#6d7882",
            "text": "#55595c",
            "accent": "#B7084E"
        },
        "typography": {
            "primary_font": "Roboto",
            "secondary_font": "Roboto Slab",
            "body_font": "Roboto",
            "accent_font": "Roboto"
        }
    })
}

/// Loads `data/store.json` next to the document root (the public folder).
fn load_store(document_root: &Path) -> Value {
    let candidate = crate::editor_store::store_path(document_root);
    if let Ok(raw) = std::fs::read_to_string(&candidate) {
        if let Ok(value) = serde_json::from_str(&raw) {
            return value;
        }
    }
    Value::Null
}

/// Builds the raw JSON payload expected by the editor at `GET /api/config`.
pub fn build_config(document_root: &Path) -> Value {
    let mut config: Value =
        serde_json::from_str(CATALOG_JSON).unwrap_or_else(|_| json!({}));
    let store = load_store(document_root);
    if let Some(obj) = config.as_object_mut() {
        obj.insert("version".into(), json!(EDITOR_VERSION));
        let schemes = store
            .get("globalSchemes")
            .cloned()
            .unwrap_or_else(default_schemes);
        obj.insert("schemes".into(), schemes);
        if let Some(chrome) = store.get("siteChrome") {
            obj.insert("siteChrome".into(), chrome.clone());
        }
    }
    config
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_widgets_and_categories() {
        let config = build_config(Path::new("public"));
        assert_eq!(config["categories"].as_array().map(Vec::len), Some(2));
        assert_eq!(config["widgets"].as_array().map(Vec::len), Some(27));
        assert_eq!(config["widgets"][0]["type"], "heading");
        assert_eq!(config["fonts"].as_array().map(Vec::len), Some(10));
        assert!(config["schemes"]["colors"]["accent"].is_string());
    }
}
