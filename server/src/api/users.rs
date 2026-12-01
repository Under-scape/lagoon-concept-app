use warp::{Filter, reject::Rejection, reply::Reply};

mod me;

pub fn route() -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("users")
        .and(
            me::route()
        )
}