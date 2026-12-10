use std::time::Duration;

use colorama::Colored;
use mlua::{Function, Lua, Result, Value, Variadic};

use crate::utils::logger::{log_error, log_info};

pub fn store_lua_function(lua: &Lua, prefix: String) -> Result<()> {

    let plugin_name = prefix.clone();
    let print = lua.create_function(move |_, args: Variadic<Value>| {
        let msg = args
            .iter()
            .map(|v| v.to_string().unwrap_or_else(|_| "?".to_string()))
            .collect::<Vec<_>>()
            .join("\t");

        log_info(&format!("P[{plugin_name}] {msg}").color("cyan"));
        Ok(())
    })?;

    lua.globals().set("print", print)?;

    let sleep = lua.create_async_function(|_, seconds: f64| async move {
        if !seconds.is_finite() || seconds < 0.0 || seconds > 60.0 {
            return Err(mlua::Error::runtime("time.sleep expects 0 to 60 seconds"));
        }
        tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
        Ok(())
    })?;

    lua.globals().set("sleep", sleep)?;

    let plugin_name = prefix.clone();
    let spawn = lua.create_function(move |_, f: Function| {
        let plugin_name = plugin_name.clone();
        tokio::spawn(async move {
            if let Err(e) = f.call_async::<()>(()).await {
                log_error(&format!("P[{plugin_name}] Error in spawn : {e}"));
            }
        });
        Ok(())
    })?;

    lua.globals().set("spawn", spawn)?;

    Ok(())
}
