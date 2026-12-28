use std::collections::HashMap;

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use serde_json::{Value, json};

use crate::config::planner::Planner;
use crate::models::{PlanningItem, Recipe};

#[derive(Serialize)]
struct Day {
    date: Date,
    values: HashMap<String, String>,
}

pub async fn index(planner: Section<Planner>) -> laravel::Result<Page> {
    let today = laravel::time::today();
    let last = today.checked_add(planner.days.days())?;

    let items = PlanningItem::filled_between(today, last).await?;

    let days: Vec<Day> = today
        .series(1.day())
        .take_while(|date| *date <= last)
        .map(|date| Day {
            date,
            values: items
                .iter()
                .filter(|item| item.day() == date)
                .filter_map(|item| Some((item.section.clone(), item.value.clone()?)))
                .collect(),
        })
        .collect();

    let mut suggestions = HashMap::new();
    for section in &planner.sections {
        let values = PlanningItem::popular(section, 50).await?;
        suggestions.insert(
            section.clone(),
            values.into_iter().map(|value| value.name).collect::<Vec<_>>(),
        );
    }

    let recipes: Vec<Value> = Recipe::alphabetical()
        .await?
        .iter()
        .map(|recipe| json!({ "id": recipe.id, "name": recipe.name }))
        .collect();

    Ok(inertia::render(
        "Planning",
        props! {
            sections => planner.sections.clone(),
            meals_section => planner.meals_section.clone(),
            days,
            suggestions,
            recipes,
        },
    ))
}
