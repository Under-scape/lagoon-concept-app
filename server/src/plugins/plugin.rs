use std::path::Path;

use getset::Getters;
use mlua::{Function, Lua, LuaOptions, Result, StdLib, Table};

use crate::{
    mediasoup::router::LagoonRouter,
    plugins::{api::store_lua_function, store::Store},
    utils::logger::{log_error, log_info},
};

const MAX_PLUGIN_MEMORY: usize = 500 * 1024 * 1024;

fn is_valid_plugin_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[derive(Debug, Getters)]
#[getset(get = "pub")]
pub struct Plugin {
    name: String,
    version: String,
    author: String,
    lua: Lua,
    meta: Table,
    folder: String,
    router: LagoonRouter,
}

impl Plugin {
    pub fn new(folder: String, router: LagoonRouter) -> Result<Self> {
        let lua = Lua::new_with(
            StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::OS,
            LuaOptions::default(),
        )?;

        let os: Table = lua.globals().get("os")?;
        for name in [
            "execute",
            "remove",
            "rename",
            "exit",
            "getenv",
            "tmpname",
            "setlocale",
        ] {
            os.set(name, mlua::Nil)?;
        }

        let globals = lua.globals();
        // `load` can run crafted bytecode, `dofile`/`loadfile` read arbitrary files.
        for name in ["dofile", "loadfile", "load"] {
            globals.set(name, mlua::Nil)?;
        }
        lua.set_memory_limit(MAX_PLUGIN_MEMORY)?;

        let meta: Table = lua
            .load(Path::new(&format!("plugins/{folder}/plugin.lua")))
            .eval()
            .map_err(|e| {
                mlua::Error::runtime(format!("Unable to load the '{folder}' plugin: {e}"))
            })?;

        let name: String = meta
            .get("name")
            .map_err(|_| mlua::Error::runtime(format!("Plugin '{folder}' must contain a name!")))?;

        if !is_valid_plugin_name(&name) {
            return Err(mlua::Error::runtime(format!(
                "Plugin '{folder}' has an invalid name (allowed: letters, digits, '_' and '-', max 64)."
            )));
        }
        let store = Store::new(&name);
        let version: String = meta.get("version").map_err(|_| {
            mlua::Error::runtime(format!("Plugin '{folder}' must contain a version!"))
        })?;
        let author: String = meta.get("author").map_err(|_| {
            mlua::Error::runtime(format!("Plugin '{folder}' must contain a author!"))
        })?;

        lua.globals().set("router", router.clone())?;
        lua.globals().set("store", store)?;
        store_lua_function(&lua, name.clone())?;
        meta.set("folder", folder.clone())?;
        lua.set_named_registry_value("plugin", meta.clone())?;

        let on_enable: Result<Function> = meta.get("on_enable");
        if let Ok(on_enable) = on_enable {
            if let Err(e) = on_enable.call::<()>(()) {
                log_error(&format!("P[{folder}] Error in on_enable : {e}"));
            }
        }

        log_info(&format!(
            "Plugin '{}', created at by '{}', version '{}' loaded !",
            &name, &author, &version
        ));
        return Ok(Self {
            name: name,
            folder,
            version: version,
            author: author,
            lua,
            meta,
            router,
        });
    }
}
