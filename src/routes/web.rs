use laravel::prelude::*;

use crate::http::handlers::{planning, planning_items};

pub fn routes(route: &mut Router) {
    route.get("/", planning::index);
    route.post("/planning-items", planning_items::store);

    route.fallback(async || laravel::abort(404));
}
