use laravel::prelude::*;

use crate::http::handlers::{mcp_tokens, planning, planning_items, recipes, settings};

pub fn routes(route: &mut Router) {
    route.get("/", planning::index);
    route.post("/planning-items", planning_items::store);
    route.get("/recipes", recipes::index);
    route.get("/recipes/create", recipes::create);
    route.post("/recipes", recipes::store);
    route.get("/recipes/{recipe}", recipes::show);
    route.get("/recipes/{recipe}/edit", recipes::edit);
    route.put("/recipes/{recipe}", recipes::update);
    route.delete("/recipes/{recipe}", recipes::destroy);
    route.get("/settings", settings::show);
    route.post("/settings/mcp-tokens", mcp_tokens::store);
    route.delete("/settings/mcp-tokens/{mcp_token}", mcp_tokens::destroy);

    route.fallback(async || laravel::abort(404));
}
