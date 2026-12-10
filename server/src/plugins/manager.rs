use mlua::{Function, Result};

use crate::{
    mediasoup::router::LagoonRouter, plugins::{plugin::Plugin, store::Store}, utils::logger::{log_error, log_info}, ws::client::Client,
};
use std::{fs, sync::Arc};

#[derive(Clone, Debug)]
pub struct PluginManager {
    pub plugins: Arc<Vec<Plugin>>,
    pub store: Arc<Store>
}

impl PluginManager {
    pub fn new(router: LagoonRouter) -> Self {
        let mut store = Store::new();
        store.load();
        
        let mut plugins = Vec::new();
        let plugins_folder = fs::read_dir("plugins/");

        log_info("Loading plugins...");
        if let Ok(plugins_folder) = plugins_folder {
            for dir in plugins_folder {
                if let Ok(dir) = dir {
                    if dir.path().is_dir() {
                        let dir = dir.file_name().into_string().unwrap();
                        if dir.starts_with(".") {
                            continue;
                        }
                        if !dir.starts_with("$") {
                            match Plugin::new(dir, router.clone()) {
                                Ok(plugin) => {
                                    plugins.push(plugin);
                                }
                                Err(e) => {
                                    log_error(&format!("{}", e.to_string()));
                                }
                            }
                        } else {
                            log_info(&format!("Plugin '{dir}' disabled."));
                        }
                    }
                }
            }
        }

        log_info("Plugins have finished loading!");

        Self {
            plugins: Arc::new(plugins),
            store: Arc::new(store)
        }
    }

    pub async fn on_client_single(&self, func: &str, client: Client) {
        for p in self.plugins.iter() {
            if let Ok(f) = p.meta().get(func) as Result<Function> {
                let cc = client.clone();
                let pname = p.name().clone();
                let funcc = func.to_string();
                tokio::spawn(async move {
                    if let Err(e) = f.call_async::<()>(cc.clone()).await {
                        log_error(&format!("P[{pname}] Error in {funcc} : {e}"));
                    }
                });
            }
        }
    }

    pub async fn on_client_connect(&self, client: Client) {
        self.on_client_single("on_client_connect", client).await;
    }

    pub async fn on_client_disconnect(&self, client: Client) {
        self.on_client_single("on_client_disconnect", client).await;
    }

    pub async fn on_message(
        &self,
        content: String,
        author_id: String,
        author_uuid: String,
        author_name: String,
        author_avatar: String,
        author_is_admin: bool,
    ) -> bool {
        let mut result = false;
        for p in self.plugins.iter() {
            if let Ok(f) = p.meta().get("on_message") as Result<Function> {
                let table = p.lua().create_table_from([
                    ("content", content.clone()),
                    ("author_id", author_id.clone()),
                    ("author_uuid", author_uuid.clone()),
                    ("author_avatar", author_avatar.clone()),
                    ("author_name", author_name.clone()),
                ]);

                if let Ok(table) = table {
                    let _ = table.set("author_is_admin", author_is_admin);
                    let r = f.call_async::<bool>(table).await;

                    if let Ok(r) = r {
                        result = result || r;
                    }
                }
            }
        }
        result
    }
}
