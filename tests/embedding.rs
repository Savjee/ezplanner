use laravel::testing::prelude::*;

const ENTRY: [(&str, &str); 3] = [("date", "2026-12-03"), ("section", "Wij"), ("value", "Soep")];

fn app_in_home_assistant() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_URL", "http://planner.test"),
            (
                "FRAME_ANCESTORS",
                "https://ha.example.com,http://homeassistant.local:8123",
            ),
        ])
        .create()
}

#[laravel::test]
async fn other_sites_may_not_embed_the_planner_by_default(app: Application) {
    app.get("/")
        .await
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header_missing("content-security-policy");
}

#[laravel::test(app = app_in_home_assistant)]
async fn configured_sites_may_embed_the_planner(app: Application) {
    app.get("/").await.assert_header(
        "content-security-policy",
        "frame-ancestors 'self' https://ha.example.com http://homeassistant.local:8123",
    );
}

#[laravel::test(app = app_in_home_assistant)]
async fn entries_save_without_cookies_from_the_planners_own_pages(app: Application) {
    app.post("/planning-items")
        .from("/")
        .header("sec-fetch-site", "none")
        .header("origin", "http://planner.test")
        .form(ENTRY)
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("planning_items", 1).await;
}

#[laravel::test(app = app_in_home_assistant)]
async fn other_sites_cannot_save_entries(app: Application) {
    for origin in ["https://ha.example.com", "http://planner.test.evil.com", "null"] {
        app.post("/planning-items")
            .header("sec-fetch-site", "none")
            .header("origin", origin)
            .form(ENTRY)
            .await
            .assert_status(419);
    }

    app.assert_database_empty("planning_items").await;
}
