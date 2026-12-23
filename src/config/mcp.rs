use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Mcp {
    /// The bearer token agents send to `/mcp`. Without it, the MCP server stays off.
    #[env("MCP_TOKEN")]
    pub token: Option<String>,
}
