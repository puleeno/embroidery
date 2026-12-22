use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Normalized element structure resolved by Core from raw editor JSON.
/// Themes (Lua + Luma) receive this ready-to-render structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedElement {
    pub id: String,
    pub el_type: String,
    pub widget_type: Option<String>,
    pub tag: String,
    pub classes: Vec<String>,
    pub inline_style: String,
    pub content: String,
    pub settings: Map<String, Value>,
    pub children: Vec<ResolvedElement>,
}

/// Resolves raw editor JSON (array of elements, or object with `elements`/`content`)
/// into normalized `ResolvedElement` trees.
pub fn resolve_elements(raw: &Value) -> Vec<ResolvedElement> {
    let items = if let Some(arr) = raw.as_array() {
        arr.as_slice()
    } else if let Some(arr) = raw.get("elements").and_then(|v| v.as_array()) {
        arr.as_slice()
    } else if let Some(arr) = raw.get("content").and_then(|v| v.as_array()) {
        arr.as_slice()
    } else {
        return Vec::new();
    };

    items.iter().map(resolve_one).collect()
}

fn resolve_one(node: &Value) -> ResolvedElement {
    let id = node
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let el_type = node
        .get("elType")
        .or_else(|| node.get("type"))
        .and_then(|v| v.as_str())
        .unwrap_or("widget")
        .to_string();
    let widget_type = node
        .get("widgetType")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let settings = node
        .get("settings")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();

    let mut classes = vec![format!("emb-{}", el_type)];
    if let Some(wt) = &widget_type {
        classes.push(format!("emb-widget-{}", wt));
    }
    if let Some(custom) = settings.get("css_classes").and_then(|v| v.as_str()) {
        for c in custom.split_whitespace() {
            classes.push(c.to_string());
        }
    }

    let tag = resolve_tag(&el_type, widget_type.as_deref(), &settings);
    let inline_style = resolve_inline_style(&settings);
    let content = resolve_content(widget_type.as_deref(), &settings);

    let children = node
        .get("elements")
        .or_else(|| node.get("children"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(resolve_one).collect())
        .unwrap_or_default();

    ResolvedElement {
        id,
        el_type,
        widget_type,
        tag,
        classes,
        inline_style,
        content,
        settings,
        children,
    }
}

fn resolve_tag(el_type: &str, widget_type: Option<&str>, settings: &Map<String, Value>) -> String {
    if let Some(t) = settings.get("html_tag").and_then(|v| v.as_str()) {
        return t.to_string();
    }
    match (el_type, widget_type) {
        ("section", _) => "section".into(),
        ("column", _) => "div".into(),
        (_, Some("heading")) => settings
            .get("header_size")
            .and_then(|v| v.as_str())
            .unwrap_or("h2")
            .to_string(),
        (_, Some("button")) => "a".into(),
        (_, Some("image")) => "img".into(),
        _ => "div".into(),
    }
}

fn resolve_inline_style(settings: &Map<String, Value>) -> String {
    let mut parts = Vec::new();
    let mappings = [
        ("color", "color"),
        ("text_color", "color"),
        ("background_color", "background-color"),
        ("font_size", "font-size"),
        ("text_align", "text-align"),
        ("padding", "padding"),
        ("margin", "margin"),
    ];
    for (key, css_prop) in mappings {
        if let Some(val) = settings.get(key).and_then(|v| v.as_str()) {
            if !val.trim().is_empty() {
                parts.push(format!("{}: {}", css_prop, val.trim()));
            }
        }
    }
    parts.join("; ")
}

fn resolve_content(widget_type: Option<&str>, settings: &Map<String, Value>) -> String {
    match widget_type {
        Some("heading") => settings
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("text-editor") => settings
            .get("editor")
            .or_else(|| settings.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some("button") => settings
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("Button")
            .to_string(),
        _ => settings
            .get("text")
            .or_else(|| settings.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    }
}
