use crate::app::App;
use crate::error::AppError;
use dashmap::DashMap;
use std::sync::Arc;
use tracing::debug;

pub type HookCallback = Arc<dyn Fn(&App, serde_json::Value) -> Result<serde_json::Value, AppError> + Send + Sync>;
pub type FilterCallback = Arc<dyn Fn(&App, serde_json::Value) -> Result<serde_json::Value, AppError> + Send + Sync>;

#[derive(Clone)]
struct HookEntry {
    priority: i32,
    callback: HookCallback,
}

#[derive(Clone)]
struct FilterEntry {
    priority: i32,
    callback: FilterCallback,
}

pub struct HookRegistry {
    hooks: DashMap<String, Vec<HookEntry>>,
}

pub struct FilterRegistry {
    filters: DashMap<String, Vec<FilterEntry>>,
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

impl Clone for FilterRegistry {
    fn clone(&self) -> Self {
        let filters = DashMap::new();
        for entry in self.filters.iter() {
            filters.insert(entry.key().clone(), entry.value().clone());
        }
        Self { filters }
    }
}

impl Default for HookRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for FilterRegistry {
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

    pub async fn run_hooks(&self, app: &App, name: &str, payload: serde_json::Value) -> Result<serde_json::Value, AppError> {
        let entries = match self.hooks.get(name) {
            Some(e) => e.clone(),
            None => return Ok(payload),
        };

        let mut result = payload;
        for entry in entries.iter() {
            result = (entry.callback)(app, result)?;
        }
        Ok(result)
    }
}

impl FilterRegistry {
    pub fn new() -> Self {
        Self {
            filters: DashMap::new(),
        }
    }

    pub fn add_filter(&self, name: &str, priority: i32, callback: FilterCallback) {
        debug!("Registering filter '{}' with priority {}", name, priority);
        self.filters
            .entry(name.to_string())
            .or_default()
            .push(FilterEntry { priority, callback });
        if let Some(mut entries) = self.filters.get_mut(name) {
            entries.sort_by_key(|a| a.priority);
        }
    }

    pub async fn apply_filters(&self, app: &App, name: &str, value: serde_json::Value) -> Result<serde_json::Value, AppError> {
        let entries = match self.filters.get(name) {
            Some(e) => e.clone(),
            None => return Ok(value),
        };

        let mut result = value;
        for entry in entries.iter() {
            result = (entry.callback)(app, result)?;
        }
        Ok(result)
    }
}
