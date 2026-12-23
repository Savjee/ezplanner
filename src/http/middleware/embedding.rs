use laravel::config::Section;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::embedding::Embedding;

/// Lets the configured sites show the planner in an iframe. Browsers follow `frame-ancestors` over the
/// `X-Frame-Options: SAMEORIGIN` that Laravel sends, which can't name other sites...
#[middleware]
pub async fn allow_embedding(embedding: Section<Embedding>, request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    if embedding.frame_ancestors.is_empty() {
        return response;
    }

    response.with_header(
        "content-security-policy",
        format!("frame-ancestors 'self' {}", embedding.frame_ancestors.join(" ")),
    )
}
