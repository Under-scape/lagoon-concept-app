use warp::{Filter, filters::ws::Ws, reject::Rejection, reply::Reply};

use crate::{utils::config::Config, ws::client::Client};

pub mod client;
pub mod enums;

pub fn route(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::ws()
        .and(warp::path("ws"))
        .and(warp::path::end())
        .map(move |client: Ws| {
            let new_client = Client::new(config.clone());
            client.on_upgrade(async move |ws| new_client.handle_client(ws).await)
        })
}
