use laravel::config::Section;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::config::planner::Planner;
use crate::models::{Eaten, PlanningItem, Recipe};

#[laravel::input]
#[validate(anyone)]
pub struct RecipeForm {
    #[validate(required, max_length(255))]
    pub name: String,
    /// One ingredient per line, as the form's textarea sends them.
    pub ingredients: Option<String>,
    pub steps: Option<String>,
}

#[laravel::query]
pub struct NewRecipe {
    pub name: Option<String>,
}

pub async fn index(planner: Section<Planner>) -> laravel::Result<Page> {
    let eaten = PlanningItem::eaten(&planner.meals_section).await?;

    let recipes: Vec<Value> = Recipe::alphabetical()
        .await?
        .iter()
        .map(|recipe| {
            json!({
                "id": recipe.id,
                "name": recipe.name,
                "ingredients": recipe.ingredients.len(),
                "times_eaten": eaten_for(&eaten, recipe).map_or(0, |eaten| eaten.times),
            })
        })
        .collect();

    Ok(inertia::render("Recipes/Index", props! { recipes }))
}

pub async fn create(Query(query): Query<NewRecipe>) -> Page {
    let name = query.name.unwrap_or_default();

    inertia::render(
        "Recipes/Form",
        props! { recipe => json!({ "name": name, "ingredients": [], "steps": null }) },
    )
}

pub async fn store(Valid(form): Valid<RecipeForm>) -> laravel::Result<Redirect> {
    if Recipe::named(&form.name).await?.is_some() {
        invalid!(name => "Er is al een recept met deze naam.");
    }

    let ingredients = Json(Recipe::tidy(form.ingredients.as_deref().unwrap_or_default().lines()));
    let recipe = create!(Recipe {
        name: form.name,
        ingredients,
        steps: form.steps
    })
    .await?;

    Ok(redirect!(show, &recipe))
}

pub async fn show(planner: Section<Planner>, recipe: Recipe) -> laravel::Result<Page> {
    let eaten = PlanningItem::eaten(&planner.meals_section).await?;
    let eaten =
        eaten_for(&eaten, &recipe).map(|eaten| json!({ "times": eaten.times, "last_on": eaten.last_on.date() }));

    Ok(inertia::render("Recipes/Show", props! { recipe, eaten }))
}

pub async fn edit(recipe: Recipe) -> Page {
    inertia::render("Recipes/Form", props! { recipe })
}

pub async fn update(mut recipe: Recipe, Valid(form): Valid<RecipeForm>) -> laravel::Result<Redirect> {
    if Recipe::named(&form.name)
        .await?
        .is_some_and(|other| other.id != recipe.id)
    {
        invalid!(name => "Er is al een recept met deze naam.");
    }

    let ingredients = Json(Recipe::tidy(form.ingredients.as_deref().unwrap_or_default().lines()));
    update!(recipe {
        name: form.name,
        ingredients,
        steps: form.steps
    })
    .await?;

    Ok(redirect!(show, &recipe))
}

pub async fn destroy(recipe: Recipe) -> laravel::Result<Redirect> {
    recipe.delete().await?;

    Ok(redirect!(index))
}

fn eaten_for<'a>(eaten: &'a [Eaten], recipe: &Recipe) -> Option<&'a Eaten> {
    eaten.iter().find(|eaten| recipe.is_named(&eaten.name))
}
