use mlua::{Lua, Value};

pub struct LuaClass {
    name: String,
}

impl LuaClass {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }

    pub fn register(&self, lua: &Lua) -> Result<(), mlua::Error> {
        let class_table = lua.create_table()?;
        lua.globals().set(self.name.as_str(), class_table)?;
        Ok(())
    }
}

pub struct LuaObject;

impl LuaObject {
    pub fn new() -> Self {
        Self
    }

    pub fn set<T: mlua::ToLua<'static> + Clone>(&self, _lua: &Lua, _key: &str, _value: T) -> Result<(), mlua::Error> {
        Ok(())
    }

    pub fn get<T: mlua::FromLua<'static>>(&self, _lua: &Lua, _key: &str) -> Result<T, mlua::Error> {
        Err(mlua::Error::RuntimeError("not implemented".into()))
    }

    pub fn call_method(&self, _lua: &Lua, _method: &str, _args: Vec<Value>) -> Result<Value<'_>, mlua::Error> {
        Err(mlua::Error::RuntimeError("not implemented".into()))
    }
}

impl Default for LuaObject {
    fn default() -> Self {
        Self::new()
    }
}
