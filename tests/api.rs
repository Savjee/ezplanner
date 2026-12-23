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

async fn seed(app: &Application) {
    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>().unwrap());

    insert_like_laravel_php("2026-12-01 00:00:00", "Wij", Some("Gisteren")).await;
    insert_like_laravel_php("2026-12-02 00:00:00", "Wij", Some("Vandaag")).await;
    insert_like_laravel_php("2026-12-02 00:00:00", "Lewis", None).await;
    insert_like_laravel_php("2026-12-04 00:00:00", "Vince", Some("Later")).await;
}

#[laravel::test]
async fn today_lists_the_filled_in_entries_of_today(app: Application) {
    seed(&app).await;

    app.get("/api/today").await.assert_ok().assert_exact_json(json!([
        {
            "date": "2026-12-02",
            "section": "Wij",
            "value": "Vandaag",
            "created_at": "2024-06-22T10:32:54Z",
            "updated_at": "2024-06-22T10:32:54Z",
        },
    ]));
}

#[laravel::test]
async fn overview_groups_upcoming_entries_by_day(app: Application) {
    seed(&app).await;

    app.get("/api/overview")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json(json!([
            { "date": "2026-12-02T00:00:00.000000Z", "data": [{ "section": "Wij", "value": "Vandaag" }] },
            { "date": "2026-12-04T00:00:00.000000Z", "data": [{ "section": "Vince", "value": "Later" }] },
        ]));
}
