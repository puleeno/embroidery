use embroidery_core::error::AppError;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// File-based context store (no DB).
///
/// Levels:
/// - Default (theme):  themes/<theme_name>/<context_id>.json
/// - Override (edit):  storage/context/<theme_name>/<context_id>.json
///
/// Read = merge(default, override), Save = write override.
#[derive(Debug, Clone)]
pub struct FileContextStore {
    themes_dir: PathBuf,
    storage_dir: PathBuf,
    active_theme: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedContext {
    pub theme: String,
    pub context_id: String,
    pub merged: Value,
    pub default_exists: bool,
    pub override_exists: bool,
    pub default_path: PathBuf,
    pub override_path: PathBuf,
}

impl FileContextStore {
    pub fn new(themes_dir: PathBuf, storage_dir: PathBuf, active_theme: impl Into<String>) -> Self {
        Self {
            themes_dir,
            storage_dir,
            active_theme: active_theme.into(),
        }
    }

    pub fn active_theme(&self) -> &str {
        &self.active_theme
    }

    pub fn default_path(&self, theme: &str, context_id: &str) -> Result<PathBuf, AppError> {
        let theme = Self::sanitize_segment(theme, "theme")?;
        let context_id = Self::sanitize_segment(context_id, "context_id")?;
        Ok(self.themes_dir.join(theme).join(format!("{}.json", context_id)))
    }

    pub fn override_path(&self, theme: &str, context_id: &str) -> Result<PathBuf, AppError> {
        let theme = Self::sanitize_segment(theme, "theme")?;
        let context_id = Self::sanitize_segment(context_id, "context_id")?;
        Ok(self
            .storage_dir
            .join("context")
            .join(theme)
            .join(format!("{}.json", context_id)))
    }

    pub fn resolve(&self, theme: Option<&str>, context_id: &str) -> Result<ResolvedContext, AppError> {
        let theme = theme.unwrap_or(&self.active_theme);
        let default_path = self.default_path(theme, context_id)?;
        let override_path = self.override_path(theme, context_id)?;

        let default_value = Self::read_json_if_exists(&default_path)?;
        let override_value = Self::read_json_if_exists(&override_path)?;

        let merged = match (&default_value, &override_value) {
            (Some(def), Some(ovr)) => merge_json(def.clone(), ovr.clone()),
            (Some(def), None) => def.clone(),
            (None, Some(ovr)) => ovr.clone(),
            (None, None) => Value::Object(Map::new()),
        };

        Ok(ResolvedContext {
            theme: theme.to_string(),
            context_id: Self::sanitize_segment(context_id, "context_id")?.to_string(),
            merged: normalize_context_value(merged, context_id),
            default_exists: default_value.is_some(),
            override_exists: override_value.is_some(),
            default_path,
            override_path,
        })
    }

    pub fn load_merged(&self, theme: Option<&str>, context_id: &str) -> Result<Value, AppError> {
        Ok(self.resolve(theme, context_id)?.merged)
    }

    pub fn load_default(&self, theme: Option<&str>, context_id: &str) -> Result<Option<Value>, AppError> {
        let theme = theme.unwrap_or(&self.active_theme);
        let path = self.default_path(theme, context_id)?;
        Self::read_json_if_exists(&path)
    }

    pub fn load_override(&self, theme: Option<&str>, context_id: &str) -> Result<Option<Value>, AppError> {
        let theme = theme.unwrap_or(&self.active_theme);
        let path = self.override_path(theme, context_id)?;
        Self::read_json_if_exists(&path)
    }

    /// Save editable context to storage/context/<theme>/<context_id>.json
    pub fn save_override(&self, theme: Option<&str>, context_id: &str, value: Value) -> Result<PathBuf, AppError> {
        let theme = theme.unwrap_or(&self.active_theme);
        let path = self.override_path(theme, context_id)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::internal(format!("Failed to create context dir {}: {}", parent.display(), e))
            })?;
        }
        let normalized = normalize_context_value(value, context_id);
        let json = serde_json::to_string_pretty(&normalized)
            .map_err(|e| AppError::internal(format!("Failed to serialize context JSON: {}", e)))?;
        std::fs::write(&path, json).map_err(|e| {
            AppError::internal(format!("Failed to write context file {}: {}", path.display(), e))
        })?;
        Ok(path)
    }

    /// Reset edits by deleting storage override file.
    pub fn delete_override(&self, theme: Option<&str>, context_id: &str) -> Result<bool, AppError> {
        let theme = theme.unwrap_or(&self.active_theme);
        let path = self.override_path(theme, context_id)?;
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| {
                AppError::internal(format!("Failed to delete context override {}: {}", path.display(), e))
            })?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn read_json_if_exists(path: &Path) -> Result<Option<Value>, AppError> {
        if !path.exists() {
            return Ok(None);
        }
        let content = std::fs::read_to_string(path).map_err(|e| {
            AppError::internal(format!("Failed to read context file {}: {}", path.display(), e))
        })?;
        let value: Value = serde_json::from_str(&content).map_err(|e| {
            AppError::validation(format!("Invalid JSON in {}: {}", path.display(), e))
        })?;
        Ok(Some(value))
    }

    fn sanitize_segment<'a>(value: &'a str, field: &str) -> Result<&'a str, AppError> {
        let v = value.trim();
        if v.is_empty() {
            return Err(AppError::validation(format!("{} is required", field)));
        }
        let ok = v
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !ok {
            return Err(AppError::validation(format!("Invalid {}: {}", field, value)));
        }
        Ok(v)
    }
}

/// Deep merge JSON values. Override wins.
/// - object + object => recursive merge
/// - otherwise => override replaces base
fn merge_json(base: Value, override_value: Value) -> Value {
    match (base, override_value) {
        (Value::Object(mut a), Value::Object(b)) => {
            for (k, v) in b {
                let merged = match a.remove(&k) {
                    Some(existing) => merge_json(existing, v),
                    None => v,
                };
                a.insert(k, merged);
            }
            Value::Object(a)
        }
        (_a, b) => b,
    }
}

/// Ensure context has a stable object shape for theme rendering.
fn normalize_context_value(value: Value, context_id: &str) -> Value {
    match value {
        Value::Object(mut map) => {
            if !map.contains_key("id") {
                map.insert("id".to_string(), Value::String(context_id.to_string()));
            }
            if !map.contains_key("settings") {
                map.insert("settings".to_string(), Value::Object(Map::new()));
            }
            if !map.contains_key("elements") {
                map.insert("elements".to_string(), Value::Array(Vec::new()));
            }
            Value::Object(map)
        }
        // Allow raw elements array as shorthand
        Value::Array(arr) => {
            let mut map = Map::new();
            map.insert("id".to_string(), Value::String(context_id.to_string()));
            map.insert("title".to_string(), Value::String(context_id.to_string()));
            map.insert("settings".to_string(), Value::Object(Map::new()));
            map.insert("elements".to_string(), Value::Array(arr));
            Value::Object(map)
        }
        _ => {
            let mut map = Map::new();
            map.insert("id".to_string(), Value::String(context_id.to_string()));
            map.insert("title".to_string(), Value::String(context_id.to_string()));
            map.insert("settings".to_string(), Value::Object(Map::new()));
            map.insert("elements".to_string(), Value::Array(Vec::new()));
            Value::Object(map)
        }
    }
}
