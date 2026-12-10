use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_authorize_the_example_private_channel(app: Application) {
    app.post("/broadcasting/auth")
        .form([("socket_id", "3.97"), ("channel_name", "private-example-channel")])
        .await
        .assert_forbidden();
}
