use std::path::Path;
use colorama::Colored;

use getset::Getters;
use mlua::{Function, Lua, Result, Table, Value, Variadic};

use crate::utils::logger::{log_error, log_info};

#[derive(Debug, Getters)]
#[getset(get = "pub")]
pub struct Plugin {
    name: String,
    version: String,
    author: String,
    lua: Lua,
    meta: Table,
}

impl Plugin {
    pub fn new(folder: String) -> Option<Self> {
        let lua = Lua::new();
        let meta: Result<Table> = lua
            .load(Path::new(&format!("plugins/{folder}/plugin.lua")))
            .eval();

        if let Ok(meta) = meta {
            let name: Result<String> = meta.get("name");
            let version: Result<String> = meta.get("version");
            let author: Result<String> = meta.get("author");

            if name.is_err() {
                log_error(&format!("Plugin '{folder}' must contain a plugin_name!"));
                return None;
            }

            if version.is_err() {
                log_error(&format!("Plugin '{folder}' must contain a plugin_version!"));
                return None;
            }

            if author.is_err() {
                log_error(&format!("Plugin '{folder}' must contain a plugin_author!"));
                return None;
            }

            store_print(&lua, name.clone().unwrap());
            let on_enable: Result<Function> = meta.get("on_enable");
            if let Ok(on_enable) = on_enable {
                if let Err(e) = on_enable.call::<()>(()) {
                    log_error(&format!("P[{folder}] Error in on_enable : {e}"));
                }
            }
            log_info(&format!("Plugin '{}', created at by '{}', version '{}' loaded !", name.clone().unwrap(), author.clone().unwrap(), version.clone().unwrap()));
            return Some(Self {
                name: name.unwrap(),
                version: version.unwrap(),
                author: author.unwrap(),
                lua,
                meta,
            });
        }

        log_error(&format!("Unable to read the '{folder}' plugin folder."));

        None
    }
}

fn store_print(lua: &Lua, prefix: String) {
    let print = lua.create_function(move |_, args: Variadic<Value>| {
        let msg = args
            .iter()
            .map(|v| v.to_string().unwrap_or_else(|_| "?".to_string()))
            .collect::<Vec<_>>()
            .join("\t");
        
        log_info(&format!("P[{prefix}] {msg}").color("cyan"));
        Ok(())
    });

    if let Ok(print) = print {
        let _ = lua.globals().set("print", print);
    }
}
