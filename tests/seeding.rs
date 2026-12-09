use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_default_seeder_can_run_twice(app: Application) -> laravel::Result<()> {
    seeders::database().await?;
    seeders::database().await?;

    app.assert_database_count("users", 1).await;

    Ok(())
}
