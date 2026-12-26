use laravel::inertia;
use laravel::prelude::*;

use crate::models::McpToken;

#[laravel::input]
#[validate(anyone)]
pub struct NewMcpToken {
    #[validate(required, max_length(100))]
    pub name: String,
}

pub async fn store(Valid(input): Valid<NewMcpToken>) -> laravel::Result<Redirect> {
    let (_, plain) = McpToken::issue(input.name.trim()).await?;

    inertia::flash("mcp_token", plain)?;

    Ok(Redirect::back())
}

pub async fn destroy(mcp_token: McpToken) -> laravel::Result<Redirect> {
    mcp_token.delete().await?;

    Ok(Redirect::back())
}
