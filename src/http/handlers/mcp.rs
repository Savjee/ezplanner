use std::sync::Arc;

use laravel::config::Section;
use laravel::context::Context;
use laravel::prelude::*;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

use crate::config::planner::Planner;
use crate::mcp::PlannerServer;

/// Hand the request to the MCP SDK, which speaks the protocol.
pub async fn handle(planner: Section<Planner>, request: Request) -> laravel::Result<Response> {
    let server = PlannerServer::new(Context::current().or_abort(500)?, Planner::clone(&planner));

    // Laravel already checks the host against `APP_URL`, and agents aren't web pages with an origin...
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .disable_allowed_hosts()
        .enforce_origin_validation();

    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    let response = service.handle(request.into_http()).await;

    Ok(Response::from_http(response.map(axum::body::Body::new)))
}
