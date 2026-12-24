use embroidery_core::error::AppError;
use embroidery_core::hooks::{FilterRegistry, HookRegistry};
use mlua::{Lua, Value};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{debug, info, warn};

#[allow(dead_code)]
static MODULE_REGISTRY: Lazy<ModuleRegistry> = Lazy::new(ModuleRegistry::new);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    pub entrypoint: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

#[derive(Clone)]
pub struct LuaModule {
    pub manifest: ModuleManifest,
    pub code: String,
    pub path: PathBuf,
}

pub struct ModuleRegistry {
    modules: dashmap::DashMap<String, LuaModule>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            modules: dashmap::DashMap::new(),
        }
    }

    fn manifest_for_file(path: &PathBuf, name: String) -> ModuleManifest {
        let sidecar = path.with_extension("module.json");
        if sidecar.exists() {
            if let Ok(content) = std::fs::read_to_string(&sidecar) {
                if let Ok(mut manifest) = serde_json::from_str::<ModuleManifest>(&content) {
                    if manifest.name.trim().is_empty() { manifest.name = name; }
                    if manifest.version.trim().is_empty() { manifest.version = "0.1.0".into(); }
                    if manifest.entrypoint.trim().is_empty() { manifest.entrypoint = path.to_string_lossy().to_string(); }
                    return manifest;
                }
            }
        }
        ModuleManifest {
            name,
            version: "0.1.0".into(),
            description: None,
            author: None,
            entrypoint: path.to_string_lossy().to_string(),
            capabilities: Vec::new(),
            dependencies: Vec::new(),
        }
    }

    pub fn register(&self, module: LuaModule) {
        info!("Registering Lua module: {}", module.manifest.name);
        self.modules.insert(module.manifest.name.clone(), module);
    }

    pub fn get(&self, name: &str) -> Option<LuaModule> {
        self.modules.get(name).map(|e| e.value().clone())
    }

    pub fn list(&self) -> Vec<String> {
        self.modules.iter().map(|e| e.key().clone()).collect()
    }

    pub fn load_from_dir(&self, dir: &PathBuf) -> Result<(), AppError> {
        if !dir.exists() {
            warn!("Lua modules directory does not exist: {:?}", dir);
            return Ok(());
        }
        for entry in std::fs::read_dir(dir).map_err(AppError::from)? {
            let entry = entry.map_err(AppError::from)?;
            let path = entry.path();
            if path.extension().map(|e| e == "lua").unwrap_or(false) {
                let code = std::fs::read_to_string(&path).map_err(AppError::from)?;
                let name = path.file_stem().unwrap().to_string_lossy().to_string();
                let manifest = Self::manifest_for_file(&path, name.clone());
                let module = LuaModule {
                    manifest,
                    code,
                    path,
                };
                self.register(module);
            }
        }
        Ok(())
    }
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LuaEngine {
    lua: Lua,
    hooks: Arc<HookRegistry>,
    filters: Arc<FilterRegistry>,
}

impl LuaEngine {
    pub fn new(hooks: Arc<HookRegistry>, filters: Arc<FilterRegistry>) -> Result<Self, AppError> {
        let lua = Lua::new();
        Ok(Self {
            lua,
            hooks,
            filters,
        })
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn register_module(&self, module: &LuaModule) -> Result<(), AppError> {
        debug!("Loading Lua module code: {}", module.manifest.name);
        self.lua.load(&module.code).exec()?;
        Ok(())
    }

    pub fn eval(&self, code: &str) -> Result<Value<'_>, AppError> {
        Ok(self.lua.load(code).eval()?)
    }

    pub fn exec(&self, code: &str) -> Result<(), AppError> {
        self.lua.load(code).exec()?;
        Ok(())
    }

    pub fn expose_hooks_api(&self) -> Result<(), AppError> {
        let hooks_table = self.lua.create_table()?;
        let _hooks = self.hooks.clone();
        let _filters = self.filters.clone();

        let add_hook = self.lua.create_function(move |_lua: &Lua, (_name, _priority): (String, i32)| {
            Ok(())
        })?;
        hooks_table.set("add_hook", add_hook)?;

        let add_filter = self.lua.create_function(move |_lua: &Lua, (_name, _priority): (String, i32)| {
            Ok(())
        })?;
        hooks_table.set("add_filter", add_filter)?;

        self.lua.globals().set("hooks", hooks_table)?;
        Ok(())
    }
}

impl Default for LuaEngine {
    fn default() -> Self {
        Self::new(Arc::new(HookRegistry::new()), Arc::new(FilterRegistry::new())).unwrap()
    }
}
