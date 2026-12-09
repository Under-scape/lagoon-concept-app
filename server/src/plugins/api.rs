use std::time::Duration;

use colorama::Colored;
use mlua::{Lua, Result, Value, Variadic};

use crate::utils::logger::log_info;

pub fn store_lua_function(lua: &Lua, prefix: String) -> Result<()> {
    let print = lua.create_function(move |_, args: Variadic<Value>| {
        let msg = args
            .iter()
            .map(|v| v.to_string().unwrap_or_else(|_| "?".to_string()))
            .collect::<Vec<_>>()
            .join("\t");

        log_info(&format!("P[{prefix}] {msg}").color("cyan"));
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

    Ok(())
}
