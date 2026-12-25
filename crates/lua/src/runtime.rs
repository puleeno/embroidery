use crate::module::{LuaModule, ModuleManifest, ModuleRegistry};
use crate::oop::OOP_BOOTSTRAP;
use embroidery_core::error::AppError;
use embroidery_core::extensions::{
    ExtensionMeta, ExtensionRegistry, LuaProviderDef, ModuleDef, PostTypeDef,
};
use embroidery_core::hooks::{FilterRegistry, FilterWhen, HookRegistry};
use mlua::{Function, Lua, LuaSerdeExt, Table, TableExt, Value};
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;

/// Lua module runtime (Facade).
///
/// Exposes a controlled `embroidery` API plus a Lua OOP layer (`class`, `Object`,
/// `embroidery.oop.Module`, `embroidery.oop.Provider`, ...) so modules can dynamically
/// define classes and register:
/// - post types / products
/// - sales/payment/shipping/tax/billing/invoice/tax declaration providers
///
/// Design patterns used:
/// - Facade: `embroidery.*` is the single entrypoint for Lua modules
/// - Registry: registrations are stored in `ExtensionRegistry`
/// - Adapter: Lua provider definitions are normalized into Rust provider defs
/// - Prototype / Factory / Template Method: Lua OOP bootstrap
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

    /// Reload all Lua modules from a directory (clears previous OOP instances and hooks first).
    pub fn reload_modules_from_dir(&self, dir: &PathBuf) -> Result<usize, AppError> {
        self.clear_all_module_instances()?;
        self.reset_lua_callbacks()?;
        self.load_modules_from_dir(dir)
    }

    /// Clears Lua hook/filter tables and Rust-side external filter descriptors.
    fn reset_lua_callbacks(&self) -> Result<(), AppError> {
        let hooks_store = self.lua.create_table()?;
        let filters_store = self.lua.create_table()?;
        let globals = self.lua.globals();
        globals.set("__embroidery_hooks", hooks_store)?;
        globals.set("__embroidery_filters", filters_store)?;
        self.filters.clear_external("lua");
        Ok(())
    }

    /// Evaluate dynamic Lua script on the live runtime (hot scripting / OOP class registration).
    pub fn eval_code(&self, code: &str, name: &str) -> Result<JsonValue, AppError> {
        let _ = self
            .lua
            .globals()
            .set("__embroidery_active_module", name.to_string());
        let value: Value = self
            .lua
            .load(code)
            .set_name(name)
            .map_err(|e| AppError::Lua(format!("eval '{}': {}", name, e)))?
            .eval::<Value>()
            .map_err(|e| AppError::Lua(format!("eval '{}': {}", name, e)))?;
        let module_name = name.to_string();
        self.clear_module_instances(&module_name)?;
        let ctx = self.create_eval_context(&module_name)?;
        self.consume_oop_value(&value, Some(&module_name), Some(&ctx), 0)?;
        let _ = self.lua.globals().set("__embroidery_active_module", Value::Nil);
        Ok(self.value_to_json(&value))
    }

    pub fn oop_summary(&self) -> Result<JsonValue, AppError> {
        let classes: Vec<String> = self
            .lua
            .globals()
            .get::<_, Function>("class_list")?
            .call(())?;
        let instances: Table = self.lua.globals().get("__embroidery_instances")?;
        let mut items = Vec::new();
        // Alias keys exist for provider dispatch; report one entry per distinct instance.
        let mut seen: std::collections::HashSet<(String, String, String)> = std::collections::HashSet::new();
        let mut aliases: std::collections::HashMap<(String, String, String), Vec<String>> = std::collections::HashMap::new();
        for pair in instances.clone().pairs::<String, Value>() {
            let (key, value) = pair?;
            if let Value::Table(t) = value {
                let class_name: String = lua_class_name(&t).unwrap_or_else(|_| "Object".into());
                let id: Option<String> = t.get("id")?;
                let module_id: Option<String> = t.get("module_id")?;
                let dedup_key = (
                    module_id.clone().unwrap_or_default(),
                    class_name.clone(),
                    id.clone().unwrap_or_default(),
                );
                aliases.entry(dedup_key.clone()).or_default().push(key.clone());
                if seen.insert(dedup_key) {
                    items.push(serde_json::json!({
                        "key": key,
                        "class": class_name,
                        "id": id,
                        "name": t.get::<_, Option<String>>("name")?,
                        "module_id": module_id,
                    }));
                }
            }
        }
        for item in &mut items {
            let dedup_key = (
                item["module_id"].as_str().unwrap_or("").to_string(),
                item["class"].as_str().unwrap_or("").to_string(),
                item["id"].as_str().unwrap_or("").to_string(),
            );
            if let Some(keys) = aliases.get(&dedup_key) {
                item["aliases"] = serde_json::json!(keys.len());
            }
        }
        items.sort_by_key(|v| (
            v["module_id"].as_str().unwrap_or("").to_string(),
            v["class"].as_str().unwrap_or("").to_string(),
            v["id"].as_str().unwrap_or("").to_string(),
        ));
        Ok(serde_json::json!({
            "classes": classes,
            "instances": items,
        }))
    }

    /// Run Lua hook handlers registered through `hooks.add_action` / `Module:add_action`.
    pub fn run_lua_hook(&self, name: &str, payload: JsonValue) -> Result<JsonValue, AppError> {
        self.run_lua_callback_table("__embroidery_hooks", name, payload)
    }

    /// Run every Lua filter registered for `name` (legacy payload-only entrypoint).
    pub fn run_lua_filter(&self, name: &str, payload: JsonValue) -> Result<JsonValue, AppError> {
        let store: Table = self.lua.globals().get("__embroidery_filters")?;
        let Some(list) = self.value_as_table(store.get::<_, Value>(name)?) else {
            return Ok(payload);
        };
        let mut ordered: Vec<(i32, Arc<str>)> = Vec::new();
        for pair in list.pairs::<String, Value>() {
            let (_key, value) = pair?;
            if let Value::Table(entry) = value {
                let id: String = entry.get("id")?;
                let priority: i32 = entry.get("priority").unwrap_or(0);
                ordered.push((priority, Arc::from(id)));
            }
        }
        ordered.sort_by_key(|(priority, _)| *priority);
        let ids: Vec<Arc<str>> = ordered.into_iter().map(|(_, id)| id).collect();
        self.run_lua_filter_group(name, payload, serde_json::json!({}), &ids)
    }

    /// Run only the Lua filters selected by the Rust filter plan, in plan order.
    pub fn run_lua_filter_group(
        &self,
        name: &str,
        value: JsonValue,
        ctx: JsonValue,
        ids: &[Arc<str>],
    ) -> Result<JsonValue, AppError> {
        let store: Table = self.lua.globals().get("__embroidery_filters")?;
        let list = self.value_as_table(store.get::<_, Value>(name)?);
        let mut current = self.lua.to_value(&value)?;
        let ctx_lua = self.lua.to_value(&ctx)?;
        if let Some(list) = list {
            for id in ids {
                let entry = self.value_as_table(list.get::<_, Value>(id.as_ref())?);
                let Some(entry) = entry else { continue };
                let handler: Value = entry.get("handler")?;
                if let Value::Function(handler) = handler {
                    let next: Value = handler.call((current.clone(), ctx_lua.clone()))?;
                    if !matches!(next, Value::Nil) {
                        current = next;
                    }
                }
            }
        }
        self.lua
            .from_value(current)
            .map_err(|e| AppError::Lua(format!("filter '{}': {}", name, e)))
    }

    fn value_as_table<'a>(&self, value: Value<'a>) -> Option<Table<'a>> {
        match value {
            Value::Table(t) => Some(t),
            _ => None,
        }
    }

    fn run_lua_callback_table(
        &self,
        global: &str,
        name: &str,
        payload: JsonValue,
    ) -> Result<JsonValue, AppError> {
        let table: Table = self.lua.globals().get(global)?;
        let list: Option<Table> = table.get(name)?;
        let mut value = self.lua.to_value(&payload)?;
        if let Some(list) = list {
            for i in 1..=list.raw_len() {
                let entry: Table = list.get(i)?;
                let handler: Function = entry.get("handler")?;
                value = handler.call((value.clone(),))?;
            }
        }
        self.lua
            .from_value(value)
            .map_err(|e| AppError::Lua(format!("hook '{}': {}", name, e)))
    }

    pub fn load_module(&self, module: &LuaModule) -> Result<(), AppError> {
        self.clear_module_instances(&module.manifest.name)?;
        let _ = self
            .lua
            .globals()
            .set("__embroidery_active_module", module.manifest.name.clone());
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

        let mut oop_handled = false;
        if let Value::Table(t) = &value {
            let (is_class, is_instance) = self.value_kind(&value)?;
            if is_class || is_instance {
                // Module returns an OOP class or instance directly.
                self.consume_oop_value(&value, Some(&module.manifest.name), Some(&ctx), 0)?;
                oop_handled = true;
            } else {
                // Plain module table: scan nested classes/instances (M.providers, M.classes, ...).
                self.consume_oop_value(&value, Some(&module.manifest.name), Some(&ctx), 0)?;
                self.call_optional_fn(t, "register", ctx.clone())?;
                self.call_optional_fn(t, "init", ctx.clone())?;
            }
        } else if !matches!(value, Value::Nil) {
            self.consume_oop_value(&value, Some(&module.manifest.name), Some(&ctx), 0)?;
        }

        // Fallback: global register(ctx) for side-effect-only modules.
        let globals = self.lua.globals();
        if !oop_handled {
            if let Ok(register) = globals.get::<_, Function>("register") {
                register.call::<_, ()>(ctx.clone())?;
            }
        }
        if let Value::Table(t) = &value {
            self.store_module_table(&module.manifest.name, t)?;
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

        let _ = self.lua.globals().set("__embroidery_active_module", Value::Nil);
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

    fn value_kind(&self, value: &Value) -> Result<(bool, bool), AppError> {
        if let Value::Table(t) = value {
            let is_class: bool = self
                .lua
                .globals()
                .get::<_, Function>("is_class")?
                .call(t.clone())?;
            let is_instance: bool = self
                .lua
                .globals()
                .get::<_, Function>("is_instance")?
                .call(t.clone())?;
            Ok((is_class, is_instance))
        } else {
            Ok((false, false))
        }
    }

    fn clear_module_instances(&self, module_name: &str) -> Result<(), AppError> {
        let map: Table = self.lua.globals().get("__embroidery_module_instances")?;
        let keys: Option<Vec<String>> = map.get(module_name)?;
        let instances: Table = self.lua.globals().get("__embroidery_instances")?;
        for key in keys.unwrap_or_default() {
            instances.set(key.as_str(), Value::Nil)?;
        }
        map.set(module_name, Vec::<String>::new())?;
        Ok(())
    }

    fn clear_all_module_instances(&self) -> Result<(), AppError> {
        let map: Table = self.lua.globals().get("__embroidery_module_instances")?;
        let names: Vec<String> = map
            .clone()
            .pairs::<String, Value>()
            .map(|pair| pair.map(|(k, _)| k))
            .collect::<Result<_, _>>()?;
        for name in names {
            self.clear_module_instances(&name)?;
        }
        Ok(())
    }

    /// Walk a returned Lua value and register any OOP classes/instances found.
    fn consume_oop_value(
        &self,
        value: &Value,
        module_name: Option<&str>,
        ctx: Option<&Table<'_>>,
        depth: usize,
    ) -> Result<usize, AppError> {
        if depth > 3 {
            return Ok(0);
        }
        let (is_class, is_instance) = self.value_kind(value)?;
        if is_class || is_instance {
            if let Value::Table(t) = value {
                if is_class {
                    let inst: Table = match ctx {
                        Some(ctx) => t.call((ctx.clone(),))?,
                        None => t.call(())?,
                    };
                    self.bind_and_register_instance(&inst, module_name, ctx)?;
                } else {
                    self.bind_and_register_instance(t, module_name, ctx)?;
                }
                return Ok(1);
            }
        }
        if let Value::Table(t) = value {
            let mut count = 0;
            for pair in t.clone().pairs::<Value, Value>() {
                let (k, v) = pair?;
                if let Value::String(k) = k {
                    let name = k.to_str()?;
                    if matches!(name, "ctx" | "embroidery" | "hooks" | "oop" | "__class" | "__super") {
                        continue;
                    }
                }
                count += self.consume_oop_value(&v, module_name, ctx, depth + 1)?;
            }
            Ok(count)
        } else {
            Ok(0)
        }
    }

    fn bind_and_register_instance(
        &self,
        inst: &Table<'_>,
        module_name: Option<&str>,
        ctx: Option<&Table<'_>>,
    ) -> Result<(), AppError> {
        if let Some(ctx) = ctx {
            inst.set("ctx", ctx.clone())?;
            let class_name: String = lua_class_name(inst).unwrap_or_default();
            let current_module_id: Option<String> = inst.get("module_id")?;
            if current_module_id
                .as_deref()
                .map(|id| id.is_empty() || id == class_name)
                .unwrap_or(true)
            {
                inst.set("module_id", module_name.unwrap_or("runtime"))?;
            }
            if let Value::Function(register) = inst.get::<_, Value>("register")? {
                register.call::<_, Value>((inst.clone(), ctx.clone()))?;
            }
        }
        self.register_oop_instance(inst, module_name)?;
        Ok(())
    }

    fn register_oop_instance(
        &self,
        inst: &Table<'_>,
        module_name: Option<&str>,
    ) -> Result<String, AppError> {
        let class_name: String = lua_class_name(inst)?;
        let id: String = match inst.get::<_, Value>("id")? {
            Value::String(s) => s.to_str()?.to_string(),
            _ => class_name.clone(),
        };
        let module_id: String = match inst.get::<_, Value>("module_id")? {
            Value::String(s) => s.to_str()?.to_string(),
            _ => module_name.unwrap_or("runtime").to_string(),
        };
        let instances: Table = self.lua.globals().get("__embroidery_instances")?;
        let keys = vec![
            id.clone(),
            format!("{}:{}", module_id, id),
            format!("{}:{}", module_name.unwrap_or("runtime"), class_name),
        ];
        for key in &keys {
            instances.set(key.as_str(), inst.clone())?;
        }
        if let Some(module_name) = module_name {
            let map: Table = self.lua.globals().get("__embroidery_module_instances")?;
            let mut prev: Vec<String> = map.get::<_, Option<Vec<String>>>(module_name)?.unwrap_or_default();
            prev.extend(keys);
            map.set(module_name, prev)?;
        }
        Ok(id)
    }

    fn find_provider_instance(
        &self,
        provider: &LuaProviderDef,
        provider_id: &str,
    ) -> Result<Option<Table<'_>>, AppError> {
        let instances: Table = self.lua.globals().get("__embroidery_instances")?;
        let keys = vec![
            format!("{}:{}", provider.module, provider_id),
            provider_id.to_string(),
            provider.module.clone(),
        ];
        for key in keys {
            if let Value::Table(t) = instances.get::<_, Value>(key.as_str())? {
                return Ok(Some(t));
            }
        }
        for pair in instances.clone().pairs::<String, Value>() {
            let (_, value) = pair?;
            if let Value::Table(t) = value {
                let id: Option<String> = t.get("id")?;
                if id.as_deref() == Some(provider_id) {
                    return Ok(Some(t));
                }
            }
        }
        Ok(None)
    }

    /// Build a virtual provider definition from a registered OOP instance, so that
    /// providers created via dynamic `eval` (or without an explicit register call) are
    /// still dispatchable by `kind` + `provider_id`.
    fn provider_def_from_instance(
        &self,
        kind: &str,
        provider_id: &str,
    ) -> Result<Option<LuaProviderDef>, AppError> {
        let instances: Table = self.lua.globals().get("__embroidery_instances")?;
        let mut candidates: Vec<Table> = Vec::new();
        if let Value::Table(t) = instances.get::<_, Value>(provider_id)? {
            candidates.push(t);
        }
        for pair in instances.clone().pairs::<String, Value>() {
            let (_, value) = pair?;
            if let Value::Table(t) = value {
                let id: Option<String> = t.get("id")?;
                if id.as_deref() == Some(provider_id) {
                    candidates.push(t);
                }
            }
        }
        for inst in candidates {
            let expected = match kind.trim().to_lowercase().as_str() {
                "payment" | "payment_gateway" | "payment_gateways" => "PaymentProvider",
                "shipping" | "shipping_provider" | "shipping_providers" => "ShippingProvider",
                "tax" | "tax_calculator" | "tax_calculators" => "TaxProvider",
                "billing" | "billing_provider" | "billing_providers" => "BillingProvider",
                "invoice" | "invoice_provider" | "invoice_providers" => "InvoiceProvider",
                "tax_declaration" | "tax_declaration_provider" | "tax_declaration_providers" => {
                    "TaxDeclarationProvider"
                }
                "sales" | "sales_module" | "sales_modules" => "SalesModule",
                _ => return Ok(None),
            };
            let is_a: bool = inst
                .get::<_, Value>("is_a")
                .ok()
                .and_then(|v| match v {
                    Value::Function(_) => inst
                        .call_method::<_, _, bool>("is_a", (expected,))
                        .ok(),
                    _ => None,
                })
                .unwrap_or(false);
            if is_a {
                let module = inst
                    .get::<_, Option<String>>("module_id")?
                    .unwrap_or_else(|| "runtime".into());
                return Ok(Some(LuaProviderDef {
                    id: provider_id.to_string(),
                    name: inst
                        .get::<_, Option<String>>("name")?
                        .unwrap_or_else(|| provider_id.to_string()),
                    module,
                    kind: kind.trim().to_lowercase(),
                    handlers: BTreeMap::new(),
                    settings: JsonValue::Null,
                    enabled: true,
                }));
            }
        }
        Ok(None)
    }

    fn provider_def(&self, kind: &str, provider_id: &str) -> Result<Option<LuaProviderDef>, AppError> {
        if let Some(def) = self.provider_def_by_kind(kind, provider_id) {
            return Ok(Some(def));
        }
        self.provider_def_from_instance(kind, provider_id)
    }

    fn provider_def_by_kind(&self, kind: &str, provider_id: &str) -> Option<LuaProviderDef> {
        match kind.trim().to_lowercase().as_str() {
            "payment" | "payment_gateway" | "payment_gateways" => self.extensions.get_payment_gateway(provider_id),
            "shipping" | "shipping_provider" | "shipping_providers" => self.extensions.get_shipping_provider(provider_id),
            "tax" | "tax_calculator" | "tax_calculators" => self.extensions.get_tax_calculator(provider_id),
            "billing" | "billing_provider" | "billing_providers" => self.extensions.get_billing_provider(provider_id),
            "invoice" | "invoice_provider" | "invoice_providers" => self.extensions.get_invoice_provider(provider_id),
            "tax_declaration" | "tax_declaration_provider" | "tax_declaration_providers" => {
                self.extensions.get_tax_declaration_provider(provider_id)
            }
            "sales" | "sales_module" | "sales_modules" => self
                .extensions
                .get_custom_extension("sales", provider_id)
                .map(|meta| LuaProviderDef {
                    id: meta.id.clone(),
                    name: meta.name.clone(),
                    module: meta.module.clone().unwrap_or_else(|| "sales".into()),
                    kind: "sales".into(),
                    handlers: BTreeMap::new(),
                    settings: meta.settings.clone(),
                    enabled: meta.enabled,
                }),
            _ => None,
        }
    }

    /// Dispatch a provider action to a Lua OOP instance or a flat module handler.
    /// Returns (module_name, handler_name, json_result).
    pub fn dispatch_provider(
        &self,
        kind: &str,
        provider_id: &str,
        action: &str,
        payload: JsonValue,
    ) -> Result<(String, String, JsonValue), AppError> {
        let provider = self
            .provider_def(kind, provider_id)?
            .ok_or_else(|| {
                AppError::not_found(format!(
                    "provider not found: kind='{}' id='{}'",
                    kind, provider_id
                ))
            })?;

        let lua_payload = self.lua.to_value(&payload).map_err(|e| AppError::Lua(e.to_string()))?;
        let meta = self.lua.create_table()?;
        meta.set("kind", kind)?;
        meta.set("provider_id", provider_id)?;
        meta.set("action", action)?;
        meta.set("module", provider.module.clone())?;

        // 1) OOP instance dispatch (Template Method: Provider:dispatch)
        if let Some(inst) = self.find_provider_instance(&provider, provider_id)? {
            let handler_name = match provider.handler(action) {
                Some(h) => h.to_string(),
                None => {
                    let resolved: Option<String> = match inst.get::<_, Value>("handler_for")? {
                        Value::Function(f) => f.call((inst.clone(), action.to_string())).ok(),
                        _ => None,
                    };
                    resolved.unwrap_or_else(|| format!("on_{}", action.replace('-', "_")))
                }
            };
            let class_name: String = lua_class_name(&inst)?;
            meta.set("handler", handler_name.clone())?;
            meta.set("instance_class", class_name)?;

            let result: Value = match inst.get::<_, Value>("dispatch")? {
                Value::Function(dispatch) => {
                    dispatch.call((inst.clone(), action.to_string(), lua_payload, meta))?
                }
                _ => match inst.get::<_, Value>(handler_name.as_str())? {
                    Value::Function(f) => f.call((inst.clone(), lua_payload, meta))?,
                    _ => {
                        return Err(AppError::not_found(format!(
                            "OOP handler '{}' not found in provider {}:{}",
                            handler_name, kind, provider_id
                        )))
                    }
                },
            };
            let module = inst
                .get::<_, Option<String>>("module_id")?
                .unwrap_or_else(|| provider.module.clone());
            return Ok((module, handler_name, self.value_to_json(&result)));
        }

        // 2) Flat module function dispatch (legacy compatibility)
        let handler_name = provider
            .handler(action)
            .map(|s| s.to_string())
            .unwrap_or_else(|| action.to_string());
        meta.set("handler", handler_name.clone())?;

        let modules: Table = self.lua.globals().get("__embroidery_modules")?;
        let module_table: Value = modules.get(provider.module.as_str())?;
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
                let globals = self.lua.globals();
                let handler: Value = globals.get(handler_name.as_str())?;
                match handler {
                    Value::Function(f) => f.call((lua_payload, meta))?,
                    _ => {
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

        Ok((provider.module, handler_name, self.value_to_json(&result)))
    }

    fn value_to_json(&self, value: &Value) -> JsonValue {
        self.lua
            .from_value(value.clone())
            .unwrap_or_else(|_| match value {
                Value::Nil => JsonValue::Null,
                Value::Boolean(b) => JsonValue::Bool(*b),
                Value::Integer(i) => serde_json::json!(i),
                Value::Number(n) => serde_json::json!(n),
                Value::String(s) => JsonValue::String(s.to_string_lossy().to_string()),
                Value::Table(_) => serde_json::json!({ "lua_type": "table" }),
                Value::Function(_) => serde_json::json!({ "lua_type": "function" }),
                Value::Thread(_) => serde_json::json!({ "lua_type": "thread" }),
                Value::UserData(_) => serde_json::json!({ "lua_type": "userdata" }),
                Value::LightUserData(_) => serde_json::json!({ "lua_type": "lightuserdata" }),
                Value::Error(e) => serde_json::json!({ "lua_error": e.to_string() }),
            })
    }

    fn create_eval_context(&self, name: &str) -> Result<Table<'_>, AppError> {
        let ctx = self.lua.create_table()?;
        ctx.set("module_id", name)?;
        ctx.set("module_name", name)?;
        ctx.set("embroidery", self.lua.globals().get::<_, Table>("embroidery")?)?;
        ctx.set("hooks", self.lua.globals().get::<_, Table>("hooks")?)?;
        Ok(ctx)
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
        self.install_oop_api(&embroidery)?;
        self.install_post_type_api(&embroidery)?;
        self.install_provider_api(&embroidery)?;
        self.install_registry_api(&embroidery)?;

        self.lua.globals().set("embroidery", embroidery)?;
        let modules = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_modules", modules)?;
        let instances = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_instances", instances)?;
        let module_instances = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_module_instances", module_instances)?;
        self.install_hooks_api()?;

        // Install Lua OOP core + platform base classes after the facade/hooks exist.
        self.lua
            .load(OOP_BOOTSTRAP)
            .set_name("embroidery_oop_bootstrap")
            .map_err(|e| AppError::Lua(format!("OOP bootstrap error: {}", e)))?
            .exec()?;
        Ok(())
    }

    fn install_hooks_api(&self) -> Result<(), AppError> {
        let hooks_table = self.lua.create_table()?;
        let add_action = self.lua.create_function(
            |lua, (name, handler, options): (String, Value, Option<Value>)| -> Result<bool, mlua::Error> {
                let priority = parse_priority(lua, options)?;
                register_lua_callback(lua, "__embroidery_hooks", &name, handler, priority)
            },
        )?;
        let filters_registry = self.filters.clone();
        let add_filter = self.lua.create_function(
            move |lua, (name, handler, options): (String, Value, Option<Value>)| -> Result<bool, mlua::Error> {
                register_lua_filter(lua, &filters_registry, &name, handler, options)
            },
        )?;
        hooks_table.set("add_action", add_action.clone())?;
        hooks_table.set("add_hook", add_action)?;
        hooks_table.set("add_filter", add_filter)?;

        let hook_store = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_hooks", hook_store)?;
        let filter_store = self.lua.create_table()?;
        self.lua.globals().set("__embroidery_filters", filter_store)?;
        self.lua.globals().set("hooks", hooks_table)?;

        // Keep Rust hook registries available for introspection.
        let _ = &self.hooks;
        Ok(())
    }

    fn install_oop_api(&self, embroidery: &Table<'_>) -> Result<(), AppError> {
        let register_instance = self.lua.create_function(
            |lua, (inst, key): (Value, Option<String>)| -> Result<String, mlua::Error> {
                let t = match inst {
                    Value::Table(t) => t,
                    _ => return Err(mlua::Error::RuntimeError("register_instance expects a Lua OOP object".into())),
                };
                let is_inst: bool = lua.globals().get::<_, Function>("is_instance")?.call(t.clone())?;
                if !is_inst {
                    return Err(mlua::Error::RuntimeError(
                        "register_instance expects an object created by a class(...)".into(),
                    ));
                }
                let class_name: String = lua_class_name(&t)?;
                let id: String = match t.get::<_, Value>("id")? {
                    Value::String(s) => s.to_str()?.to_string(),
                    _ => class_name,
                };
                let key = key.unwrap_or(id);
                let instances: Table = lua.globals().get("__embroidery_instances")?;
                instances.set(key.as_str(), t)?;
                Ok(key)
            },
        )?;
        embroidery.set("register_instance", register_instance)?;

        let list_instances = self.lua.create_function(|lua, ()| -> Result<Vec<String>, mlua::Error> {
            let instances: Table = lua.globals().get("__embroidery_instances")?;
            let mut keys: Vec<String> = instances
                .clone()
                .pairs::<String, Value>()
                .map(|pair| pair.map(|(k, _)| k))
                .collect::<Result<_, _>>()?;
            keys.sort();
            Ok(keys)
        })?;
        embroidery.set("list_instances", list_instances)?;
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

fn lua_class_name(table: &Table<'_>) -> Result<String, mlua::Error> {
    table.call_method("class_name", ())
}

fn register_lua_callback(
    lua: &Lua,
    global: &str,
    name: &str,
    handler: Value,
    priority: i32,
) -> Result<bool, mlua::Error> {
    if matches!(handler, Value::Nil) {
        return Ok(false);
    }
    let store: Table = lua.globals().get(global)?;
    let list: Table = match store.get::<_, Value>(name)? {
        Value::Table(t) => t,
        _ => {
            let t = lua.create_table()?;
            store.set(name, t.clone())?;
            t
        }
    };
    let entry = lua.create_table()?;
    entry.set("priority", priority)?;
    entry.set("handler", handler)?;
    list.set(list.raw_len() + 1, entry)?;
    Ok(true)
}

fn parse_priority(_lua: &Lua, options: Option<Value>) -> Result<i32, mlua::Error> {
    match options {
        None | Some(Value::Nil) => Ok(0),
        Some(Value::Integer(value)) => Ok(value as i32),
        Some(Value::Number(value)) => Ok(value as i32),
        Some(Value::Table(table)) => Ok(table.get::<_, Option<i32>>("priority")?.unwrap_or(0)),
        _ => Ok(0),
    }
}

fn parse_filter_options(lua: &Lua, options: Option<Value>) -> Result<(i32, FilterWhen), mlua::Error> {
    match options {
        None | Some(Value::Nil) => Ok((0, FilterWhen::default())),
        Some(Value::Integer(value)) => Ok((value as i32, FilterWhen::default())),
        Some(Value::Number(value)) => Ok((value as i32, FilterWhen::default())),
        Some(Value::Table(table)) => {
            let priority = table.get::<_, Option<i32>>("priority")?.unwrap_or(0);
            let when_value: Value = table.get("when")?;
            let when = match when_value {
                Value::Nil => lua
                    .from_value::<FilterWhen>(Value::Table(table.clone()))
                    .unwrap_or_default(),
                other => lua.from_value::<FilterWhen>(other).unwrap_or_default(),
            };
            Ok((priority, when))
        }
        _ => Ok((0, FilterWhen::default())),
    }
}

fn register_lua_filter(
    lua: &Lua,
    registry: &Arc<FilterRegistry>,
    name: &str,
    handler: Value,
    options: Option<Value>,
) -> Result<bool, mlua::Error> {
    if matches!(handler, Value::Nil) {
        return Ok(false);
    }
    let (priority, when) = parse_filter_options(lua, options)?;
    let module: Option<String> = lua
        .globals()
        .get::<_, Option<String>>("__embroidery_active_module")
        .unwrap_or(None);
    let id = registry.register_external("lua", name, module.as_deref(), priority, when);

    let store: Table = lua.globals().get("__embroidery_filters")?;
    let list: Table = match store.get::<_, Value>(name)? {
        Value::Table(t) => t,
        _ => {
            let t = lua.create_table()?;
            store.set(name, t.clone())?;
            t
        }
    };
    let entry = lua.create_table()?;
    entry.set("id", id.as_ref())?;
    entry.set("priority", priority)?;
    entry.set("module", module.unwrap_or_default())?;
    entry.set("handler", handler)?;
    list.set(id.as_ref(), entry)?;
    Ok(true)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oop::{LuaClass, LuaObject};

    fn runtime() -> LuaModuleRuntime {
        LuaModuleRuntime::new(
            Arc::new(HookRegistry::new()),
            Arc::new(FilterRegistry::new()),
            Arc::new(ExtensionRegistry::new()),
        )
        .unwrap()
    }

    #[test]
    fn oop_inheritance_mixin_and_super() {
        let rt = runtime();
        let value = rt
            .eval_code(
                r#"
                local Mixin = { shout = function(self, s) return string.upper(s) end }
                local Base = class("Base")
                function Base:init(name) self.name = name end
                function Base:describe() return "base:" .. self.name end

                local Child = class("Child", Base)
                Child:include(Mixin)
                function Child:describe()
                  return "child:" .. self.name .. "/" .. self:super_method("describe")(self)
                end

                local c = Child("demo")
                return {
                  name = c.name,
                  desc = c:describe(),
                  shout = c:shout("ok"),
                  is_child = c:is_a("Child"),
                  is_base = c:is_a("Base"),
                  is_object = c:is_a("Object"),
                  ancestors = c:ancestors(),
                }
                "#,
                "test_inheritance.lua",
            )
            .unwrap();
        assert_eq!(value["name"], "demo");
        assert_eq!(value["desc"], "child:demo/base:demo");
        assert_eq!(value["shout"], "OK");
        assert_eq!(value["is_child"], true);
        assert_eq!(value["is_base"], true);
        assert_eq!(value["is_object"], true);
        assert_eq!(value["ancestors"], serde_json::json!(["Child", "Base", "Object"]));
    }

    #[test]
    fn rust_class_and_object_handles() {
        let rt = runtime();
        let cls = LuaClass::extending("RustChild", "Object");
        cls.register(rt.lua()).unwrap();
        cls.define_method(rt.lua(), "greet", |_lua, args| {
            let mut iter = args.iter();
            let _self = iter.next();
            let who = match iter.next() {
                Some(Value::String(s)) => s.to_str()?.to_string(),
                _ => "world".into(),
            };
            Ok(mlua::MultiValue::from_iter(vec![Value::String(
                _lua.create_string(&format!("hello {}", who))?,
            )]))
        })
        .unwrap();
        let obj: LuaObject<'_> = cls.instantiate(rt.lua(), Value::Nil).unwrap();
        obj.set(rt.lua(), "tag", "x").unwrap();
        let tag: String = obj.get(rt.lua(), "tag").unwrap();
        assert_eq!(tag, "x");
        assert_eq!(obj.class_name().unwrap(), "RustChild");
        assert!(obj.is_a("Object").unwrap());
        let result = obj
            .call_method(
                rt.lua(),
                "greet",
                vec![Value::String(rt.lua().create_string("lua").unwrap())],
            )
            .unwrap();
        assert!(matches!(result, Value::String(s) if s.to_str().unwrap() == "hello lua"));
    }

    #[test]
    fn dynamic_oop_provider_dispatch_and_hooks() {
        let rt = runtime();
        rt.eval_code(
            r#"
            local Gateway = class("TestGateway", embroidery.oop.PaymentProvider)
            Gateway.id = "test_gateway"
            Gateway.name = "Test Gateway"
            function Gateway:create_intent(p, meta)
              return { ok = true, amount = p.amount, cls = self:class_name(), handler = meta.handler }
            end
            hooks.add_action("order.created", function(payload)
              payload.touched = true
              return payload
            end)
            return Gateway()
            "#,
            "test_gateway.lua",
        )
        .unwrap();

        let (module, handler, result) = rt
            .dispatch_provider(
                "payment",
                "test_gateway",
                "create_intent",
                serde_json::json!({ "amount": 42 }),
            )
            .unwrap();
        assert_eq!(module, "test_gateway.lua");
        assert_eq!(handler, "create_intent");
        assert_eq!(result["ok"], true);
        assert_eq!(result["amount"], 42);
        assert_eq!(result["cls"], "TestGateway");

        let hook = rt
            .run_lua_hook("order.created", serde_json::json!({ "id": 1 }))
            .unwrap();
        assert_eq!(hook["touched"], true);
    }
}
