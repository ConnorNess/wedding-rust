use app::models::{AccessCredential, Role, User, UserSummary};
use laravel::db;
use laravel::testing::prelude::*;

#[path = "../database/migrations/2026_12_03_000002_add_local_test_users.rs"]
mod sample_users;

#[laravel::test]
async fn sample_migration_skips_the_test_environment(app: Application) -> laravel::Result<()> {
    db::transaction(async |tx| sample_users::migrate(tx).await).await?;
    app.assert_database_count("users", 0).await;
    Ok(())
}

#[laravel::test]
async fn local_samples_cover_tiers_and_working_sign_in_methods(app: Application) -> laravel::Result<()> {
    db::transaction(async |tx| sample_users::seed(tx).await).await?;
    for (role, count) in [
        (Role::Admin, 0),
        (Role::Betrothed, 3),
        (Role::ChiefAttendant, 2),
        (Role::WeddingParty, 3),
        (Role::Guest, 4),
    ] {
        assert_eq!(User::query().filter(User::role.eq(role)).count().await?, count);
    }
    app.assert_database_count("access_credentials", 4).await;
    for username in [
        "test.alex",
        "test.jordan",
        "test.morgan",
        "test.riley",
        "test.casey",
        "test.taylor",
        "test.robin",
        "test.avery",
    ] {
        app.post("/login")
            .form([("username", username), ("password", "testing")])
            .await
            .assert_redirect_to("/")
            .assert_authenticated();
    }
    for index in 1..=4 {
        app.post("/access")
            .form([("code", format!("TESTGUEST{index:011}"))])
            .await
            .assert_redirect_to("/")
            .assert_authenticated();
    }
    for user in User::query().get().await? {
        let credential = AccessCredential::query()
            .filter(AccessCredential::user_id.eq(user.id))
            .first()
            .await?;
        assert_eq!(UserSummary::new(user, credential.as_ref()).access_status, "Active");
    }
    Ok(())
}
