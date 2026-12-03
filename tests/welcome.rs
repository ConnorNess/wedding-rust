use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_requires_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn signed_in_users_can_view_the_welcome_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
    Ok(())
}
