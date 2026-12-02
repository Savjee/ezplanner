use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::config::planner::Planner;
use crate::models::PlanningItem;

#[laravel::input]
pub struct SavePlanningItem {
    #[validate(required)]
    pub date: Date,
    #[validate(required)]
    pub section: String,
    #[validate(max_length(255))]
    pub value: Option<String>,
}

impl ValidatesRequest for SavePlanningItem {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let sections = laravel::config().section::<Planner>().sections.clone();

        Ok(rules.field("section", [Rule::one_of(sections)]))
    }
}

pub async fn store(Valid(input): Valid<SavePlanningItem>) -> laravel::Result<Redirect> {
    let value = input.value.filter(|value| !value.trim().is_empty());

    PlanningItem::update_or_create(
        PlanningItem::date.eq(PlanningItem::stored_date(input.date)) & PlanningItem::section.eq(&input.section),
        create!(PlanningItem { value, .. }),
    )
    .await?;

    Ok(Redirect::back())
}
