use laravel::prelude::*;

use crate::http::handlers::{mcp_tokens, planning, planning_items, settings};

pub fn routes(route: &mut Router) {
    route.get("/", planning::index);
    route.post("/planning-items", planning_items::store);
    route.get("/settings", settings::show);
    route.post("/settings/mcp-tokens", mcp_tokens::store);
    route.delete("/settings/mcp-tokens/{mcp_token}", mcp_tokens::destroy);

    route.fallback(async || laravel::abort(404));
}
