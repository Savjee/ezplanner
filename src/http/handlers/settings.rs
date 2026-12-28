use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::config::planner::Planner;
use crate::models::{McpToken, PlanningItem, Recipe};

pub async fn show(planner: Section<Planner>) -> laravel::Result<Page> {
    let recipes = Recipe::alphabetical().await?;
    let popular_meals: Vec<Value> = PlanningItem::popular(&planner.meals_section, 10)
        .await?
        .iter()
        .map(|meal| {
            let recipe_id = Recipe::matching(&recipes, &meal.name).map(|recipe| recipe.id);

            json!({ "name": meal.name, "times": meal.times, "recipe_id": recipe_id })
        })
        .collect();
    let mcp_tokens = McpToken::newest_first().await?;
    let mcp_url = format!("{}/mcp", laravel::config().app.url.trim_end_matches('/'));

    Ok(inertia::render(
        "Settings",
        props! { popular_meals, mcp_tokens, mcp_url },
    ))
}
