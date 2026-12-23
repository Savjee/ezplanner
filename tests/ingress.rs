use laravel::testing::prelude::*;

const INGRESS: &str = "/api/ingress/abc-123_x";

#[laravel::test]
async fn pages_behind_home_assistants_ingress_know_its_path(app: Application) {
    app.get("/settings")
        .header("x-ingress-path", INGRESS)
        .await
        .assert_inertia()
        .url("/api/ingress/abc-123_x/settings")
        .equals("base_path", INGRESS);
}

#[laravel::test]
async fn a_trailing_slash_on_the_ingress_path_is_dropped(app: Application) {
    app.get("/")
        .header("x-ingress-path", "/api/ingress/abc/")
        .await
        .assert_inertia()
        .url("/api/ingress/abc/")
        .equals("base_path", "/api/ingress/abc");
}

#[laravel::test]
async fn pages_without_ingress_have_no_base_path(app: Application) {
    app.get("/").await.assert_inertia().url("/").equals("base_path", "");
}

#[laravel::test]
async fn ingress_paths_that_are_not_plain_paths_are_ignored(app: Application) {
    for header in [
        "//evil.example",
        "https://evil.example",
        "/a\"><script>",
        "/a b",
        "relative",
    ] {
        app.get("/")
            .header("x-ingress-path", header)
            .await
            .assert_inertia()
            .url("/")
            .equals("base_path", "");
    }
}

#[laravel::test]
async fn reloads_after_a_deploy_stay_within_the_ingress(app: Application) {
    app.get("/settings?tab=1")
        .header("x-ingress-path", INGRESS)
        .header("x-inertia", "true")
        .header("x-inertia-version", "an-old-build")
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "/api/ingress/abc-123_x/settings?tab=1");
}
