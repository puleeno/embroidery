use crate::module::{LuaModule, ModuleManifest, ModuleRegistry};
use embroidery_core::error::AppError;
use embroidery_core::extensions::{
    ExtensionMeta, ExtensionRegistry, LuaProviderDef, ModuleDef, PostTypeDef,
};
use embroidery_core::hooks::{FilterRegistry, HookRegistry};
use mlua::{Function, Lua, LuaSerdeExt, Table, Value};
use serde_json::Value as JsonValue;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;

/// Lua module runtime (Facade).
///
/// Exposes a controlled `embroidery` API to Lua modules so they can register:
/// - post types / products
/// - sales/payment/shipping/tax/billing/invoice/tax declaration providers
///
/// Design patterns used:
/// - Facade: `embroidery.*` is the single entrypoint for Lua modules
/// - Registry: registrations are stored in `ExtensionRegistry`
/// - Adapter: Lua provider definitions are normalized into Rust provider defs
pub struct LuaModuleRuntime {
    lua: Lua,
    hooks: Arc<HookRegistry>,
    filters: Arc<FilterRegistry>,
    extensions: Arc<ExtensionRegistry>,
}

impl LuaModuleRuntime {
    pub fn new(
        hooks: Arc<HookRegistry>,
        filters: Arc<FilterRegistry>,
        extensions: Arc<ExtensionRegistry>,
    ) -> Result<Self, AppError> {
        let lua = Lua::new();
        let runtime = Self {
            lua,
            hooks,
            filters,
            extensions,
        };
        runtime.install_globals()?;
        Ok(runtime)
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn extension_registry(&self) -> Arc<ExtensionRegistry> {
        self.extensions.clone()
    }

    pub fn load_modules_from_dir(&self, dir: &PathBuf) -> Result<usize, AppError> {
        let registry = ModuleRegistry::new();
        registry.load_from_dir(dir)?;
        let mut loaded = 0usize;
        for name in registry.list() {
            if let Some(module) = registry.get(&name) {
                self.load_module(&module)?;
                loaded += 1;
            }
        }
        info!("Loaded {} Lua module(s) from {:?}", loaded, dir);
        Ok(loaded)
    }

    pub fn load_module(&self, module: &LuaModule) -> Result<(), AppError> {
        let ctx = self.create_module_context(&module.manifest)?;

        // Prefer eval() so modules can `return M`; fallback to exec() for side-effect-only modules.
        let value: Value = match self
            .lua
            .load(&module.code)
            .set_name(module.manifest.entrypoint.as_str())
            .map_err(|e| AppError::Lua(format!("Lua chunk name error for '{}': {}", module.manifest.name, e)))?
            .eval::<Value>()
        {
            Ok(v) => v,
            Err(eval_err) => {
                self.lua
                    .load(&module.code)
                    .set_name(module.manifest.entrypoint.as_str())
                    .map_err(|e| AppError::Lua(format!("Lua chunk name error for '{}': {}", module.manifest.name, e)))?
                    .exec()
                    .map_err(|exec_err| {
                        AppError::Lua(format!(
                            "Failed to load Lua module '{}': eval error: {}; exec error: {}",
                            module.manifest.name, eval_err, exec_err
                        ))
                    })?;
                Value::Nil
            }
        };

        // If module returns a table, call register(ctx)/init(ctx) and store for dispatch.
        if let Value::Table(t) = value {
            self.store_module_table(&module.manifest.name, &t)?;
            self.call_optional_fn(&t, "register", ctx.clone())?;
            self.call_optional_fn(&t, "init", ctx)?;
        } else {
            // Fallback: global register(ctx)
            let globals = self.lua.globals();
            if let Ok(register) = globals.get::<_, Function>("register") {
                register.call::<_, ()>(ctx)?;
            }
        }

        // Register module metadata itself (if not already done by Lua code).
        let _ = self.extensions.register_module(ModuleDef {
            id: module.manifest.name.clone(),
            name: module.manifest.name.clone(),
            version: Some(module.manifest.version.clone()),
            description: module.manifest.description.clone(),
            author: module.manifest.author.clone(),
            capabilities: module.manifest.capabilities.clone(),
            settings: JsonValue::Null,
        });

        info!("Lua module loaded: {}", module.manifest.name);
        Ok(())
    }

    fn call_optional_fn(&self, table: &Table<'_>, name: &str, ctx: Table<'_>) -> Result<(), AppError> {
        match table.get::<_, Value>(name)? {
            Value::Function(f) => {
                f.call::<_, ()>(ctx)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn store_module_table(&self, module_name: &str, table: &Table<'_>) -> Result<(), AppError> {
        let modules: Table = self.lua.globals().get("__embroidery_modules")?;
        modules.set(module_name, table.clone())?;
        Ok(())
    }

    fn provider_def(&self, kind: &str, provider_id: &str) -> Option<LuaProviderDef> {
        match kind.trim().to_lowercase().as_str() {
            "payment" | "payment_gateway" | "payment_gateways" => self.extensions.get_payment_gateway(provider_id),
            "shipping" | "shipping_provider" | "shipping_providers" => self.extensions.get_shipping_provider(provider_id),
            "tax" | "tax_calculator" | "tax_calculators" => self.extensions.get_tax_calculator(provider_id),
            "billing" | "billing_provider" | "billing_providers" => self.extensions.get_billing_provider(provider_id),
            "invoice" | "invoice_provider" | "invoice_providers" => self.extensions.get_invoice_provider(provider_id),
            "tax_declaration" | "tax_declaration_provider" | "tax_declaration_providers" => {
                self.extensions.get_tax_declaration_provider(provider_id)
            }
            _ => None,
        }
    }

    /// Dispatch a provider action to a Lua module handler.
    /// Returns (module_name, handler_name, json_result).
    pub fn dispatch_provider(
        &self,
        kind: &str,
        provider_id: &str,
        action: &str,
        payload: JsonValue,
    ) -> Result<(String, String, JsonValue), AppError> {
        let provider = self.provider_def(kind, provider_id).ok_or_else(|| {
            AppError::not_found(format!("provider not found: kind='{}' id='{}'", kind, provider_id))
        })?;

        let handler_name = provider
            .handler(action)
            .map(|s| s.to_string())
            .unwrap_or_else(|| action.to_string());

        let modules: Table = self.lua.globals().get("__embroidery_modules")?;
        let module_table: Value = modules.get(provider.module.as_str())?;

        let lua_payload = self.lua.to_value(&payload).map_err(|e| AppError::Lua(e.to_string()))?;
        let meta = self.lua.create_table()?;
        meta.set("kind", kind)?;
        meta.set("provider_id", provider_id)?;
        meta.set("action", action)?;
        meta.set("module", provider.module.clone())?;
        meta.set("handler", handler_name.clone())?;

        let result: Value = match module_table {
            Value::Table(t) => {
                let handler: Value = t.get(handler_name.as_str())?;
                match handler {
                    Value::Function(f) => f.call((lua_payload, meta))?,
                    Value::Nil => {
                        return Err(AppError::not_found(format!(
                            "handler '{}' not found in Lua module '{}' (provider {}:{})",
                            handler_name, provider.module, kind, provider_id
                        )))
                    }
                    other => {
                        return Err(AppError::validation(format!(
                            "handler '{}' in module '{}' is not a function ({:?})",
                            handler_name, provider.module, other
                        )))
                    }
                }
            }
            Value::Nil => {
                // Fallback: global function with same handler name
                let globals = self.lua.globals();
                let handler: Value = globals.get(handler_name.as_str())?;
                match handler {
                    Value::Function(f) => f.call((lua_payload, meta))?,
                    _ => {
                        // Also try namespaced global: <module>.<handler>
                        let module_global: Value = globals.get(provider.module.as_str())?;
                        if let Value::Table(mt) = module_global {
                            let h: Value = mt.get(handler_name.as_str())?;
                            if let Value::Function(f) = h {
                                f.call((lua_payload, meta))?
                            } else {
                                return Err(AppError::not_found(format!(
                                    "Lua module '{}' not loaded for provider {}:{} and no handler '{}'",
                                    provider.module, kind, provider_id, handler_name
                                )));
                            }
                        } else {
                            return Err(AppError::not_found(format!(
                                "Lua module '{}' not loaded for provider {}:{} and no global handler '{}'",
                                provider.module, kind, provider_id, handler_name
                            )));
                        }
                    }
                }
            }
            _ => {
                return Err(AppError::internal(format!(
                    "invalid module registry entry for '{}'",
                    provider.module
                )))
            }
        };

        let json_result: JsonValue = self.lua.from_value(result).unwrap_or(JsonValue::Null);
        Ok((provider.module, handler_name, json_result))
    }

    fn create_module_context(&self, manifest: &ModuleManifest) -> Result<Table<'_>, AppError> {
        let ctx = self.lua.create_table()?;
        ctx.set("module_id", manifest.name.clone())?;
        ctx.set("module_name", manifest.name.clone())?;
        ctx.set("module_version", manifest.version.clone())?;
        ctx.set("embroidery", self.lua.globals().get::<_, Table>("embroidery")?)?;
        ctx.set("hooks", self.lua.globals().get::<_, Table>("hooks")?)?;
        Ok(ctx)
    }

    fn install_globals(&self) -> Result<(), AppError> {
        let embroidery = self.lua.create_table()?;
        self.install_module_api(&embroidery)?;
        self.install_post_type_api(&embroidery)?;
        self.install_provider_api(&embroidery)?;
        self.install_registry_api(&embroidery)?;

        self.lua.globals().set("embroidery", embroidery)?;
        // Registry of loaded module tables for handler dispatch.
        let modules = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_modules", modules)?;
        self.install_hooks_api()?;
        Ok(())
    }

    fn install_hooks_api(&self) -> Result<(), AppError> {
        let hooks_table = self.lua.create_table()?;
        // Minimal no-op bridge for now (real async Lua callback dispatch can be added later).
        let add_action = self
            .lua
            .create_function(|_, (_name, _handler, _priority): (String, Value, Option<i32>)| Ok(()))?;
        let add_filter = self
            .lua
            .create_function(|_, (_name, _handler, _priority): (String, Value, Option<i32>)| Ok(()))?;
        hooks_table.set("add_action", add_action.clone())?;
        hooks_table.set("add_hook", add_action)?;
        hooks_table.set("add_filter", add_filter)?;

        // Expose registry names for introspection/debugging.
        // Keep references so fields are considered used until real hook bridge is implemented.
        let _ = (&self.hooks, &self.filters);
        self.lua.globals().set("hooks", hooks_table)?;
        Ok(())
    }

    fn install_module_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        let extensions = self.extensions.clone();
        let register_module = self.lua.create_function(move |lua, def: Value| {
            let mut module_def: ModuleDef = lua.from_value(def).map_err(mlua::Error::external)?;
            if module_def.name.trim().is_empty() {
                module_def.name = module_def.id.clone();
            }
            extensions
                .register_module(module_def)
                .map_err(mlua::Error::external)?;
            Ok(true)
        })?;
        embroidery.set("register_module", register_module)?;
        Ok(())
    }

    fn install_post_type_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        let extensions = self.extensions.clone();
        let register_post_type = self.lua.create_function(move |lua, def: Value| {
            let post_type: PostTypeDef = lua.from_value(def).map_err(mlua::Error::external)?;
            extensions
                .register_post_type(post_type)
                .map_err(mlua::Error::external)?;
            Ok(true)
        })?;
        embroidery.set("register_post_type", register_post_type.clone())?;

        let extensions = self.extensions.clone();
        let register_product = self.lua.create_function(move |lua, def: Value| {
            let post_type: PostTypeDef = lua.from_value(def).map_err(mlua::Error::external)?;
            extensions
                .register_product(post_type)
                .map_err(mlua::Error::external)?;
            Ok(true)
        })?;
        embroidery.set("register_product", register_product)?;

        Ok(())
    }

    fn install_provider_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        self.install_provider_fn(embroidery, "register_payment_gateway", ProviderKind::Payment)?;
        self.install_provider_fn(embroidery, "register_payment_provider", ProviderKind::Payment)?;
        self.install_provider_fn(embroidery, "register_shipping_provider", ProviderKind::Shipping)?;
        self.install_provider_fn(embroidery, "register_tax_calculator", ProviderKind::Tax)?;
        self.install_provider_fn(embroidery, "register_billing_provider", ProviderKind::Billing)?;
        self.install_provider_fn(embroidery, "register_invoice_provider", ProviderKind::Invoice)?;
        self.install_provider_fn(
            embroidery,
            "register_tax_declaration_provider",
            ProviderKind::TaxDeclaration,
        )?;
        self.install_sales_api(embroidery)?;
        self.install_generic_extension_api(embroidery)?;
        Ok(())
    }

    fn install_provider_fn(&self, embroidery: &Table<'_>, name: &str, kind: ProviderKind) -> Result<(), AppError> {
        let extensions = self.extensions.clone();
        let func = self.lua.create_function(move |lua, def: Value| {
            let provider: LuaProviderDef = lua.from_value(def).map_err(mlua::Error::external)?;
            match kind {
                ProviderKind::Payment => extensions
                    .register_payment_gateway(provider)
                    .map_err(mlua::Error::external)?,
                ProviderKind::Shipping => extensions
                    .register_shipping_provider(provider)
                    .map_err(mlua::Error::external)?,
                ProviderKind::Tax => extensions
                    .register_tax_calculator(provider)
                    .map_err(mlua::Error::external)?,
                ProviderKind::Billing => extensions
                    .register_billing_provider(provider)
                    .map_err(mlua::Error::external)?,
                ProviderKind::Invoice => extensions
                    .register_invoice_provider(provider)
                    .map_err(mlua::Error::external)?,
                ProviderKind::TaxDeclaration => extensions
                    .register_tax_declaration_provider(provider)
                    .map_err(mlua::Error::external)?,
            }
            Ok(true)
        })?;
        embroidery.set(name, func)?;
        Ok(())
    }

    fn install_sales_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        // "Sales module" is modeled as a domain extension + optional post type(s) (e.g. order).
        let extensions = self.extensions.clone();
        let register_sales_module = self.lua.create_function(move |lua, def: Value| {
            let meta: ExtensionMeta = lua.from_value(def).map_err(mlua::Error::external)?;
            extensions
                .register_custom_extension("sales", meta)
                .map_err(mlua::Error::external)?;
            Ok(true)
        })?;
        embroidery.set("register_sales_module", register_sales_module)?;
        Ok(())
    }

    fn install_generic_extension_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        let extensions = self.extensions.clone();
        let register_extension = self.lua.create_function(move |lua, (kind, def): (String, Value)| {
            let meta: ExtensionMeta = lua.from_value(def).map_err(mlua::Error::external)?;
            extensions
                .register_custom_extension(&kind, meta)
                .map_err(mlua::Error::external)?;
            Ok(true)
        })?;
        embroidery.set("register_extension", register_extension)?;
        Ok(())
    }

    fn install_registry_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        let extensions = self.extensions.clone();
        let list_post_types = self.lua.create_function(move |lua, ()| {
            let items = extensions.list_post_types();
            lua.to_value(&items).map_err(mlua::Error::external)
        })?;
        embroidery.set("list_post_types", list_post_types)?;

        let extensions = self.extensions.clone();
        let list_modules = self.lua.create_function(move |lua, ()| {
            let items = extensions.list_modules();
            lua.to_value(&items).map_err(mlua::Error::external)
        })?;
        embroidery.set("list_modules", list_modules)?;

        let extensions = self.extensions.clone();
        let summary = self.lua.create_function(move |lua, ()| {
            let summary = extensions.summary();
            lua.to_value(&summary).map_err(mlua::Error::external)
        })?;
        embroidery.set("summary", summary)?;

        // Convenience lists for provider registries (useful for admin/debug APIs).
        let extensions = self.extensions.clone();
        embroidery.set(
            "list_payment_gateways",
            self.lua.create_function(move |lua, ()| {
                lua.to_value(&extensions.list_payment_gateways())
                    .map_err(mlua::Error::external)
            })?,
        )?;
        let extensions = self.extensions.clone();
        embroidery.set(
            "list_shipping_providers",
            self.lua.create_function(move |lua, ()| {
                lua.to_value(&extensions.list_shipping_providers())
                    .map_err(mlua::Error::external)
            })?,
        )?;
        let extensions = self.extensions.clone();
        embroidery.set(
            "list_tax_calculators",
            self.lua.create_function(move |lua, ()| {
                lua.to_value(&extensions.list_tax_calculators())
                    .map_err(mlua::Error::external)
            })?,
        )?;
        let extensions = self.extensions.clone();
        embroidery.set(
            "list_invoice_providers",
            self.lua.create_function(move |lua, ()| {
                lua.to_value(&extensions.list_invoice_providers())
                    .map_err(mlua::Error::external)
            })?,
        )?;
        let extensions = self.extensions.clone();
        embroidery.set(
            "list_tax_declaration_providers",
            self.lua.create_function(move |lua, ()| {
                lua.to_value(&extensions.list_tax_declaration_providers())
                    .map_err(mlua::Error::external)
            })?,
        )?;

        Ok(())
    }
}

#[derive(Clone, Copy)]
enum ProviderKind {
    Payment,
    Shipping,
    Tax,
    Billing,
    Invoice,
    TaxDeclaration,
}
