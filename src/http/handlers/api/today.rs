use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::PlanningItem;

pub async fn index() -> laravel::Result<Json<Value>> {
    let today = PlanningItem::stored_date(laravel::time::today());

    let items = PlanningItem::query()
        .filter(PlanningItem::date.eq(today) & PlanningItem::value.is_not_null())
        .order_by(PlanningItem::id.asc())
        .get()
        .await?;

    Ok(Json(json!(items.iter().map(PlanningItem::summary).collect::<Vec<_>>())))
}
