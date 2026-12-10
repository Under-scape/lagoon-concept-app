use warp::{
    Filter,
    filters::{BoxedFilter, fs::File},
};

use crate::plugins::manager::PluginManager;

pub mod api;
pub mod manager;
pub mod plugin;
pub mod store;

pub fn route(pm: &PluginManager) -> BoxedFilter<(File,)> {
    pm.plugins
        .values()
        .map(|p| {
            warp::path(p.name().to_string())
                .and(warp::fs::dir(format!("plugins/{}/static", p.folder())))
                .boxed()
        })
        .reduce(|a, b| a.or(b).unify().boxed())
        .map(|plugins| warp::path("plugins").and(plugins).boxed())
        .unwrap_or_else(|| {
            warp::any()
                .and_then(|| async { Err::<File, _>(warp::reject::not_found()) })
                .boxed()
        })
}
