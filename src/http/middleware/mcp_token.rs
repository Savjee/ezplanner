use laravel::config::Section;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::mcp::Mcp;

#[middleware]
pub async fn require_mcp_token(mcp: Section<Mcp>, request: Request, next: Next) -> laravel::Result<Response> {
    let token = mcp.token.as_deref().filter(|token| !token.is_empty()).or_abort(404)?;

    if request.bearer_token() != Some(token) {
        return Ok(StatusCode::UNAUTHORIZED.with_header("www-authenticate", "Bearer"));
    }

    Ok(next.run(request).await)
}
