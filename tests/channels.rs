use app::models::User;
use laravel::testing::prelude::*;

fn channel(id: u64) -> String {
    format!("private-example-channel.{id}")
}

#[laravel::test]
async fn a_guest_cannot_authorize_the_example_private_channel(app: Application) {
    let response = app
        .post("/broadcasting/auth")
        .header("sec-fetch-site", "same-origin")
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(1) }))
        .await;

    assert!(
        response.status() == 401 || response.status() == 403,
        "a guest must be refused, got {}",
        response.status()
    );
    assert!(
        !response.text().contains("\"auth\""),
        "a guest must not receive a subscription grant"
    );
}

#[laravel::test]
async fn a_user_can_authorize_their_own_example_private_channel(app: Application) {
    let user = User::factory().create().await.expect("user");

    let response = app
        .post("/broadcasting/auth")
        .acting_as(&user)
        .header("sec-fetch-site", "same-origin")
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(user.id) }))
        .await;

    assert_eq!(
        response.status(),
        200,
        "owner grant failed: headers {:?} body {}",
        response.headers(),
        response.text()
    );
    assert!(
        response.text().contains("\"auth\""),
        "the owner must receive a subscription grant"
    );
}

#[laravel::test]
async fn a_user_cannot_authorize_another_users_example_private_channel(app: Application) {
    let owner = User::factory().create().await.expect("owner");
    let other = User::factory().create().await.expect("other");

    app.post("/broadcasting/auth")
        .acting_as(&other)
        .header("sec-fetch-site", "same-origin")
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(owner.id) }))
        .await
        .assert_forbidden();
}
