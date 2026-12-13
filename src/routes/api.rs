use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/status", async || Json(json!({ "status": "ok" })));
}
