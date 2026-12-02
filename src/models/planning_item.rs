use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime, Time};
use serde::Serialize;

#[model]
pub struct PlanningItem {
    pub id: i64,
    /// Laravel PHP stored `date` columns as `2024-07-11 00:00:00` on SQLite, so the existing rows
    /// decode as a midnight `DateTime` rather than a `Date`...
    pub date: DateTime,
    pub section: String,
    pub value: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl PlanningItem {
    /// Laravel PHP stored days as midnight, so lookups compare against the same text...
    pub fn stored_date(day: Date) -> DateTime {
        day.to_datetime(Time::midnight())
    }

    /// The dishes eaten most often up to today, counting "Pasta" and " pasta" as one, and skipping "/"...
    pub async fn popular_meals(section: &str, limit: i64) -> laravel::Result<Vec<PopularMeal>> {
        let today = Self::stored_date(laravel::time::today());

        db::query!(
            "SELECT MIN(TRIM(value)) AS name, COUNT(*) AS times
            FROM planning_items
            WHERE section = {section} AND date <= {today}
                AND value IS NOT NULL AND TRIM(value) NOT IN ('', '/')
            GROUP BY LOWER(TRIM(value))
            ORDER BY times DESC, name
            LIMIT {limit}"
        )
        .select_as::<PopularMeal>()
        .await
    }

    pub fn day(&self) -> Date {
        self.date.date()
    }

    /// The JSON shape the existing API clients read.
    pub fn summary(&self) -> Summary<'_> {
        Summary {
            date: self.day(),
            section: &self.section,
            value: self.value.as_deref(),
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct Summary<'a> {
    pub date: Date,
    pub section: &'a str,
    pub value: Option<&'a str>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[derive(Serialize, db::FromRow)]
pub struct PopularMeal {
    pub name: String,
    pub times: i64,
}
