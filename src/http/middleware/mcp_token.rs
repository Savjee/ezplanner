use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::McpToken;

#[middleware]
pub async fn require_mcp_token(request: Request, next: Next) -> laravel::Result<Response> {
    let token = match request.bearer_token() {
        Some(plain) => McpToken::authenticate(plain).await?,
        None => None,
    };

    if token.is_none() {
        return Ok(StatusCode::UNAUTHORIZED.with_header("www-authenticate", "Bearer"));
    }

    Ok(next.run(request).await)
}
