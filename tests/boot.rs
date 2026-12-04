use laravel::testing::prelude::*;

#[laravel::test]
async fn the_app_boots_and_reports_health(app: Application) {
    app.get("/up").await.assert_ok();
}
