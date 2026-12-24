use embroidery_core::error::AppError;
use mlua::{Function, Lua, LuaSerdeExt, Table};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Renders SSR HTML using Lua theme scripts and the Luma template engine.
#[derive(Debug, Clone)]
pub struct ThemeEngine {
    themes_dir: PathBuf,
    active_theme: String,
    lua_modules_dir: Option<PathBuf>,
}

impl ThemeEngine {
    pub fn new(
        themes_dir: impl Into<PathBuf>,
        active_theme: impl Into<String>,
        lua_modules_dir: Option<PathBuf>,
    ) -> Self {
        Self {
            themes_dir: themes_dir.into(),
            active_theme: active_theme.into(),
            lua_modules_dir,
        }
    }

    pub fn active_theme(&self) -> &str {
        &self.active_theme
    }

    pub fn active_theme_dir(&self) -> PathBuf {
        self.themes_dir.join(&self.active_theme)
    }

    /// Renders a template by invoking `render(template, context)` in the active theme's
    /// `theme.lua` (or `init.lua`) entrypoint.
    pub fn render(&self, template: &str, context: &Value) -> Result<String, AppError> {
        let lua = Lua::new();
        self.configure_package_path(&lua)?;

        let theme_dir = self.active_theme_dir();
        let entry = Self::resolve_entrypoint(&theme_dir)?;

        let globals = lua.globals();
        globals
            .set("THEME_DIR", theme_dir.to_string_lossy().as_ref())
            .map_err(|e| AppError::Internal(format!("Lua global THEME_DIR error: {}", e)))?;
        globals
            .set("ACTIVE_THEME", self.active_theme.as_str())
            .map_err(|e| AppError::Internal(format!("Lua global ACTIVE_THEME error: {}", e)))?;

        let script = std::fs::read_to_string(&entry).map_err(|e| {
            AppError::Internal(format!(
                "Failed to read theme entrypoint {}: {}",
                entry.display(),
                e
            ))
        })?;

        let theme_module: Table = lua
            .load(&script)
            .set_name(entry.to_string_lossy().as_ref())
            .map_err(|e| AppError::Internal(format!("Lua chunk name error: {}", e)))?
            .eval()
            .map_err(|e| AppError::Internal(format!("Lua theme load error: {}", e)))?;

        let render_fn: Function = theme_module
            .get("render")
            .map_err(|e| AppError::Internal(format!("Theme missing `render` function: {}", e)))?;

        let lua_ctx = lua
            .to_value(context)
            .map_err(|e| AppError::Internal(format!("Failed to serialize context to Lua: {}", e)))?;

        let html: String = render_fn
            .call((template, lua_ctx))
            .map_err(|e| AppError::Internal(format!("Lua theme render error: {}", e)))?;

        Ok(html)
    }

    fn configure_package_path(&self, lua: &Lua) -> Result<(), AppError> {
        let package: Table = lua
            .globals()
            .get("package")
            .map_err(|e| AppError::Internal(format!("Lua package table error: {}", e)))?;
        let current_path: String = package.get("path").unwrap_or_default();

        let theme_dir = self.active_theme_dir();
        let mut paths = vec![
            format!("{}/?.lua", theme_dir.display()),
            format!("{}/?/init.lua", theme_dir.display()),
            format!("{}/?.lua", self.themes_dir.display()),
        ];

        if let Some(modules_dir) = &self.lua_modules_dir {
            paths.push(format!("{}/?.lua", modules_dir.display()));
            paths.push(format!("{}/?/init.lua", modules_dir.display()));
        }

        if !current_path.is_empty() {
            paths.push(current_path);
        }

        package
            .set("path", paths.join(";"))
            .map_err(|e| AppError::Internal(format!("Failed to set Lua package.path: {}", e)))?;

        Ok(())
    }

    fn resolve_entrypoint(theme_dir: &Path) -> Result<PathBuf, AppError> {
        let theme_lua = theme_dir.join("theme.lua");
        if theme_lua.exists() {
            return Ok(theme_lua);
        }
        let init_lua = theme_dir.join("init.lua");
        if init_lua.exists() {
            return Ok(init_lua);
        }
        Err(AppError::NotFound(format!(
            "Theme entrypoint not found in {} (expected theme.lua or init.lua)",
            theme_dir.display()
        )))
    }
}
