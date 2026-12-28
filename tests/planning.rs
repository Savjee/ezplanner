use laravel::db;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn insert_like_laravel_php(date: &str, section: &str, value: Option<&str>) {
    let stamp = "2024-06-22 10:32:54";

    db::query!(
        "INSERT INTO planning_items (date, section, value, created_at, updated_at) VALUES ({date}, {section}, {value}, {stamp}, {stamp})"
    )
    .insert()
    .await
    .unwrap();
}

fn on_december_second(app: &Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());
}

#[laravel::test]
async fn the_planner_shows_existing_entries(app: Application) {
    on_december_second(&app);
    insert_like_laravel_php("2026-12-02 00:00:00", "Lewis", Some("Zwemmen")).await;
    insert_like_laravel_php("2026-12-01 00:00:00", "Lewis", Some("Gisteren")).await;

    app.get("/")
        .await
        .assert_inertia()
        .component("Planning")
        .equals("sections", json!(["Wij", "Lewis", "Vince"]))
        .equals("meals_section", "Wij")
        .equals("days.0.date", "2026-12-02")
        .equals("days.0.values", json!({ "Lewis": "Zwemmen" }))
        .equals("days.20.date", "2026-12-22")
        .missing("days.21")
        .equals("suggestions.Lewis", json!(["Gisteren", "Zwemmen"]))
        .equals("suggestions.Wij", json!([]));
}

#[laravel::test]
async fn saving_an_entry_updates_the_existing_row(app: Application) {
    on_december_second(&app);
    insert_like_laravel_php("2026-12-03 00:00:00", "Vince", None).await;

    app.post("/planning-items")
        .from("/")
        .form([("date", "2026-12-03"), ("section", "Vince"), ("value", "Voetbal")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("planning_items", 1).await;
    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-03 00:00:00", "section": "Vince", "value": "Voetbal" }),
    )
    .await;
}

#[laravel::test]
async fn saving_an_entry_creates_a_missing_row(app: Application) {
    on_december_second(&app);

    app.post("/planning-items")
        .from("/")
        .form([("date", "2026-12-04"), ("section", "Wij"), ("value", "Uit eten")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-04 00:00:00", "section": "Wij", "value": "Uit eten" }),
    )
    .await;
}

#[laravel::test]
async fn clearing_an_entry_stores_null(app: Application) {
    insert_like_laravel_php("2026-12-03 00:00:00", "Wij", Some("Iets")).await;

    app.post("/planning-items")
        .from("/")
        .form([("date", "2026-12-03"), ("section", "Wij"), ("value", "")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-03 00:00:00", "section": "Wij", "value": null }),
    )
    .await;
}

#[laravel::test]
async fn unknown_sections_are_rejected(app: Application) {
    app.post("/planning-items")
        .from("/")
        .form([("date", "2026-12-03"), ("section", "Iemand"), ("value", "x")])
        .await
        .assert_redirect_back_with_errors(&["section"]);

    app.assert_database_empty("planning_items").await;
}

#[laravel::test]
async fn settings_show_the_most_eaten_dishes(app: Application) {
    on_december_second(&app);
    insert_like_laravel_php("2026-11-01 00:00:00", "Wij", Some("Frietjes")).await;
    insert_like_laravel_php("2026-11-02 00:00:00", "Wij", Some("frietjes ")).await;
    insert_like_laravel_php("2026-11-03 00:00:00", "Wij", Some("Pizza")).await;
    insert_like_laravel_php("2026-11-04 00:00:00", "Wij", Some("/")).await;
    insert_like_laravel_php("2026-11-05 00:00:00", "Lewis", Some("Creche")).await;
    insert_like_laravel_php("2026-12-10 00:00:00", "Wij", Some("Pizza")).await;

    app.get("/settings")
        .await
        .assert_inertia()
        .component("Settings")
        .equals(
            "popular_meals",
            json!([
                { "name": "Frietjes", "times": 2, "recipe_id": null },
                { "name": "Pizza", "times": 1, "recipe_id": null },
            ]),
        );
}

#[laravel::test]
async fn an_entry_saves_from_a_plain_request_while_leaving_the_page(app: Application) {
    on_december_second(&app);

    app.post("/planning-items")
        .header("origin", "http://localhost")
        .header("sec-fetch-site", "none")
        .json(json!({ "date": "2026-12-03", "section": "Wij", "value": "Lasagne" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "planning_items",
        json!({ "date": "2026-12-03 00:00:00", "section": "Wij", "value": "Lasagne" }),
    )
    .await;
}
