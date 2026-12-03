use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn command_creates_an_admin(app: Application) -> laravel::Result<()> {
    app.command_args(["admin:create", "Site owner", "OWNER"])
        .expects_password("Choose an admin password", "simple")
        .await
        .assert_successful();
    let user = User::query().filter(User::username.eq("owner")).first().await?.unwrap();
    assert_eq!(user.name, "Site owner");
    assert_eq!(user.role, Role::Admin);
    assert!(user.email.is_none());
    assert!(laravel::hash::check("simple", user.password.as_ref().unwrap()).await);
    Ok(())
}

#[laravel::test]
async fn command_does_not_promote_or_overwrite_an_existing_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.command_args(["admin:create", "Replacement", user.username.as_deref().unwrap()])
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
    app.command_args(["admin:create", "Owner", "invalid username"])
        .await
        .assert_failed();
    app.command_args(["admin:create", " ", "owner"]).await.assert_failed();
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn command_rejects_a_short_password(app: Application) {
    app.command_args(["admin:create", "Owner", "owner"])
        .expects_password("Choose an admin password", "short")
        .await
        .assert_failed();
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn admins_can_reset_their_password_only_through_the_command(app: Application) -> laravel::Result<()> {
    let user = User::factory().state(|user, _| user.role(Role::Admin)).create().await?;
    app.command_args(["admin:reset-password", user.username.as_deref().unwrap()])
        .expects_password("Choose an admin password", "simple")
        .await
        .assert_successful();
    let saved = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("simple", saved.password.as_ref().unwrap()).await);
    assert!(saved.access_version > user.access_version);
    let guest = User::factory().create().await?;
    app.command_args(["admin:reset-password", guest.username.as_deref().unwrap()])
        .await
        .assert_failed();
    Ok(())
}
