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
        .with_session(json!({"account_access_version": user.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
    Ok(())
}
