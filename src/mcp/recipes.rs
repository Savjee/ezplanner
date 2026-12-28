use laravel::db::Json;
use laravel::model::{create, update};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::schemars::{self, JsonSchema};
use rmcp::{tool, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{PlannerServer, ToolResult, invalid, output};
use crate::models::Recipe;

#[derive(Deserialize, JsonSchema)]
struct Listing {
    /// Only the recipes for these dishes, such as the ones planned next week. Lists every recipe when left out.
    names: Option<Vec<String>>,
}

#[derive(Deserialize, JsonSchema)]
struct Dish {
    /// The dish, as it's written in the planner. Case and surrounding spaces don't matter.
    name: String,
}

#[derive(Deserialize, JsonSchema)]
struct NewRecipe {
    /// The dish, as it's written in the planner, at most 255 characters. A recipe with this name is replaced.
    name: String,
    /// Everything to buy or have at home, one ingredient per item with its amount, such as "500 g gehakt".
    ingredients: Vec<String>,
    /// How to make it, as free text. Mention the number of servings here.
    steps: Option<String>,
}

#[tool_router(router = recipe_tools, vis = "pub(super)")]
impl PlannerServer {
    /// List recipes with their ingredients, such as to gather what the planned dishes need. When names are given, also returns which of them have no recipe yet.
    #[tool(annotations(title = "List recipes", read_only_hint = true, open_world_hint = false))]
    async fn list_recipes(&self, Parameters(listing): Parameters<Listing>) -> ToolResult {
        let recipes = Recipe::alphabetical().await?;

        let Some(names) = listing.names else {
            let recipes: Vec<Value> = recipes.iter().map(summary).collect();

            return output(json!({ "recipes": recipes }));
        };

        let mut found: Vec<&Recipe> = Vec::new();
        let mut missing = Vec::new();
        for name in &names {
            match Recipe::matching(&recipes, name) {
                Some(recipe) if !found.iter().any(|other| other.id == recipe.id) => found.push(recipe),
                Some(_) => {}
                None => missing.push(name.trim()),
            }
        }

        output(json!({
            "recipes": found.into_iter().map(summary).collect::<Vec<_>>(),
            "without_recipe": missing,
        }))
    }

    /// Read one recipe: its ingredients and how to make it.
    #[tool(annotations(title = "Read a recipe", read_only_hint = true, open_world_hint = false))]
    async fn get_recipe(&self, Parameters(dish): Parameters<Dish>) -> ToolResult {
        let Some(recipe) = Recipe::named(&dish.name).await? else {
            return Err(invalid(format!(
                "There is no recipe for \"{}\". list_recipes shows them all.",
                dish.name
            )));
        };

        output(full(&recipe))
    }

    /// Save a recipe, creating it or replacing the one with the same name. Read it first with get_recipe when changing it.
    #[tool(annotations(
        title = "Save a recipe",
        read_only_hint = false,
        destructive_hint = true,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    async fn save_recipe(&self, Parameters(new): Parameters<NewRecipe>) -> ToolResult {
        let name = new.name.trim();
        if name.is_empty() {
            return Err(invalid("The name may not be empty."));
        }
        if name.chars().count() > 255 {
            return Err(invalid("The name may not be longer than 255 characters."));
        }

        let ingredients = Json(Recipe::tidy(new.ingredients.iter().map(String::as_str)));
        let steps = new
            .steps
            .map(|steps| steps.trim().to_owned())
            .filter(|steps| !steps.is_empty());

        let (recipe, created) = match Recipe::named(name).await? {
            Some(mut recipe) => {
                update!(recipe { ingredients, steps }).await?;
                (recipe, false)
            }
            None => (
                create!(Recipe {
                    name,
                    ingredients,
                    steps
                })
                .await?,
                true,
            ),
        };

        output(json!({ "created": created, "recipe": full(&recipe) }))
    }

    /// Delete a recipe. The dish stays in the planner.
    #[tool(annotations(
        title = "Delete a recipe",
        read_only_hint = false,
        destructive_hint = true,
        idempotent_hint = false,
        open_world_hint = false
    ))]
    async fn delete_recipe(&self, Parameters(dish): Parameters<Dish>) -> ToolResult {
        let Some(recipe) = Recipe::named(&dish.name).await? else {
            return Err(invalid(format!("There is no recipe for \"{}\".", dish.name)));
        };

        let name = recipe.name.clone();
        recipe.delete().await?;

        output(json!({ "deleted": name }))
    }
}

fn summary(recipe: &Recipe) -> Value {
    json!({ "name": recipe.name, "ingredients": recipe.ingredients })
}

fn full(recipe: &Recipe) -> Value {
    json!({ "name": recipe.name, "ingredients": recipe.ingredients, "steps": recipe.steps })
}
