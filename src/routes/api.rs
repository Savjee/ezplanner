use laravel::prelude::*;

use crate::http::handlers::api::{overview, today};

pub fn routes(route: &mut Router) {
    route.get("/today", today::index);
    route.get("/overview", overview::index);
}
