use embroidery_core::app::App;
use embroidery_core::error::AppError;
use embroidery_core::hooks::{FilterRegistry, HookRegistry};
use crate::module::LuaEngine;
use mlua::Lua;
use std::sync::Arc;

pub struct LuaHooks {
    engine: LuaEngine,
    app: Option<Arc<App>>,
}

impl LuaHooks {
    pub fn new(hooks: Arc<HookRegistry>, filters: Arc<FilterRegistry>) -> Result<Self, AppError> {
        let engine = LuaEngine::new(hooks, filters)?;
        Ok(Self {
            engine,
            app: None,
        })
    }

    pub fn with_app(mut self, app: Arc<App>) -> Self {
        self.app = Some(app);
        self
    }

    pub fn lua(&self) -> &Lua {
        self.engine.lua()
    }

    pub fn load_module(&self, module_code: &str) -> Result<(), AppError> {
        self.engine.exec(module_code)
    }

    pub fn register_module(&self, module: &crate::module::LuaModule) -> Result<(), AppError> {
        self.engine.register_module(module)
    }

    pub fn expose_runtime(&self) -> Result<(), AppError> {
        if let Some(app) = &self.app {
            let app_table = self.lua().create_table()?;
            app_table.set("debug", app.config().debug)?;
            app_table.set("port", app.config().port)?;
            self.lua().globals().set("app", app_table)?;
        }
        self.engine.expose_hooks_api()?;
        Ok(())
    }

    pub fn eval(&self, code: &str) -> Result<mlua::Value<'_>, AppError> {
        self.engine.eval(code)
    }
}
