use std::collections::BTreeMap;

use laravel::time::ToSpan;
use laravel::time::civil::Date;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::schemars::{self, JsonSchema};
use rmcp::{tool, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{PlannerServer, ToolError, ToolResult, invalid, output};
use crate::config::planner::Planner;
use crate::models::{PlanningItem, Recipe};

const MAX_DAYS: usize = 366;
const MAX_RESULTS: u32 = 100;

#[derive(Deserialize, JsonSchema)]
struct Period {
    /// The first day, as YYYY-MM-DD. Defaults to today. May lie in the past.
    #[schemars(with = "Option<String>")]
    from: Option<Date>,
    /// The last day, as YYYY-MM-DD. Defaults to the number of days the planner shows.
    #[schemars(with = "Option<String>")]
    to: Option<Date>,
}

#[derive(Deserialize, JsonSchema)]
struct Entry {
    /// The day, as YYYY-MM-DD.
    #[schemars(with = "String")]
    date: Date,
    /// One of the planner's sections.
    section: String,
    /// The text to save, at most 255 characters. An empty text clears the entry.
    value: String,
}

#[derive(Deserialize, JsonSchema)]
struct Popular {
    /// How many dishes to return, from 1 to 100. Defaults to 25.
    limit: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
struct Search {
    /// The text to look for, ignoring case.
    query: String,
    /// Only search this section.
    section: Option<String>,
    /// How many entries to return, from 1 to 100. Defaults to 25.
    limit: Option<u32>,
}

#[tool_router(router = planning_tools, vis = "pub(super)")]
impl PlannerServer {
    /// Read the planner: every day in a period with its filled-in entries by section, and the recipe of each entry that has one. Days without entries are included, so gaps are visible.
    #[tool(annotations(title = "Read the planning", read_only_hint = true, open_world_hint = false))]
    async fn get_planning(&self, Parameters(period): Parameters<Period>) -> ToolResult {
        let days = period.days(self.planner.days)?;
        let items = PlanningItem::filled_between(days[0], days[days.len() - 1]).await?;
        let recipes = Recipe::alphabetical().await?;

        let days: Vec<Value> = days
            .into_iter()
            .map(|date| {
                let entries: BTreeMap<_, _> = items
                    .iter()
                    .filter(|item| item.day() == date)
                    .map(|item| (&item.section, &item.value))
                    .collect();
                let recipe_names: BTreeMap<_, _> = items
                    .iter()
                    .filter(|item| item.day() == date)
                    .filter_map(|item| Some((&item.section, &Recipe::matching(&recipes, item.value.as_deref()?)?.name)))
                    .collect();

                json!({ "date": date, "weekday": weekday(date), "entries": entries, "recipes": recipe_names })
            })
            .collect();

        output(json!({ "today": laravel::time::today(), "sections": self.planner.sections, "days": days }))
    }

    /// Fill in one section of one day, replacing what was there. Returns the previous text.
    #[tool(annotations(
        title = "Fill in an entry",
        read_only_hint = false,
        destructive_hint = true,
        idempotent_hint = true,
        open_world_hint = false
    ))]
    async fn set_planning_entry(&self, Parameters(entry): Parameters<Entry>) -> ToolResult {
        let section = known_section(&self.planner, &entry.section)?;
        let value = Some(entry.value.trim()).filter(|value| !value.is_empty());

        if value.is_some_and(|value| value.chars().count() > 255) {
            return Err(invalid("The value may not be longer than 255 characters."));
        }

        let previous = PlanningItem::find_entry(entry.date, section).await?;
        PlanningItem::save_entry(entry.date, section, value.map(str::to_owned)).await?;

        output(json!({
            "date": entry.date,
            "weekday": weekday(entry.date),
            "section": section,
            "value": value,
            "previous_value": previous.and_then(|item| item.value),
        }))
    }

    /// List the dishes the family ate most often up to today, with how many times.
    #[tool(annotations(title = "Popular dishes", read_only_hint = true, open_world_hint = false))]
    async fn popular_dishes(&self, Parameters(popular): Parameters<Popular>) -> ToolResult {
        let dishes = PlanningItem::popular(&self.planner.meals_section, limit(popular.limit)).await?;

        output(json!({ "dishes": dishes }))
    }

    /// Search past and upcoming entries by text, newest first, such as to see when a dish was last eaten.
    #[tool(annotations(title = "Search the planning", read_only_hint = true, open_world_hint = false))]
    async fn search_planning(&self, Parameters(search): Parameters<Search>) -> ToolResult {
        let query = search.query.trim();
        if query.is_empty() {
            return Err(invalid("The query may not be empty."));
        }
        let section = search
            .section
            .as_deref()
            .map(|section| known_section(&self.planner, section))
            .transpose()?;

        let entries: Vec<Value> = PlanningItem::search(query, section, limit(search.limit))
            .await?
            .iter()
            .map(|item| json!({ "date": item.day(), "section": item.section, "value": item.value }))
            .collect();

        output(json!({ "entries": entries }))
    }
}

impl Period {
    /// Every day of the period, of which there is at least one...
    fn days(&self, days_ahead: i64) -> Result<Vec<Date>, ToolError> {
        let from = self.from.unwrap_or_else(laravel::time::today);
        let to = self.to.unwrap_or_else(|| from.saturating_add(days_ahead.days()));

        if to < from {
            return Err(invalid(format!("The period ends on {to}, before it starts on {from}.")));
        }

        let days: Vec<Date> = from
            .series(1.day())
            .take_while(|day| *day <= to)
            .take(MAX_DAYS + 1)
            .collect();

        if days.len() > MAX_DAYS {
            return Err(invalid(format!("The period may not be longer than {MAX_DAYS} days.")));
        }

        Ok(days)
    }
}

/// The section as it's configured, whatever case the agent wrote it in...
fn known_section<'a>(planner: &'a Planner, name: &str) -> Result<&'a str, ToolError> {
    let sections = &planner.sections;

    sections
        .iter()
        .find(|section| section.to_lowercase() == name.trim().to_lowercase())
        .map(String::as_str)
        .ok_or_else(|| {
            invalid(format!(
                "There is no section \"{name}\". Choose one of: {}.",
                sections.join(", ")
            ))
        })
}

fn limit(requested: Option<u32>) -> u32 {
    requested.unwrap_or(25).clamp(1, MAX_RESULTS)
}

fn weekday(date: Date) -> String {
    date.strftime("%A").to_string()
}
