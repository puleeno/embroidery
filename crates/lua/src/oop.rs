use mlua::{Function, Lua, MultiValue, Table, TableExt, Value};

/// Lua 5.1 / LuaJIT compatible OOP bootstrap.
///
/// Provides:
/// - `class(name, parent)` / `Object` (prototype inheritance, mixins, constructors, introspection)
/// - `embroidery.oop` base classes for dynamic module scripting:
///   `Module`, `Provider`, `PaymentProvider`, `ShippingProvider`, `TaxProvider`,
///   `BillingProvider`, `InvoiceProvider`, `TaxDeclarationProvider`, `SalesModule`,
///   `PostTypeModule`, `ProductModule`.
///
/// Patterns: Prototype (metatable chain), Factory (`class(...)` -> constructor),
/// Template Method (`Provider:register` / `Provider:dispatch`), Mixin (`Object:include`).
pub const OOP_BOOTSTRAP: &str = r#"
local _G = _G
local rawget, rawset, setmetatable, type, pairs, error, tostring = rawget, rawset, setmetatable, type, pairs, error, tostring
local table_insert, table_sort = table.insert, table.sort

-- ============================================================
-- Core OOP: Object + class()
-- ============================================================
local classes = {}

local Object = {}
classes["Object"] = Object
Object.__cname = "Object"
Object.__is_class = true
Object.__super = nil
Object.__index = Object

local function find_method(cls, name)
  while cls do
    local fn = rawget(cls, name)
    if type(fn) == "function" then return fn end
    cls = rawget(cls, "__super")
  end
  return nil
end

local function instantiate(cls, ...)
  local inst = setmetatable({ __class = cls }, {
    __index = cls,
    __tostring = function(self) return "<" .. self:class_name() .. ">" end,
  })
  local init = find_method(cls, "init")
  if init then init(inst, ...) end
  return inst
end

function Object:new(...)
  return instantiate(self.__class or self, ...)
end

function Object:init() end

function Object:class()
  return rawget(self, "__class") or self
end

function Object:class_name()
  return rawget(self:class(), "__cname") or "Object"
end

function Object:is_a(name)
  local cls = self:class()
  while cls do
    if rawget(cls, "__cname") == name then return true end
    cls = rawget(cls, "__super")
  end
  return false
end

function Object:method(name)
  return find_method(self:class(), name)
end

function Object:super_method(name)
  local parent = rawget(self:class(), "__super")
  local fn = find_method(parent, name)
  if not fn then error("super method not found: " .. tostring(name), 2) end
  return fn
end

function Object:to_table()
  local out = {}
  for k, v in pairs(self) do
    if type(k) == "string" and k:sub(1, 2) ~= "__" and type(v) ~= "function" then
      out[k] = v
    end
  end
  return out
end

function Object:extend(name)
  return class(name, self)
end

function Object:include(mixin)
  local cls = self.__class or self
  assert(type(mixin) == "table", "mixin must be a table")
  for k, v in pairs(mixin) do
    if type(k) == "string" and k:sub(1, 2) ~= "__" and rawget(cls, k) == nil then
      rawset(cls, k, v)
    end
  end
  return cls
end

function Object:define(name, fn)
  local cls = self.__class or self
  assert(type(fn) == "function", "method must be a function")
  rawset(cls, name, fn)
  return cls
end

function Object:methods()
  local cls = self.__class or self
  local seen, out = {}, {}
  while cls do
    for k, v in pairs(cls) do
      if type(k) == "string" and type(v) == "function" and not seen[k] then
        seen[k] = true
        table_insert(out, k)
      end
    end
    cls = rawget(cls, "__super")
  end
  table_sort(out)
  return out
end

function Object:ancestors()
  local out = {}
  local cls = self:class()
  while cls do
    table_insert(out, rawget(cls, "__cname") or "?")
    cls = rawget(cls, "__super")
  end
  return out
end

function class(name, parent)
  assert(type(name) == "string" and name ~= "", "class name is required")
  parent = parent or Object
  if type(parent) == "string" then
    assert(classes[parent], "parent class not found: " .. parent)
    parent = classes[parent]
  end
  assert(type(parent) == "table" and rawget(parent, "__is_class"), "parent must be a class")

  local cls = {
    __cname = name,
    __super = parent,
    __is_class = true,
  }
  cls.__index = cls
  setmetatable(cls, {
    __index = parent,
    __call = function(_, ...) return instantiate(cls, ...) end,
    __tostring = function() return "class " .. name end,
  })
  classes[name] = cls
  return cls
end

function is_class(v)
  return type(v) == "table" and rawget(v, "__is_class") == true
end

function is_instance(v)
  return type(v) == "table" and is_class(rawget(v, "__class"))
end

function class_of(name)
  return classes[name]
end

function class_list()
  local out = {}
  for name in pairs(classes) do table_insert(out, name) end
  table_sort(out)
  return out
end

_G.class = class
_G.Object = Object
_G.is_class = is_class
_G.is_instance = is_instance
_G.class_of = class_of
_G.class_list = class_list

-- ============================================================
-- Dynamic module scripting base classes
-- ============================================================
local embroidery = _G.embroidery
local hooks = _G.hooks

local Module = class("Module", Object)
function Module:init(ctx)
  Object.init(self)
  self.ctx = ctx or {}
  self.module_id = self.ctx.module_id or rawget(self, "module_id") or self:class_name()
  self.config = self.ctx.config or rawget(self, "config") or {}
end
function Module:register() return true end
function Module:boot() end
function Module:shutdown() end
function Module:register_post_type(def)
  def.module = def.module or self.module_id
  return embroidery.register_post_type(def)
end
function Module:register_product(def)
  def.module = def.module or self.module_id
  return embroidery.register_product(def)
end
function Module:register_extension(kind, def)
  def.module = def.module or self.module_id
  return embroidery.register_extension(kind, def)
end
function Module:add_action(name, fn, priority)
  return hooks.add_action(name, fn, priority)
end
function Module:add_filter(name, fn, priority)
  return hooks.add_filter(name, fn, priority)
end

local Provider = class("Provider", Module)
Provider.kind = "custom"
Provider.register_key = nil
Provider.handlers = {}
function Provider:init(ctx)
  Module.init(self, ctx)
  self.id = rawget(self, "id") or rawget(self:class(), "id") or self:class_name()
  self.name = rawget(self, "name") or rawget(self:class(), "name") or self.id
  self.handlers = self.handlers or rawget(self:class(), "handlers") or {}
  local enabled = rawget(self, "enabled")
  if enabled == nil then enabled = rawget(self:class(), "enabled") end
  self.enabled = (enabled ~= false)
end
function Provider:provider_def()
  return {
    id = self.id,
    name = self.name,
    module = self.module_id,
    kind = self.kind,
    handlers = self.handlers,
    settings = self.settings or rawget(self:class(), "settings") or {},
    enabled = self.enabled,
  }
end
function Provider:register()
  assert(self.register_key, "Provider.register_key is required for " .. self:class_name())
  local fn = embroidery["register_" .. self.register_key]
  assert(type(fn) == "function", "unknown provider registration: " .. tostring(self.register_key))
  return fn(self:provider_def())
end
function Provider:handler_for(action)
  local explicit = self.handlers[action]
  if explicit then return explicit end
  local normalized = action:gsub("%-", "_")
  if self.handlers[normalized] then return self.handlers[normalized] end
  return "on_" .. normalized
end
function Provider:dispatch(action, payload, meta)
  local name = self:handler_for(action)
  local fn = self:method(name)
  if type(fn) ~= "function" then fn = self:method(action) end
  if type(fn) ~= "function" then
    error("handler '" .. tostring(name) .. "' not implemented in " .. self:class_name(), 2)
  end
  return fn(self, payload, meta or {})
end

local function define_provider(name, kind, register_key, actions)
  local cls = class(name, Provider)
  cls.kind = kind
  cls.register_key = register_key
  local map = {}
  for _, action in ipairs(actions) do map[action] = action end
  cls.handlers = map
  return cls
end

local PaymentProvider = define_provider("PaymentProvider", "payment", "payment_gateway", {
  "create_intent", "capture", "refund", "verify_webhook",
})
local ShippingProvider = define_provider("ShippingProvider", "shipping", "shipping_provider", {
  "quote_rates", "create_shipment", "track", "cancel",
})
local TaxProvider = define_provider("TaxProvider", "tax", "tax_calculator", {
  "calculate", "validate_tax_id",
})
local BillingProvider = define_provider("BillingProvider", "billing", "billing_provider", {
  "prepare_invoice_data", "issue_invoice",
})
local InvoiceProvider = define_provider("InvoiceProvider", "invoice", "invoice_provider", {
  "next_number", "render",
})
local TaxDeclarationProvider = define_provider("TaxDeclarationProvider", "tax_declaration", "tax_declaration_provider", {
  "collect_period", "build_report", "submit",
})

local SalesModule = class("SalesModule", Provider)
SalesModule.kind = "sales"
SalesModule.handlers = {}
function SalesModule:register()
  return embroidery.register_sales_module({
    id = self.id,
    name = self.name,
    description = self.description,
    module = self.module_id,
    version = self.version,
    enabled = self.enabled,
    settings = self.settings or {},
  })
end

local PostTypeModule = class("PostTypeModule", Module)
function PostTypeModule:register()
  local def = self.post_type or {}
  def.module = def.module or self.module_id
  return embroidery.register_post_type(def)
end

local ProductModule = class("ProductModule", PostTypeModule)
function ProductModule:register()
  local def = self.post_type or {}
  def.module = def.module or self.module_id
  return embroidery.register_product(def)
end

embroidery.oop = {
  classes = classes,
  class = class,
  Object = Object,
  Module = Module,
  Provider = Provider,
  PaymentProvider = PaymentProvider,
  ShippingProvider = ShippingProvider,
  TaxProvider = TaxProvider,
  BillingProvider = BillingProvider,
  InvoiceProvider = InvoiceProvider,
  TaxDeclarationProvider = TaxDeclarationProvider,
  SalesModule = SalesModule,
  PostTypeModule = PostTypeModule,
  ProductModule = ProductModule,
  class_of = class_of,
  class_list = class_list,
  instances = function() return embroidery.list_instances() end,
  is_class = is_class,
  is_instance = is_instance,
}
_G.EmbroideryOOP = embroidery.oop
"#;

/// Rust-side handle to a Lua class created by `class(name, parent)`.
#[derive(Debug, Clone)]
pub struct LuaClass {
    name: String,
    parent: Option<String>,
}

impl LuaClass {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            parent: None,
        }
    }

    pub fn extending(name: &str, parent: &str) -> Self {
        Self {
            name: name.to_string(),
            parent: Some(parent.to_string()),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Ensure the class exists in the Lua globals registry.
    pub fn register(&self, lua: &Lua) -> Result<(), mlua::Error> {
        if self.parent.is_some() && self.class_table(lua).is_ok() {
            return Ok(());
        }
        let class_fn: Function = lua.globals().get("class")?;
        match &self.parent {
            Some(parent) => {
                let _: Value = class_fn.call((self.name.clone(), parent.clone()))?;
            }
            None => {
                let _: Value = class_fn.call(self.name.clone())?;
            }
        }
        Ok(())
    }

    pub fn class_table<'lua>(&self, lua: &'lua Lua) -> Result<Table<'lua>, mlua::Error> {
        let oop: Table = lua.globals().get("EmbroideryOOP")?;
        let classes: Table = oop.get("classes")?;
        match classes.get::<_, Value>(self.name.as_str())? {
            Value::Table(t) => Ok(t),
            _ => Err(mlua::Error::RuntimeError(format!(
                "Lua class '{}' is not registered",
                self.name
            ))),
        }
    }

    /// Define a Rust-backed method on the Lua class (args include `self` as first value).
    pub fn define_method<'lua, F>(
        &self,
        lua: &'lua Lua,
        method: &str,
        func: F,
    ) -> Result<(), mlua::Error>
    where
        F: Fn(&'lua Lua, MultiValue<'lua>) -> mlua::Result<MultiValue<'lua>> + 'static,
    {
        self.register(lua)?;
        let wrapped = lua.create_function(move |lua, args: MultiValue| func(lua, args))?;
        self.class_table(lua)?.set(method, wrapped)
    }

    pub fn instantiate<'lua>(
        &self,
        lua: &'lua Lua,
        args: Value<'lua>,
    ) -> Result<LuaObject<'lua>, mlua::Error> {
        self.register(lua)?;
        let cls = self.class_table(lua)?;
        let instance: Table<'lua> = if matches!(args, Value::Nil) {
            cls.call(())?
        } else {
            cls.call(args)?
        };
        Ok(LuaObject::from_table(instance))
    }
}

/// Rust-side handle to a Lua OOP instance.
#[derive(Clone, Debug)]
pub struct LuaObject<'lua> {
    table: Table<'lua>,
}

impl<'lua> LuaObject<'lua> {
    pub fn new(
        lua: &'lua Lua,
        class_name: &str,
        args: Value<'lua>,
    ) -> Result<Self, mlua::Error> {
        LuaClass::new(class_name).instantiate(lua, args)
    }

    pub fn from_table(table: Table<'lua>) -> Self {
        Self { table }
    }

    pub fn table(&self) -> &Table<'lua> {
        &self.table
    }

    pub fn class_name(&self) -> Result<String, mlua::Error> {
        self.table.call_method("class_name", ())
    }

    pub fn is_a(&self, class_name: &str) -> Result<bool, mlua::Error> {
        self.table
            .get::<_, Function>("is_a")?
            .call::<_, bool>((self.table.clone(), class_name))
    }

    pub fn set<T: mlua::ToLua<'lua>>(
        &self,
        _lua: &'lua Lua,
        key: &str,
        value: T,
    ) -> Result<(), mlua::Error> {
        self.table.set(key, value)
    }

    pub fn get<T: mlua::FromLua<'lua>>(
        &self,
        _lua: &'lua Lua,
        key: &str,
    ) -> Result<T, mlua::Error> {
        self.table.get(key)
    }

    /// Calls `self[method](self, args...)` (colon-style Lua method invocation).
    pub fn call_method(
        &self,
        _lua: &'lua Lua,
        method: &str,
        args: Vec<Value<'lua>>,
    ) -> Result<Value<'lua>, mlua::Error> {
        let handler: Value = self.table.get(method)?;
        match handler {
            Value::Function(f) => {
                let mut call_args = Vec::with_capacity(args.len() + 1);
                call_args.push(Value::Table(self.table.clone()));
                call_args.extend(args);
                f.call(MultiValue::from_iter(call_args))
            }
            _ => Err(mlua::Error::RuntimeError(format!(
                "method '{}' not found on LuaObject",
                method
            ))),
        }
    }
}
