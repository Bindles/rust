use laravel::testing::prelude::*;

#[laravel::test]
async fn the_health_endpoint_reports_ok(app: Application) {
    app.get("/up").await.assert_ok();
}
