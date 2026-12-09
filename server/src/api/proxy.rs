use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use reqwest::{
    Url,
    header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION},
    redirect::Policy,
};
use serde::Deserialize;
use tokio::net::lookup_host;
use warp::{
    Filter,
    http::{Response, StatusCode},
    reject::Rejection,
    reply::{self, Reply},
};

const MAX_BYTES: usize = 10 * 1024 * 1024;

#[derive(Deserialize)]
struct ProxyQuery {
    url: String,
}

pub fn route() -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("proxy"))
        .and(warp::query::<ProxyQuery>())
        .and_then(|q: ProxyQuery| async move {
            Ok::<_, Rejection>(match fetch(&q.url).await {
                Ok((bytes, ct)) => Response::builder()
                    .header(CONTENT_TYPE, ct)
                    .header(CACHE_CONTROL, "public, max-age=86400")
                    .header("X-Content-Type-Options", "nosniff")
                    .body(bytes.into())
                    .unwrap(),
                Err(code) => reply::with_status("", code).into_response(),
            })
        })
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || v.is_multicast()
                || o[0] == 0
                || (o[0] == 100 && (o[1] & 0xc0) == 64))
        }
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return is_public(IpAddr::V4(v4));
            }
            let s = v.segments()[0];
            !(v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (s & 0xfe00) == 0xfc00
                || (s & 0xffc0) == 0xfe80)
        }
    }
}

async fn fetch(raw: &str) -> Result<(Vec<u8>, String), StatusCode> {
    let mut url = Url::parse(raw).map_err(|_| StatusCode::BAD_REQUEST)?;

    for _ in 0..4 {
        if !matches!(url.scheme(), "http" | "https") {
            return Err(StatusCode::FORBIDDEN);
        }
        let host = url.host_str().ok_or(StatusCode::BAD_REQUEST)?.to_string();
        let port = url.port_or_known_default().ok_or(StatusCode::BAD_REQUEST)?;

        let addrs: Vec<SocketAddr> = lookup_host((host.as_str(), port))
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?
            .collect();
        if addrs.is_empty() || !addrs.iter().all(|a| is_public(a.ip())) {
            return Err(StatusCode::FORBIDDEN);
        }

        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(10))
            .user_agent("Mozilla/5.0 (image-proxy)")
            .resolve(&host, addrs[0])
            .build()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let mut resp = client
            .get(url.clone())
            .send()
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;

        if resp.status().is_redirection() {
            let loc = resp
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or(StatusCode::BAD_GATEWAY)?;
            url = url.join(loc).map_err(|_| StatusCode::BAD_GATEWAY)?;
            continue;
        }
        if !resp.status().is_success() {
            return Err(StatusCode::BAD_GATEWAY);
        }

        let ct = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        if !ct.starts_with("image/") || ct.starts_with("image/svg") {
            return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
        }

        let mut buf = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|_| StatusCode::BAD_GATEWAY)? {
            if buf.len() + chunk.len() > MAX_BYTES {
                return Err(StatusCode::PAYLOAD_TOO_LARGE);
            }
            buf.extend_from_slice(&chunk);
        }
        return Ok((buf, ct));
    }
    Err(StatusCode::BAD_GATEWAY)
}
