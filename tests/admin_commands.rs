use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn command_creates_an_admin(app: Application) -> laravel::Result<()> {
    app.command_args(["admin:create", "Site owner", "OWNER@example.com"])
        .expects_password("Choose an admin password", "simple")
        .await
        .assert_successful();
    let user = User::query()
        .filter(User::email.eq("owner@example.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(user.name, "Site owner");
    assert_eq!(user.role, Role::Admin);
    assert!(laravel::hash::check("simple", user.password.as_ref().unwrap()).await);
    Ok(())
}

#[laravel::test]
async fn command_does_not_promote_or_overwrite_an_existing_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.command_args(["admin:create", "Replacement", user.email.as_deref().unwrap()])
        .await
        .assert_failed();
    let saved = User::find_or_fail(user.id).await?;
    assert_eq!(saved.role, Role::Guest);
    assert_eq!(saved.name, user.name);
    assert!(laravel::hash::check("password", saved.password.as_ref().unwrap()).await);
    Ok(())
}

#[laravel::test]
async fn command_rejects_invalid_account_details(app: Application) {
    app.command_args(["admin:create", "Owner", "invalid-email"])
        .await
        .assert_failed();
    app.command_args(["admin:create", " ", "owner@example.com"])
        .await
        .assert_failed();
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn command_rejects_a_short_password(app: Application) {
    app.command_args(["admin:create", "Owner", "owner@example.com"])
        .expects_password("Choose an admin password", "short")
        .await
        .assert_failed();
    app.assert_database_count("users", 0).await;
}
