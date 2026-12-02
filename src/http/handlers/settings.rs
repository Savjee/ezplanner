use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::planner::Planner;
use crate::models::PlanningItem;

pub async fn show(planner: Section<Planner>) -> laravel::Result<Page> {
    let popular_meals = PlanningItem::popular_meals(&planner.meals_section, 10).await?;

    Ok(inertia::render("Settings", props! { popular_meals }))
}
