use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::planner::Planner;
use crate::models::{McpToken, PlanningItem};

pub async fn show(planner: Section<Planner>) -> laravel::Result<Page> {
    let popular_meals = PlanningItem::popular(&planner.meals_section, 10).await?;
    let mcp_tokens = McpToken::newest_first().await?;
    let mcp_url = format!("{}/mcp", laravel::config().app.url.trim_end_matches('/'));

    Ok(inertia::render(
        "Settings",
        props! { popular_meals, mcp_tokens, mcp_url },
    ))
}
