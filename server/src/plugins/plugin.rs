use std::path::Path;

use getset::Getters;
use mlua::{Function, Lua, Result, Table};

use crate::{
    mediasoup::router::LagoonRouter, plugins::{api::store_lua_function, store::Store}, utils::logger::{log_error, log_info},
};

#[derive(Debug, Getters)]
#[getset(get = "pub")]
pub struct Plugin {
    name: String,
    version: String,
    author: String,
    lua: Lua,
    meta: Table,
    folder: String,
    router: LagoonRouter
}

impl Plugin {
    pub fn new(folder: String, router: LagoonRouter) -> Result<Self> {
        let lua = Lua::new();
        let meta: Table = lua
            .load(Path::new(&format!("plugins/{folder}/plugin.lua")))
            .eval()
            .map_err(|_| {
                mlua::Error::runtime(format!("Unable to read the '{folder}' plugin folder."))
            })?;
            
        let name: String = meta
            .get("name")
            .map_err(|_| mlua::Error::runtime(format!("Plugin '{folder}' must contain a name!")))?;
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
        let on_enable: Result<Function> = meta.get("on_enable");
        if let Ok(on_enable) = on_enable {
            if let Err(e) = on_enable.call::<()>(()) {
                log_error(&format!("P[{folder}] Error in on_enable : {e}"));
            }
        }

        meta.set("folder", folder.clone())?;
        lua.set_named_registry_value("plugin", meta.clone())?;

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
