use laravel::db;
use laravel::model::{create, model};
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

    /// Fill in a section of a day, replacing what was there; `None` clears it.
    pub async fn save_entry(day: Date, section: &str, value: Option<String>) -> laravel::Result<Self> {
        Self::update_or_create(
            Self::date.eq(Self::stored_date(day)) & Self::section.eq(section),
            create!(PlanningItem { value, .. }),
        )
        .await
    }

    pub async fn find_entry(day: Date, section: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::date.eq(Self::stored_date(day)) & Self::section.eq(section))
            .first()
            .await
    }

    /// The filled-in entries of a period, both days included.
    pub async fn filled_between(from: Date, to: Date) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::date.between(Self::stored_date(from), Self::stored_date(to)))
            .filter(Self::value.is_not_null())
            .order_by(Self::date.asc())
            .order_by(Self::id.asc())
            .get()
            .await
    }

    /// The entries containing a text, newest first.
    pub async fn search(text: &str, section: Option<&str>, limit: u32) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::value.contains(text))
            .when_some(section, |query, section| query.filter(Self::section.eq(section)))
            .order_by(Self::date.desc())
            .order_by(Self::id.desc())
            .limit(limit.into())
            .get()
            .await
    }

    /// A section's most used values up to today, counting "Pasta" and " pasta" as one, and skipping "/"...
    pub async fn popular(section: &str, limit: u32) -> laravel::Result<Vec<PopularValue>> {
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
        .select_as::<PopularValue>()
        .await
    }

    /// How often and when last each value of a section was planned up to today, grouped like [`Self::popular`].
    pub async fn eaten(section: &str) -> laravel::Result<Vec<Eaten>> {
        let today = Self::stored_date(laravel::time::today());

        db::query!(
            "SELECT MIN(TRIM(value)) AS name, COUNT(*) AS times, MAX(date) AS last_on
            FROM planning_items
            WHERE section = {section} AND date <= {today}
                AND value IS NOT NULL AND TRIM(value) NOT IN ('', '/')
            GROUP BY LOWER(TRIM(value))"
        )
        .select_as::<Eaten>()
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
pub struct PopularValue {
    pub name: String,
    pub times: i64,
}

#[derive(Serialize, db::FromRow)]
pub struct Eaten {
    pub name: String,
    pub times: i64,
    pub last_on: DateTime,
}
