use dotenvy::dotenv;
use warp::Filter;

use crate::{
    api,
    mediasoup::manager::MediaSoupManager,
    plugins::{self, manager::PluginManager},
    utils::{config::Config, logger::log_info},
    ws,
};

pub struct App {
    config: Config,
    mediasoup_manager: MediaSoupManager,
    plugin_manager: PluginManager,
}

impl App {
    pub async fn new() -> Self {
        let _ = dotenv();
        let config = Config::new();
        let mediasoup_manager = MediaSoupManager::new(&config.clone()).await;
        let plugin_manager = PluginManager::new(mediasoup_manager.router().read().await.clone());

        Self {
            config,
            mediasoup_manager,
            plugin_manager,
        }
    }

    pub async fn run(self) {
        let cors = warp::cors()
            .allow_any_origin()
            .allow_methods(vec!["GET", "POST", "DELETE"])
            .allow_headers(vec!["X-JWT", "content-type"]);

        let routes = warp::any()
            .and(warp::fs::dir("static/")) // Default take files in static
            .or(plugins::route(&self.plugin_manager))
            .or(api::routes(
                self.config.clone(),
                self.mediasoup_manager.clone(),
                self.plugin_manager.clone(),
            )) // API
            .or(ws::route(
                self.config.clone(),
                self.mediasoup_manager.clone(),
                self.plugin_manager.clone(),
            )) // WebSocket
            .or(warp::fs::file("static/index.html"))
            .with(cors); // Else take Index (Angular -> Not found ? -> custom 404)

        let api_port: u16 = *self.config.api_port() as u16;

        log_info(&format!("Lagoon is running on http://0.0.0.0:{}", api_port));
        warp::serve(routes).run(([0, 0, 0, 0], api_port)).await;
    }
}
