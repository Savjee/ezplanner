use laravel::http::{HeaderValue, Next, middleware};
use laravel::prelude::*;

/// Lets the CSRF check recognize the planner's own requests over plain HTTP.
///
/// Browsers only send the `Sec-Fetch-Site` header it relies on over HTTPS. Otherwise it needs a cookie, which
/// browsers block in another site's iframe. They do send an `Origin`, which that other site can't forge...
#[middleware]
pub async fn recognize_own_origin(mut request: Request, next: Next) -> Response {
    if request.header("origin") == Some(request.origin().as_str()) {
        request
            .headers_mut()
            .insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
    }

    next.run(request).await
}
