use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::Html;

use super::ingress_path;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            base_path => ingress_path(request.header("x-ingress-path")).to_owned(),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config
            .resolve_url_using(|request| format!("{}{}", ingress_path(request.header("x-ingress-path")), request.url()))
    }

    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let html = page.view("app").render()?;
        let base = page
            .page()
            .props
            .get("base_path")
            .and_then(|base| base.as_str())
            .unwrap_or("");

        if base.is_empty() {
            return Ok(html);
        }

        // Vite's tags load the assets from the root, which the ingress doesn't serve. The page data escapes
        // its slashes, so only the tags match.
        Ok(Html::raw(
            html.as_str().replace("=\"/build/", &format!("=\"{base}/build/")),
        ))
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
