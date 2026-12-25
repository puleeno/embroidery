use crate::app::App;
use crate::error::AppError;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use tracing::debug;

/// Built-in hook points that modules can filter.
///
/// Document points receive the current HTML fragment (initially an empty string) and
/// return the new fragment. `response.headers` receives an object map of response
/// headers (`{ "name": "value" }`) and returns the updated map.
pub mod points {
    pub const DOCUMENT_HEAD: &str = "document.head";
    pub const DOCUMENT_BODY_START: &str = "document.body_start";
    pub const DOCUMENT_BODY_END: &str = "document.body_end";
    pub const DOCUMENT_FOOTER_SCRIPTS: &str = "document.footer_scripts";
    pub const RESPONSE_HEADERS: &str = "response.headers";
}

pub type HookCallback =
    Arc<dyn Fn(&App, serde_json::Value) -> Result<serde_json::Value, AppError> + Send + Sync>;

pub type FilterCallback = Arc<
    dyn Fn(&App, serde_json::Value, &HookContext) -> Result<serde_json::Value, AppError>
        + Send
        + Sync,
>;

/// Metadata about the current request/document used by smart filter predicates.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HookContext {
    pub path: String,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

impl HookContext {
    pub fn new(path: impl Into<String>, method: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            method: method.into(),
            content_type: None,
            status: None,
        }
    }
}

/// Declarative condition for a smart filter. Every specified field must match.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FilterWhen {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub path_prefixes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

impl FilterWhen {
    pub fn is_unconditional(&self) -> bool {
        self.path.is_none()
            && self.paths.is_empty()
            && self.path_prefix.is_none()
            && self.path_prefixes.is_empty()
            && self.method.is_none()
            && self.content_type.is_none()
            && self.status.is_none()
    }

    pub fn matches(&self, ctx: &HookContext) -> bool {
        if let Some(path) = &self.path {
            if ctx.path != *path {
                return false;
            }
        }
        if !self.paths.is_empty() && !self.paths.iter().any(|p| p == &ctx.path) {
            return false;
        }
        if let Some(prefix) = &self.path_prefix {
            if !ctx.path.starts_with(prefix) {
                return false;
            }
        }
        if !self.path_prefixes.is_empty()
            && !self.path_prefixes.iter().any(|p| ctx.path.starts_with(p))
        {
            return false;
        }
        if let Some(method) = &self.method {
            if !ctx.method.eq_ignore_ascii_case(method) {
                return false;
            }
        }
        if let Some(expected) = &self.content_type {
            match &ctx.content_type {
                Some(actual) => {
                    let expected = expected.to_ascii_lowercase();
                    let actual = actual.to_ascii_lowercase();
                    if !actual.starts_with(&expected) {
                        return false;
                    }
                }
                None => return false,
            }
        }
        if let Some(status) = self.status {
            if ctx.status != Some(status) {
                return false;
            }
        }
        true
    }
}

#[derive(Clone)]
struct HookEntry {
    priority: i32,
    callback: HookCallback,
}

pub struct HookRegistry {
    hooks: DashMap<String, Vec<HookEntry>>,
}

impl Clone for HookRegistry {
    fn clone(&self) -> Self {
        let hooks = DashMap::new();
        for entry in self.hooks.iter() {
            hooks.insert(entry.key().clone(), entry.value().clone());
        }
        Self { hooks }
    }
}

impl Default for HookRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl HookRegistry {
    pub fn new() -> Self {
        Self {
            hooks: DashMap::new(),
        }
    }

    pub fn add_hook(&self, name: &str, priority: i32, callback: HookCallback) {
        debug!("Registering hook '{}' with priority {}", name, priority);
        self.hooks
            .entry(name.to_string())
            .or_default()
            .push(HookEntry { priority, callback });
        if let Some(mut entries) = self.hooks.get_mut(name) {
            entries.sort_by_key(|a| a.priority);
        }
    }

    pub fn run_hooks(
        &self,
        app: &App,
        name: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value, AppError> {
        let Some(entries) = self.hooks.get(name) else {
            return Ok(payload);
        };
        let mut result = payload;
        for entry in entries.iter() {
            result = (entry.callback)(app, result)?;
        }
        Ok(result)
    }
}

#[derive(Clone)]
enum FilterHandler {
    Rust(FilterCallback),
    /// Handler lives outside Rust (for example in the Lua dispatcher thread).
    External(Arc<str>),
}

#[derive(Clone)]
struct FilterDescriptor {
    id: Arc<str>,
    hook: Arc<str>,
    #[allow(dead_code)]
    module: Option<Arc<str>>,
    priority: i32,
    when: FilterWhen,
    handler: FilterHandler,
}

/// Immutable, priority-sorted filter chain for one hook point.
///
/// A plan is built only when a hook point gets its first registration and is
/// cached until the next registration or external module reload.
pub struct FilterPlan {
    hook: Arc<str>,
    entries: Vec<FilterDescriptor>,
}

impl FilterPlan {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Default)]
struct FilterIndex {
    entries: HashMap<String, Vec<FilterDescriptor>>,
    plans: HashMap<String, Arc<FilterPlan>>,
}

/// Lazy filter registry.
///
/// Design:
/// - Registry: filters are indexed by hook point.
/// - Chain of Responsibility: active filters run in priority order.
/// - Strategy/Predicate: each filter can declare `when` conditions.
/// - Lazy evaluation: a hook with no filters returns the input without any work;
///   plans are compiled once and cached.
pub struct FilterRegistry {
    index: RwLock<FilterIndex>,
    next_id: AtomicU64,
}

impl Default for FilterRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl FilterRegistry {
    pub fn new() -> Self {
        Self {
            index: RwLock::new(FilterIndex::default()),
            next_id: AtomicU64::new(0),
        }
    }

    fn next_id(&self, prefix: &str) -> Arc<str> {
        let seq = self.next_id.fetch_add(1, Ordering::Relaxed);
        Arc::from(format!("{}#{}", prefix, seq))
    }

    fn insert(&self, descriptor: FilterDescriptor) {
        let hook = descriptor.hook.clone();
        let mut guard = self.index.write().unwrap_or_else(|e| e.into_inner());
        guard
            .entries
            .entry(hook.to_string())
            .or_default()
            .push(descriptor);
        guard.plans.remove(hook.as_ref());
    }

    /// Registers a Rust filter with the default (unconditional) predicate.
    pub fn add_filter(&self, name: &str, priority: i32, callback: FilterCallback) {
        self.add_filter_with(name, priority, FilterWhen::default(), None, callback);
    }

    /// Registers a Rust smart filter with a `when` predicate.
    pub fn add_filter_when(
        &self,
        name: &str,
        priority: i32,
        when: FilterWhen,
        callback: FilterCallback,
    ) {
        self.add_filter_with(name, priority, when, None, callback);
    }

    pub fn add_filter_with(
        &self,
        name: &str,
        priority: i32,
        when: FilterWhen,
        module: Option<&str>,
        callback: FilterCallback,
    ) {
        debug!("Registering Rust filter '{}' with priority {}", name, priority);
        let id = self.next_id("rust");
        self.insert(FilterDescriptor {
            id,
            hook: Arc::from(name),
            module: module.map(Arc::from),
            priority,
            when,
            handler: FilterHandler::Rust(callback),
        });
    }

    /// Registers an external (for example Lua) filter. Returns the registration id
    /// used by the external runtime to locate the handler.
    pub fn register_external(
        &self,
        engine: &str,
        name: &str,
        module: Option<&str>,
        priority: i32,
        when: FilterWhen,
    ) -> Arc<str> {
        debug!(
            "Registering {} filter '{}' with priority {}",
            engine, name, priority
        );
        let id = self.next_id(engine);
        self.insert(FilterDescriptor {
            id: id.clone(),
            hook: Arc::from(name),
            module: module.map(Arc::from),
            priority,
            when,
            handler: FilterHandler::External(Arc::from(engine)),
        });
        id
    }

    /// Removes all external filters for one engine (used on module reload).
    pub fn clear_external(&self, engine: &str) {
        let mut guard = self.index.write().unwrap_or_else(|e| e.into_inner());
        let FilterIndex { entries, plans } = &mut *guard;
        let mut affected: Vec<String> = Vec::new();
        for (hook, list) in entries.iter_mut() {
            let before = list.len();
            list.retain(|descriptor| {
                !matches!(&descriptor.handler, FilterHandler::External(e) if e.as_ref() == engine)
            });
            if list.len() != before {
                plans.remove(hook);
                affected.push(hook.clone());
            }
        }
        for hook in affected {
            if entries.get(&hook).map(|list| list.is_empty()).unwrap_or(false) {
                entries.remove(&hook);
            }
        }
    }

    /// Compiles (once) and returns the filter plan for a hook point.
    pub fn plan(&self, hook: &str) -> Option<Arc<FilterPlan>> {
        {
            let guard = self.index.read().unwrap_or_else(|e| e.into_inner());
            if let Some(plan) = guard.plans.get(hook) {
                return Some(plan.clone());
            }
            if !guard
                .entries
                .get(hook)
                .map(|list| !list.is_empty())
                .unwrap_or(false)
            {
                return None;
            }
        }
        let mut guard = self.index.write().unwrap_or_else(|e| e.into_inner());
        if let Some(plan) = guard.plans.get(hook) {
            return Some(plan.clone());
        }
        let mut entries = guard.entries.get(hook)?.clone();
        if entries.is_empty() {
            return None;
        }
        entries.sort_by_key(|descriptor| descriptor.priority);
        let plan = Arc::new(FilterPlan {
            hook: Arc::from(hook),
            entries,
        });
        guard.plans.insert(hook.to_string(), plan.clone());
        Some(plan)
    }

    /// Cheap check: does this hook point have any registered filter?
    pub fn is_hooked(&self, hook: &str) -> bool {
        let guard = self.index.read().unwrap_or_else(|e| e.into_inner());
        guard.plans.contains_key(hook)
            || guard
                .entries
                .get(hook)
                .map(|list| !list.is_empty())
                .unwrap_or(false)
    }

    /// Applies the filter chain for `hook`.
    ///
    /// Fast path: if the hook has no filters (or none match `ctx`), `value` is
    /// returned untouched and `external` is never called.
    pub async fn apply<F, Fut>(
        &self,
        app: &App,
        hook: &str,
        value: serde_json::Value,
        ctx: &HookContext,
        mut external: F,
    ) -> Result<serde_json::Value, AppError>
    where
        F: FnMut(Arc<str>, serde_json::Value, HookContext, Vec<Arc<str>>) -> Fut,
        Fut: std::future::Future<Output = Result<serde_json::Value, AppError>>,
    {
        let Some(plan) = self.plan(hook) else {
            return Ok(value);
        };

        let mut current = value;
        let mut pending: Vec<Arc<str>> = Vec::new();
        for entry in &plan.entries {
            if !entry.when.matches(ctx) {
                continue;
            }
            match &entry.handler {
                FilterHandler::Rust(callback) => {
                    if !pending.is_empty() {
                        let ids = std::mem::take(&mut pending);
                        current = external(plan.hook.clone(), current, ctx.clone(), ids).await?;
                    }
                    current = callback(app, current, ctx)?;
                }
                FilterHandler::External(_) => pending.push(entry.id.clone()),
            }
        }
        if !pending.is_empty() {
            current = external(plan.hook.clone(), current, ctx.clone(), pending).await?;
        }
        Ok(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn test_app() -> App {
        App::new(crate::app::AppConfig::default())
    }

    #[test]
    fn lazy_hook_point_has_no_plan() {
        let registry = FilterRegistry::new();
        assert!(!registry.is_hooked(points::DOCUMENT_HEAD));
        assert!(registry.plan(points::DOCUMENT_HEAD).is_none());
    }

    #[test]
    fn plan_is_sorted_by_priority_and_not_rebuilt() {
        let registry = FilterRegistry::new();
        let noop: FilterCallback = Arc::new(|_, value, _| Ok(value));
        registry.add_filter(points::DOCUMENT_HEAD, 20, noop.clone());
        registry.add_filter(points::DOCUMENT_HEAD, 5, noop);
        let first = registry.plan(points::DOCUMENT_HEAD).unwrap();
        let second = registry.plan(points::DOCUMENT_HEAD).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(first.len(), 2);
        registry.add_filter(points::DOCUMENT_HEAD, 1, Arc::new(|_, v, _| Ok(v)));
        let rebuild = registry.plan(points::DOCUMENT_HEAD).unwrap();
        assert!(!Arc::ptr_eq(&first, &rebuild));
        assert_eq!(rebuild.len(), 3);
    }

    #[test]
    fn smart_filter_predicate_matches_request_context() {
        let when = FilterWhen {
            path_prefix: Some("/shop".into()),
            method: Some("GET".into()),
            status: Some(200),
            ..FilterWhen::default()
        };
        let mut ctx = HookContext::new("/shop/product/1", "GET");
        ctx.status = Some(200);
        assert!(when.matches(&ctx));
        ctx.status = Some(404);
        assert!(!when.matches(&ctx));
        ctx.status = Some(200);
        ctx.method = "POST".into();
        assert!(!when.matches(&ctx));
        ctx.method = "GET".into();
        ctx.path = "/about".into();
        assert!(!when.matches(&ctx));
    }

    #[tokio::test]
    async fn unused_hook_never_calls_external_runtime() {
        let registry = FilterRegistry::new();
        let app = test_app();
        let ctx = HookContext::new("/", "GET");
        let calls = Arc::new(AtomicUsize::new(0));
        let external_calls = calls.clone();
        let value = registry
            .apply(
                &app,
                points::RESPONSE_HEADERS,
                serde_json::json!({ "X-Test": "1" }),
                &ctx,
                move |_, value, _, _| {
                    external_calls.fetch_add(1, Ordering::SeqCst);
                    async move { Ok(value) }
                },
            )
            .await
            .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(value["X-Test"], "1");
    }

    #[tokio::test]
    async fn external_filters_are_grouped_and_predicate_skips_calls() {
        let registry = FilterRegistry::new();
        let app = test_app();
        let ctx = HookContext::new("/about", "GET");
        registry.register_external(
            "lua",
            points::DOCUMENT_HEAD,
            Some("a"),
            10,
            FilterWhen::default(),
        );
        registry.register_external(
            "lua",
            points::DOCUMENT_HEAD,
            Some("b"),
            5,
            FilterWhen {
                path_prefix: Some("/shop".into()),
                ..FilterWhen::default()
            },
        );
        let calls = Arc::new(AtomicUsize::new(0));
        let external_calls = calls.clone();
        let result = registry
            .apply(
                &app,
                points::DOCUMENT_HEAD,
                serde_json::Value::String(String::new()),
                &ctx,
                move |_, value, _, ids| {
                    external_calls.fetch_add(1, Ordering::SeqCst);
                    assert_eq!(ids.len(), 1);
                    async move {
                        Ok(serde_json::Value::String(format!(
                            "{}<meta>",
                            value.as_str().unwrap_or("")
                        )))
                    }
                },
            )
            .await
            .unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(result, "<meta>");
        registry.clear_external("lua");
        assert!(!registry.is_hooked(points::DOCUMENT_HEAD));
    }
}
