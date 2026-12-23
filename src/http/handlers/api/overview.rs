use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::PlanningItem;

pub async fn index() -> laravel::Result<Json<Value>> {
    let today = PlanningItem::stored_date(laravel::time::today());

    let items = PlanningItem::query()
        .filter(PlanningItem::date.ge(today) & PlanningItem::value.is_not_null())
        .order_by(PlanningItem::date.asc())
        .order_by(PlanningItem::id.asc())
        .get()
        .await?;

    let days: Vec<Value> = items
        .chunk_by(|a, b| a.date == b.date)
        .map(|day| {
            json!({
                // The Laravel PHP version's format, which Home Assistant reads.
                "date": format!("{}T00:00:00.000000Z", day[0].day()),
                "data": day.iter().map(PlanningItem::summary).collect::<Vec<_>>(),
            })
        })
        .collect();

    Ok(Json(json!(days)))
}
