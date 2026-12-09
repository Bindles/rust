use laravel::routing::Router;
use laravel::testing::prelude::*;

fn app_with_a_form() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.post("/profile", async || "saved");
            });
        })
        .create()
}

#[laravel::test(app = app_with_a_form)]
async fn an_expired_inertia_form_returns_to_its_page(app: Application) {
    app.post("/profile")
        .header("x-inertia", "true")
        .header("sec-fetch-site", "cross-site")
        .header("referer", "/profile")
        .form([("_token", "stale")])
        .await
        .assert_status(303)
        .assert_redirect_to("/profile");
}
