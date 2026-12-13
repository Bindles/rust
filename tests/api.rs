use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_status_without_the_framework_version(app: Application) {
    let response = app.get("/api/status").await;

    response.assert_ok().assert_json(json!({ "status": "ok" }));
    assert!(
        !response.text().contains(laravel::VERSION),
        "the API must not disclose the framework version"
    );
}
