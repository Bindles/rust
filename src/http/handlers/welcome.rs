use laravel::inertia::{self, Page, Props};

pub async fn show() -> Page {
    inertia::render("Welcome", Props::new())
}
