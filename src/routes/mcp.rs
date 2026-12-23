use laravel::prelude::*;

use crate::http::handlers::mcp;
use crate::http::middleware::require_mcp_token;

pub fn routes(route: &mut Router) {
    route.any("/mcp", mcp::handle).middleware(require_mcp_token);
}
