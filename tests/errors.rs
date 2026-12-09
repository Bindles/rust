use laravel::testing::prelude::*;

#[laravel::test]
async fn missing_pages_render_the_inertia_error_component(app: Application) {
    app.get("/missing")
        .await
        .assert_status(404)
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}
