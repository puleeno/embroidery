use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// Normalized element structure resolved by Core from raw editor JSON.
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

/// Strategy trait for resolving a specific element or widget type.
pub trait ElementResolver: Send + Sync {
    fn resolve(&self, ctx: &ResolveContext, node: &Value, settings: &Map<String, Value>) -> ResolvedElement;
}

/// Shared context passed to ElementResolver strategies.
pub struct ResolveContext<'a> {
    pub registry: &'a ElementResolverRegistry,
}

impl<'a> ResolveContext<'a> {
    pub fn resolve_children(&self, node: &Value) -> Vec<ResolvedElement> {
        node.get("elements")
            .or_else(|| node.get("children"))
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().map(|n| self.registry.resolve_one(n)).collect())
            .unwrap_or_default()
    }
}

/// Registry pattern mapping `elType` / `widgetType` to an `ElementResolver` strategy.
pub struct ElementResolverRegistry {
    strategies: HashMap<String, Arc<dyn ElementResolver>>,
    default_strategy: Arc<dyn ElementResolver>,
}

impl Default for ElementResolverRegistry {
    fn default() -> Self {
        let mut reg = Self {
            strategies: HashMap::new(),
            default_strategy: Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["text", "title"] }),
        };
        reg.register("section", Arc::new(ContainerStrategy { tag: "section" }));
        reg.register("column", Arc::new(ContainerStrategy { tag: "div" }));
        reg.register("heading", Arc::new(HeadingStrategy));
        reg.register("text-editor", Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["editor", "text"] }));
        reg.register("button", Arc::new(DefaultWidgetStrategy { default_tag: "a", content_keys: &["text"] }));
        reg.register("image", Arc::new(DefaultWidgetStrategy { default_tag: "img", content_keys: &[] }));
        reg.register("divider", Arc::new(DefaultWidgetStrategy { default_tag: "hr", content_keys: &[] }));
        reg.register("video", Arc::new(DefaultWidgetStrategy { default_tag: "iframe", content_keys: &[] }));
        reg.register("audio", Arc::new(DefaultWidgetStrategy { default_tag: "audio", content_keys: &[] }));
        reg.register("html", Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["html"] }));
        reg.register("shortcode", Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["shortcode"] }));
        reg.register("alert", Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["alert_title"] }));
        reg.register("testimonial", Arc::new(DefaultWidgetStrategy { default_tag: "div", content_keys: &["testimonial_content"] }));
        reg
    }
}

impl ElementResolverRegistry {
    pub fn register(&mut self, key: impl Into<String>, strategy: Arc<dyn ElementResolver>) {
        self.strategies.insert(key.into(), strategy);
    }

    pub fn resolve_all(&self, raw: &Value) -> Vec<ResolvedElement> {
        let items = if let Some(arr) = raw.as_array() {
            arr.as_slice()
        } else if let Some(arr) = raw.get("elements").and_then(|v| v.as_array()) {
            arr.as_slice()
        } else if let Some(arr) = raw.get("content").and_then(|v| v.as_array()) {
            arr.as_slice()
        } else {
            return Vec::new();
        };
        items.iter().map(|n| self.resolve_one(n)).collect()
    }

    pub fn resolve_one(&self, node: &Value) -> ResolvedElement {
        let el_type = node
            .get("elType")
            .or_else(|| node.get("type"))
            .and_then(|v| v.as_str())
            .unwrap_or("widget");
        let widget_type = node.get("widgetType").and_then(|v| v.as_str());
        let settings = node
            .get("settings")
            .and_then(|v| v.as_object())
            .cloned()
            .unwrap_or_default();

        let strategy = widget_type
            .and_then(|wt| self.strategies.get(wt))
            .or_else(|| self.strategies.get(el_type))
            .unwrap_or(&self.default_strategy);

        let ctx = ResolveContext { registry: self };
        strategy.resolve(&ctx, node, &settings)
    }
}

/// Convenience function using the default `ElementResolverRegistry`.
pub fn resolve_elements(raw: &Value) -> Vec<ResolvedElement> {
    ElementResolverRegistry::default().resolve_all(raw)
}

struct ContainerStrategy {
    tag: &'static str,
}

impl ElementResolver for ContainerStrategy {
    fn resolve(&self, ctx: &ResolveContext, node: &Value, settings: &Map<String, Value>) -> ResolvedElement {
        base_element(node, settings, self.tag, String::new(), ctx.resolve_children(node))
    }
}

struct HeadingStrategy;

impl ElementResolver for HeadingStrategy {
    fn resolve(&self, _ctx: &ResolveContext, node: &Value, settings: &Map<String, Value>) -> ResolvedElement {
        let tag = settings.get("header_size").and_then(|v| v.as_str()).unwrap_or("h2");
        let content = settings.get("title").and_then(|v| v.as_str()).unwrap_or("Heading").to_string();
        base_element(node, settings, tag, content, Vec::new())
    }
}

struct DefaultWidgetStrategy {
    default_tag: &'static str,
    content_keys: &'static [&'static str],
}

impl ElementResolver for DefaultWidgetStrategy {
    fn resolve(&self, _ctx: &ResolveContext, node: &Value, settings: &Map<String, Value>) -> ResolvedElement {
        let content = self
            .content_keys
            .iter()
            .find_map(|k| settings.get(*k).and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string();
        base_element(node, settings, self.default_tag, content, Vec::new())
    }
}

fn base_element(
    node: &Value,
    settings: &Map<String, Value>,
    default_tag: &str,
    content: String,
    children: Vec<ResolvedElement>,
) -> ResolvedElement {
    let id = node.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let el_type = node.get("elType").or_else(|| node.get("type")).and_then(|v| v.as_str()).unwrap_or("widget").to_string();
    let widget_type = node.get("widgetType").and_then(|v| v.as_str()).map(|s| s.to_string());
    let tag = settings.get("html_tag").and_then(|v| v.as_str()).unwrap_or(default_tag).to_string();

    let mut classes = vec![format!("emb-{}", el_type)];
    if let Some(wt) = &widget_type {
        classes.push(format!("emb-widget-{}", wt));
    }
    if let Some(custom) = settings.get("css_classes").and_then(|v| v.as_str()) {
        classes.extend(custom.split_whitespace().map(String::from));
    }

    ResolvedElement {
        id,
        el_type,
        widget_type,
        tag,
        classes,
        inline_style: resolve_inline_style(settings),
        content,
        settings: settings.clone(),
        children,
    }
}

fn resolve_inline_style(settings: &Map<String, Value>) -> String {
    let mappings = [
        ("color", "color"),
        ("text_color", "color"),
        ("background_color", "background-color"),
        ("font_size", "font-size"),
        ("text_align", "text-align"),
        ("padding", "padding"),
        ("margin", "margin"),
    ];
    mappings
        .iter()
        .filter_map(|(k, prop)| {
            settings.get(*k).and_then(|v| v.as_str()).and_then(|val| {
                let trimmed = val.trim();
                if trimmed.is_empty() { None } else { Some(format!("{}: {}", prop, trimmed)) }
            })
        })
        .collect::<Vec<_>>()
        .join("; ")
}
