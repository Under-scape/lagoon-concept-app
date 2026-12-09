use mlua::{Function, Result};

use crate::{mediasoup::router::LagoonRouter, plugins::plugin::Plugin, utils::logger::log_info, ws::client::Client};
use std::{fs, sync::Arc};

#[derive(Clone, Debug)]
pub struct PluginManager {
    plugins: Arc<Vec<Plugin>>,
    router: LagoonRouter
}

impl PluginManager {
    pub fn new(router: LagoonRouter) -> Self {
        let mut plugins = Vec::new();
        let plugins_folder = fs::read_dir("plugins/");

        log_info("Loading plugins...");
        if let Ok(plugins_folder) = plugins_folder {
            for dir in plugins_folder {
                if let Ok(dir) = dir {
                    if dir.path().is_dir() {
                        let plugin = Plugin::new(dir.file_name().into_string().unwrap());
                        if let Some(plugin) = plugin {
                            plugins.push(plugin);
                        }
                    }
                }
            }
        }
        log_info("Plugins have finished loading!");

        Self {
            router,
            plugins: Arc::new(plugins),
        }
    }

    pub async fn on_client_connect(&self, client: Client) {
        for p in self.plugins.iter() {
            if let Ok(f) = p.meta().get("on_client_connect") as Result<Function> {
                let _ = f.call::<()>(client.clone());
            } else {
                println!("not found");
            }
        }
    }
}
