use crate::error::AppError;
use crate::traits::Module;
use dashmap::DashMap;
use std::any::TypeId;
use std::sync::Arc;
use tracing::info;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub lua_modules_dir: Option<std::path::PathBuf>,
    pub document_root: std::path::PathBuf,
    pub themes_dir: std::path::PathBuf,
    pub active_theme: String,
    pub debug: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".into()),
            host: std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: std::env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            lua_modules_dir: std::env::var("LUA_MODULES_DIR")
                .ok()
                .map(std::path::PathBuf::from),
            document_root: std::env::var("DOCUMENT_ROOT")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| std::path::PathBuf::from("public")),
            themes_dir: std::env::var("THEMES_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| std::path::PathBuf::from("themes")),
            active_theme: std::env::var("ACTIVE_THEME").unwrap_or_else(|_| "default".into()),
            debug: std::env::var("DEBUG")
                .ok()
                .and_then(|v| v.parse::<bool>().ok())
                .unwrap_or(false),
        }
    }
}

pub struct App {
    pub config: AppConfig,
    services: DashMap<TypeId, Arc<dyn std::any::Any + Send + Sync>>,
    modules: Vec<Box<dyn Module>>,
}

impl App {
    pub fn new(config: AppConfig) -> Self {
        info!("Initializing Embroidery application");
        Self {
            config,
            services: DashMap::new(),
            modules: Vec::new(),
        }
    }

    pub fn register<T: Send + Sync + 'static>(&self, service: T) {
        let id = TypeId::of::<T>();
        self.services.insert(id, Arc::new(service));
    }

    pub fn get<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.services
            .get(&TypeId::of::<T>())
            .map(|entry| Arc::clone(entry.value()))
            .and_then(|arc: Arc<dyn std::any::Any + Send + Sync>| arc.downcast::<T>().ok())
    }

    pub fn register_module(&mut self, module: Box<dyn Module>) {
        self.modules.push(module);
    }

    pub async fn bootstrap(&self) -> Result<(), AppError> {
        info!("Bootstrapping application modules");
        for module in &self.modules {
            module.bootstrap(self).await?;
        }
        Ok(())
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }
}

pub struct ServiceProvider {
    pub app: App,
}

impl ServiceProvider {
    pub fn new(config: AppConfig) -> Self {
        Self { app: App::new(config) }
    }

    pub fn register<T: Send + Sync + 'static>(&mut self, service: T) -> &mut Self {
        self.app.register(service);
        self
    }

    pub fn register_module(&mut self, module: Box<dyn Module>) -> &mut Self {
        self.app.register_module(module);
        self
    }

    pub fn build(self) -> App {
        self.app
    }
}
