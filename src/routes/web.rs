use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.fallback(async || {
        inertia::render(
            "Error",
            props! { error => serde_json::json!({ "status": 404, "message": "Not Found" }) },
        )
        .with_status(404)
    });
}
