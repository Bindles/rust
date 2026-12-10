use app::models::User;
use laravel::config::broadcasting::Reverb;
use laravel::testing::prelude::*;

fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.broadcasting.default = "reverb".into();
            config
                .broadcasting
                .add_connection("reverb", Reverb::new("app", "key", "secret"));
        })
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn guests_cannot_authorize_the_example_private_channel(app: Application) {
    app.post("/broadcasting/auth")
        .form([("socket_id", "3.97"), ("channel_name", "private-example-channel")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = app_with_reverb)]
async fn members_can_authorize_the_example_private_channel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([("socket_id", "3.97"), ("channel_name", "private-example-channel")])
        .await
        .assert_ok();

    Ok(())
}
