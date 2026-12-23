use laravel::http::{HeaderValue, Next, StatusCode, middleware};
use laravel::prelude::*;

/// The path Home Assistant's ingress serves the planner under, from its `X-Ingress-Path` header, or `""`.
///
/// The ingress strips that path before forwarding, so every URL the planner gives the browser needs it back.
/// Only plain path characters pass: the value is safe in HTML and can't point the browser at another host.
pub fn ingress_path(header: Option<&str>) -> &str {
    let Some(path) = header.map(|path| path.trim_end_matches('/')) else {
        return "";
    };

    let plain = path.starts_with('/')
        && !path.starts_with("//")
        && path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte));

    if plain { path } else { "" }
}

/// Reloads after a deploy at the ingress URL. Inertia's `X-Inertia-Location` names the URL the planner was
/// asked for, which lacks the ingress path.
#[middleware]
pub async fn reload_within_ingress(request: Request, next: Next) -> Response {
    let base = ingress_path(request.header("x-ingress-path")).to_owned();
    let path_and_query = request
        .uri()
        .path_and_query()
        .map_or("/", |path| path.as_str())
        .to_owned();

    let mut response = next.run(request).await;

    if !base.is_empty()
        && response.status() == StatusCode::CONFLICT
        && response.headers().contains_key("x-inertia-location")
        && let Ok(location) = HeaderValue::from_str(&format!("{base}{path_and_query}"))
    {
        response.headers_mut().insert("x-inertia-location", location);
    }

    response
}
