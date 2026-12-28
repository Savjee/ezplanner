use app::models::Recipe;
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn bolognese() -> Recipe {
    let ingredients = Json(vec!["500 g gehakt".to_owned(), "1 ui".to_owned()]);

    create!(Recipe {
        name: "Spaghetti bolognese",
        ingredients,
        steps: Some("Voor 4 personen.".to_owned())
    })
    .await
    .unwrap()
}

async fn eat(date: &str, section: &str, value: &str) {
    db::query!("INSERT INTO planning_items (date, section, value) VALUES ({date}, {section}, {value})")
        .insert()
        .await
        .unwrap();
}

#[laravel::test]
async fn recipes_are_listed_by_name_with_how_often_they_were_eaten(app: Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());
    bolognese().await;
    create!(Recipe {
        name: "kip curry",
        ingredients: (Json(vec![])),
        steps: None
    })
    .await
    .unwrap();
    eat("2026-11-20 00:00:00", "Wij", "spaghetti bolognese ").await;
    eat("2026-11-27 00:00:00", "Wij", "Spaghetti bolognese").await;
    eat("2026-11-27 00:00:00", "Lewis", "Spaghetti bolognese").await;
    eat("2026-12-10 00:00:00", "Wij", "Spaghetti bolognese").await;

    app.get("/recipes")
        .await
        .assert_inertia()
        .component("Recipes/Index")
        .equals("recipes.0.name", "kip curry")
        .equals("recipes.0.times_eaten", 0)
        .equals("recipes.1.name", "Spaghetti bolognese")
        .equals("recipes.1.ingredients", 2)
        .equals("recipes.1.times_eaten", 2);
}

#[laravel::test]
async fn a_recipe_shows_its_ingredients_and_when_it_was_last_eaten(app: Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());
    let recipe = bolognese().await;
    eat("2026-11-20 00:00:00", "Wij", "Spaghetti bolognese").await;
    eat("2026-11-27 00:00:00", "Wij", "spaghetti bolognese").await;

    app.get(format!("/recipes/{}", recipe.id))
        .await
        .assert_inertia()
        .component("Recipes/Show")
        .equals("recipe.ingredients", json!(["500 g gehakt", "1 ui"]))
        .equals("recipe.steps", "Voor 4 personen.")
        .equals("eaten", json!({ "times": 2, "last_on": "2026-11-27" }));
}

#[laravel::test]
async fn a_new_recipe_may_start_from_a_dish_name(app: Application) {
    app.get("/recipes/create?name=Pizza")
        .await
        .assert_inertia()
        .component("Recipes/Form")
        .equals("recipe.name", "Pizza")
        .missing("recipe.id");
}

#[laravel::test]
async fn storing_a_recipe_keeps_one_ingredient_per_line(app: Application) {
    app.post("/recipes")
        .from("/recipes/create")
        .form([
            ("name", " Lasagne "),
            ("ingredients", "500 g gehakt\r\n\r\n  lasagnebladen \n"),
            ("steps", ""),
        ])
        .await
        .assert_redirect();

    let recipe = Recipe::named("lasagne").await.unwrap().unwrap();
    assert_eq!(recipe.name, "Lasagne");
    assert_eq!(*recipe.ingredients, ["500 g gehakt", "lasagnebladen"]);
    assert_eq!(recipe.steps, None);
}

#[laravel::test]
async fn two_recipes_may_not_share_a_name(app: Application) {
    bolognese().await;

    app.post("/recipes")
        .from("/recipes/create")
        .form([("name", "SPAGHETTI BOLOGNESE"), ("ingredients", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_count("recipes", 1).await;
}

#[laravel::test]
async fn updating_a_recipe_may_keep_its_own_name(app: Application) {
    let recipe = bolognese().await;

    app.put(format!("/recipes/{}", recipe.id))
        .from(&format!("/recipes/{}/edit", recipe.id))
        .form([
            ("name", "spaghetti bolognese"),
            ("ingredients", "400 g gehakt"),
            ("steps", "Voor 3 personen."),
        ])
        .await
        .assert_redirect_to(format!("/recipes/{}", recipe.id));

    let recipe = Recipe::find(recipe.id).await.unwrap().unwrap();
    assert_eq!(recipe.name, "spaghetti bolognese");
    assert_eq!(*recipe.ingredients, ["400 g gehakt"]);
    assert_eq!(recipe.steps.as_deref(), Some("Voor 3 personen."));
}

#[laravel::test]
async fn deleting_a_recipe_leaves_the_planning_alone(app: Application) {
    let recipe = bolognese().await;
    eat("2026-11-20 00:00:00", "Wij", "Spaghetti bolognese").await;

    app.delete(format!("/recipes/{}", recipe.id))
        .await
        .assert_redirect_to("/recipes");

    app.assert_database_empty("recipes").await;
    app.assert_database_count("planning_items", 1).await;
}

#[laravel::test]
async fn the_planner_and_settings_know_which_dishes_have_a_recipe(app: Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());
    let recipe = bolognese().await;
    eat("2026-11-20 00:00:00", "Wij", "spaghetti bolognese").await;
    eat("2026-11-21 00:00:00", "Wij", "Pizza").await;

    app.get("/")
        .await
        .assert_inertia()
        .equals("recipes", json!([{ "id": recipe.id, "name": "Spaghetti bolognese" }]));

    app.get("/settings").await.assert_inertia().equals(
        "popular_meals",
        json!([
            { "name": "Pizza", "times": 1, "recipe_id": null },
            { "name": "spaghetti bolognese", "times": 1, "recipe_id": recipe.id },
        ]),
    );
}
