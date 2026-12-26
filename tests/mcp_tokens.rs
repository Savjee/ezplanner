use app::models::McpToken;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn ping(app: &Application, token: &str) -> TestResponse {
    app.post("/mcp")
        .token(token)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
        .header("accept", "application/json, text/event-stream")
        .await
}

#[laravel::test]
async fn settings_list_tokens_without_their_secret(app: Application) {
    McpToken::issue("Claude").await.unwrap();

    app.get("/settings")
        .await
        .assert_inertia()
        .component("Settings")
        .has_count("mcp_tokens", 1)
        .equals("mcp_tokens.0.name", "Claude")
        .missing("mcp_tokens.0.token_hash")
        .equals("mcp_url", "http://localhost/mcp");
}

#[laravel::test]
async fn a_new_token_is_shown_once_and_only_its_hash_is_stored(app: Application) {
    let page = app
        .post("/settings/mcp-tokens")
        .from("/settings")
        .form([("name", " Claude ")])
        .follow_redirects()
        .await;

    page.assert_inertia()
        .component("Settings")
        .equals("mcp_tokens.0.name", "Claude")
        .has_flash("mcp_token");

    let html = page.text();
    let plain = html
        .split("\"mcp_token\":\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(plain.starts_with("ezp_"));

    app.assert_database_missing("mcp_tokens", json!({ "token_hash": plain }))
        .await;
    ping(&app, plain).await.assert_ok();

    app.get("/settings").await.assert_inertia().missing_flash("mcp_token");
}

#[laravel::test]
async fn a_token_needs_a_name(app: Application) {
    app.post("/settings/mcp-tokens")
        .from("/settings")
        .form([("name", " ")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_empty("mcp_tokens").await;
}

#[laravel::test]
async fn revoking_a_token_locks_its_agent_out(app: Application) {
    let (token, plain) = McpToken::issue("Claude").await.unwrap();
    let (_, other) = McpToken::issue("n8n").await.unwrap();

    app.delete(format!("/settings/mcp-tokens/{}", token.id))
        .from("/settings")
        .await
        .assert_redirect_back();

    ping(&app, &plain).await.assert_status(401);
    ping(&app, &other).await.assert_ok();
}
