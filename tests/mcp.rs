use app::models::{McpToken, Recipe};
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

async fn seed(app: &Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());

    for (date, section, value) in [
        ("2026-11-20 00:00:00", "Wij", "Lasagne"),
        ("2026-11-27 00:00:00", "Wij", "lasagne"),
        ("2026-11-28 00:00:00", "Wij", "Pizza"),
        ("2026-12-02 00:00:00", "Lewis", "Zwemmen"),
        ("2026-12-04 00:00:00", "Wij", "Frietjes"),
    ] {
        db::query!("INSERT INTO planning_items (date, section, value) VALUES ({date}, {section}, {value})")
            .insert()
            .await
            .unwrap();
    }
}

async fn recipe(name: &str, ingredients: &[&str]) -> Recipe {
    let ingredients = Json(ingredients.iter().map(|ingredient| ingredient.to_string()).collect());

    create!(Recipe {
        name,
        ingredients,
        steps: None
    })
    .await
    .unwrap()
}

async fn send(app: &Application, message: Value) -> TestResponse {
    let (_, token) = McpToken::issue("Test").await.unwrap();

    app.post("/mcp")
        .token(&token)
        .json(message)
        .header("accept", "application/json, text/event-stream")
        .await
}

async fn call(app: &Application, tool: &str, arguments: Value) -> Value {
    let response = send(
        app,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        }),
    )
    .await;

    response.assert_ok();
    response.json()["result"].clone()
}

#[laravel::test]
async fn agents_need_a_token(app: Application) {
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    McpToken::issue("Claude").await.unwrap();

    app.post("/mcp").json(ping.clone()).await.assert_status(401);
    app.post("/mcp").token("wrong").json(ping).await.assert_status(401);
}

#[laravel::test]
async fn agents_lose_access_when_their_token_is_revoked(app: Application) {
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    let (token, plain) = McpToken::issue("Claude").await.unwrap();

    app.post("/mcp")
        .token(&plain)
        .json(ping.clone())
        .header("accept", "application/json, text/event-stream")
        .await
        .assert_ok();
    app.assert_database_missing("mcp_tokens", json!({ "id": token.id, "last_used_at": null }))
        .await;

    token.delete().await.unwrap();

    app.post("/mcp").token(&plain).json(ping).await.assert_status(401);
}

#[laravel::test]
async fn agents_learn_about_the_planner_when_they_connect(app: Application) {
    let response = send(
        &app,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" },
            },
        }),
    )
    .await;

    response
        .assert_ok()
        .assert_json_path("result.protocolVersion", "2025-06-18")
        .assert_json_path("result.serverInfo.name", "ezplanner")
        .assert_json_path_where("result.instructions", |text: String| text.contains("Wij, Lewis, Vince"));
}

#[laravel::test]
async fn agents_read_the_planning_including_empty_days(app: Application) {
    seed(&app).await;
    recipe("frietjes", &["Aardappelen"]).await;

    let result = call(&app, "get_planning", json!({ "to": "2026-12-04" })).await;

    assert_eq!(
        result["structuredContent"],
        json!({
            "today": "2026-12-02",
            "sections": ["Wij", "Lewis", "Vince"],
            "days": [
                { "date": "2026-12-02", "weekday": "Wednesday", "entries": { "Lewis": "Zwemmen" }, "recipes": {} },
                { "date": "2026-12-03", "weekday": "Thursday", "entries": {}, "recipes": {} },
                { "date": "2026-12-04", "weekday": "Friday", "entries": { "Wij": "Frietjes" }, "recipes": { "Wij": "frietjes" } },
            ],
        })
    );
}

#[laravel::test]
async fn agents_fill_in_and_clear_entries(app: Application) {
    seed(&app).await;

    let entry = json!({ "date": "2026-12-04", "section": "wij", "value": " Soep " });
    let result = call(&app, "set_planning_entry", entry).await;

    assert_eq!(result["structuredContent"]["value"], "Soep");
    assert_eq!(result["structuredContent"]["previous_value"], "Frietjes");
    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-04 00:00:00", "section": "Wij", "value": "Soep" }),
    )
    .await;

    call(
        &app,
        "set_planning_entry",
        json!({ "date": "2026-12-04", "section": "Wij", "value": "" }),
    )
    .await;

    app.assert_database_count("planning_items", 5).await;
    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-04 00:00:00", "section": "Wij", "value": null }),
    )
    .await;
}

#[laravel::test]
async fn agents_hear_what_is_wrong_with_an_entry(app: Application) {
    let entry = json!({ "date": "2026-12-04", "section": "Iemand", "value": "x" });
    let result = call(&app, "set_planning_entry", entry).await;

    assert_eq!(result["isError"], true);
    assert_eq!(
        result["content"][0]["text"],
        "There is no section \"Iemand\". Choose one of: Wij, Lewis, Vince."
    );
    app.assert_database_empty("planning_items").await;
}

#[laravel::test]
async fn agents_find_dishes_to_suggest(app: Application) {
    seed(&app).await;

    let popular = call(&app, "popular_dishes", json!({ "limit": 1 })).await;
    assert_eq!(
        popular["structuredContent"]["dishes"],
        json!([{ "name": "Lasagne", "times": 2 }])
    );

    let found = call(&app, "search_planning", json!({ "query": "LASAGNE", "limit": 1 })).await;
    assert_eq!(
        found["structuredContent"]["entries"],
        json!([{ "date": "2026-11-27", "section": "Wij", "value": "lasagne" }])
    );
}

#[laravel::test]
async fn agents_gather_the_ingredients_of_planned_dishes(app: Application) {
    recipe("Lasagne", &["Gehakt", "Lasagnebladen"]).await;
    recipe("Pizza", &["Deeg"]).await;
    recipe("Soep", &["Prei"]).await;

    let result = call(
        &app,
        "list_recipes",
        json!({ "names": ["lasagne", "Frietjes ", "Pizza", "LASAGNE"] }),
    )
    .await;

    assert_eq!(
        result["structuredContent"],
        json!({
            "recipes": [
                { "name": "Lasagne", "ingredients": ["Gehakt", "Lasagnebladen"] },
                { "name": "Pizza", "ingredients": ["Deeg"] },
            ],
            "without_recipe": ["Frietjes"],
        })
    );

    let all = call(&app, "list_recipes", json!({})).await;
    assert_eq!(all["structuredContent"]["recipes"][2]["name"], "Soep");
}

#[laravel::test]
async fn agents_read_a_recipe_by_its_dish(app: Application) {
    recipe("Lasagne", &["Gehakt"]).await;

    let found = call(&app, "get_recipe", json!({ "name": " lasagne" })).await;
    assert_eq!(
        found["structuredContent"],
        json!({ "name": "Lasagne", "ingredients": ["Gehakt"], "steps": null })
    );

    let missing = call(&app, "get_recipe", json!({ "name": "Pizza" })).await;
    assert_eq!(missing["isError"], true);
}

#[laravel::test]
async fn agents_create_and_replace_recipes(app: Application) {
    let created = call(
        &app,
        "save_recipe",
        json!({ "name": " Lasagne ", "ingredients": ["Gehakt", " "], "steps": "Voor 4 personen." }),
    )
    .await;
    assert_eq!(created["structuredContent"]["created"], true);

    let replaced = call(
        &app,
        "save_recipe",
        json!({ "name": "lasagne", "ingredients": ["Gehakt", "Kaas"] }),
    )
    .await;
    assert_eq!(replaced["structuredContent"]["created"], false);

    app.assert_database_count("recipes", 1).await;
    let recipe = Recipe::named("Lasagne").await.unwrap().unwrap();
    assert_eq!(recipe.name, "Lasagne");
    assert_eq!(*recipe.ingredients, ["Gehakt", "Kaas"]);
    assert_eq!(recipe.steps, None);
}

#[laravel::test]
async fn agents_delete_recipes(app: Application) {
    recipe("Lasagne", &["Gehakt"]).await;

    let result = call(&app, "delete_recipe", json!({ "name": "LASAGNE" })).await;

    assert_eq!(result["structuredContent"], json!({ "deleted": "Lasagne" }));
    app.assert_database_empty("recipes").await;
}
