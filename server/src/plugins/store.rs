use std::fs;

use mlua::{LuaSerdeExt, Table, UserData};
use serde_json::{Value, json};

use crate::utils::logger::{log_error, log_info};

#[derive(Debug, Clone)]
pub struct Store {}

impl Store {
    pub fn new(plugin_name: &str) -> Self {
        if let Ok(true) = fs::exists("plugins/.data") {
            log_info(&format!("Store for the plugin '{plugin_name}' found !"));
        } else if let Ok(_) = fs::create_dir_all("plugins/.data") {
            log_info(&format!(
                "Create a storage folder for the plugin '{plugin_name}'!"
            ));
        } else {
            log_error(&format!(
                "Unable to read or create the storage folder for the plugin '{plugin_name}'. (plugins/.data/{plugin_name})"
            ));
        }
        Self {}
    }

    pub fn save(&self, plugin_name: String, key: String, value: Value) -> mlua::Result<()> {
        let mut plugin_data = json!({key.clone(): value.clone()});
        if let Ok(f) = fs::read_to_string(format!("plugins/.data/{plugin_name}.json")) {
            if let Ok(mut v) =
                serde_json::from_str::<serde_json::Map<String, Value>>(&f.to_string())
            {
                v.insert(key, value);
                plugin_data = Value::Object(v);
            }
        }
        fs::write(
            format!("plugins/.data/{plugin_name}.json"),
            plugin_data.to_string(),
        )?;
        Ok(())
    }

    pub fn load(&self, plugin_name: String, key: String) -> mlua::Result<Option<Value>> {
        if let Ok(false) = fs::exists(format!("plugins/.data/{plugin_name}.json")) {
            return Ok(None);
        }
        let string = fs::read_to_string(format!("plugins/.data/{plugin_name}.json"))?;
        let map = serde_json::from_str::<serde_json::Map<String, Value>>(&string.to_string())
            .map_err(|_| mlua::Error::runtime(format!("The plugin data is invalid!")))?;
        let v = map.get(&key).cloned();
        Ok(v)
    }
}

impl UserData for Store {
    fn add_methods<M: mlua::prelude::LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("save", move |lua, this, (key, value): (String, Table)| {
            let table = lua.named_registry_value::<Table>("plugin")?;
            let plugin_name = table.get::<String>("name")?;
            let value: Value = lua.from_value(mlua::Value::Table(value))?;
            this.save(plugin_name, key, value)?;
            Ok(())
        });
        methods.add_method("load", move |lua, this, key: String| {
            let table = lua.named_registry_value::<Table>("plugin")?;
            let plugin_name = table.get::<String>("name")?;
            match this.load(plugin_name, key)? {
                Some(v) => Ok(Some(lua.to_value(&v)?)),
                None => Ok(None),
            }
        });
    }
}
