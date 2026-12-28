//! The Model Context Protocol server, which lets an agent read and fill in the planner.

mod planning;
mod recipes;

use laravel::context::Context;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::Value;

use crate::config::planner::Planner;

#[derive(Clone)]
pub struct PlannerServer {
    context: Context,
    planner: Planner,
    tools: ToolRouter<Self>,
}

impl PlannerServer {
    pub fn new(context: Context, planner: Planner) -> Self {
        Self {
            context,
            planner,
            tools: Self::planning_tools() + Self::recipe_tools(),
        }
    }
}

impl ServerHandler for PlannerServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("ezplanner", env!("CARGO_PKG_VERSION")))
            .with_instructions(instructions(&self.planner))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools.list_all()))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tools.get(name).cloned()
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        // The SDK calls tools from its own Tokio task, which starts without Laravel's context...
        let call = self.tools.call(ToolCallContext::new(self, request, context));

        self.context.clone().scope(call).await
    }
}

fn instructions(planner: &Planner) -> String {
    format!(
        "EZPlanner is a family's day planner. Every day has one short free-text entry per section, and the sections \
        are: {sections}. The section \"{meals}\" holds what the family eats that day. Entries are mostly in Dutch, and \
        a lone \"/\" is a placeholder, not a dish. Call get_planning before changing anything, because saving an entry \
        replaces what was there. Use popular_dishes and search_planning to suggest meals the family likes without \
        repeating recent ones. A dish may have a recipe with its ingredients and steps: get_planning names the recipe \
        of every entry that has one, and list_recipes returns the ingredients of several dishes at once, such as to \
        make a shopping list for the planned meals. Not every section holds dishes, so only look for recipes of \
        entries that are meals.",
        sections = planner.sections.join(", "),
        meals = planner.meals_section,
    )
}

/// Why a tool can't do what the agent asked, in a result it reads and can act on.
enum ToolError {
    Invalid(String),
    Failed(laravel::Error),
}

type ToolResult = Result<CallToolResult, ToolError>;

fn invalid(message: impl Into<String>) -> ToolError {
    ToolError::Invalid(message.into())
}

fn output(value: Value) -> ToolResult {
    Ok(CallToolResult::structured(value))
}

impl From<laravel::Error> for ToolError {
    fn from(error: laravel::Error) -> Self {
        Self::Failed(error)
    }
}

impl rmcp::handler::server::tool::IntoCallToolResult for ToolError {
    fn into_call_tool_result(self) -> Result<CallToolResponse, ErrorData> {
        let message = match self {
            Self::Invalid(message) => message,
            Self::Failed(error) => {
                laravel::report(error);

                "Something went wrong in EZPlanner. The details are in its log.".to_owned()
            }
        };

        Ok(CallToolResult::error(vec![ContentBlock::text(message)]).into())
    }
}
