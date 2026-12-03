use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_sign_in_with_their_provisioned_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/login")
        .form([
            ("email", user.email.as_deref().unwrap().to_uppercase().as_str()),
            ("password", "password"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test]
async fn invalid_credentials_do_not_sign_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/login")
        .json(json!({"email": user.email, "password": "wrong"}))
        .await
        .assert_status(422)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/login")
            .json(json!({"email": "missing@example.com", "password": "wrong"}))
            .await
            .assert_status(422);
    }
    app.post("/login")
        .json(json!({"email": "missing@example.com", "password": "wrong"}))
        .await
        .assert_status(429)
        .assert_guest();
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn signed_in_users_skip_the_login_landing_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/login").acting_as(&user).await.assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn public_registration_is_unavailable(app: Application) {
    app.get("/register").await.assert_not_found();
    app.post("/register").await.assert_not_found();
    app.post("/logout").await.assert_redirect_to("/login");
}
