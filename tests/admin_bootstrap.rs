use app::models::{Role, User};
use laravel::testing::prelude::*;

fn bootstrap_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("WEDDING_ADMIN_NAME", "Site owner"),
            ("WEDDING_ADMIN_EMAIL", "bootstrap@example.com"),
            ("WEDDING_ADMIN_USERNAME", "bootstrap"),
            (
                "WEDDING_ADMIN_PASSWORD_FILE",
                "/tmp/wedding-admin-bootstrap-test-password",
            ),
        ])
        .create()
}

#[laravel::test(app = bootstrap_app)]
async fn bootstrap_provisions_once_without_resetting_credentials(app: Application) -> laravel::Result<()> {
    let path = "/tmp/wedding-admin-bootstrap-test-password";
    tokio::fs::write(path, "simple\n").await?;
    app.command("admin:bootstrap").await.assert_successful();
    tokio::fs::remove_file(path).await?;
    app.command("admin:bootstrap").await.assert_successful();
    let user = User::query()
        .filter(User::email.eq("bootstrap@example.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(user.role, Role::Admin);
    assert!(laravel::hash::check("simple", user.password.as_ref().unwrap()).await);
    app.assert_database_count("users", 1).await;
    Ok(())
}

#[laravel::test(app = bootstrap_app)]
async fn bootstrap_does_not_promote_existing_guests(app: Application) -> laravel::Result<()> {
    let user = laravel::model::create!(User {
        name: "Guest",
        email: "bootstrap@example.com",
        username: "bootstrap",
        password: "guest-test-password",
    })
    .await?;
    app.command("admin:bootstrap").await.assert_failed();
    assert_eq!(User::find_or_fail(user.id).await?.role, Role::Guest);
    Ok(())
}

fn incomplete_bootstrap_app() -> Application {
    app::testing::configure()
        .with_env("WEDDING_ADMIN_NAME", "Owner")
        .create()
}

#[laravel::test(app = incomplete_bootstrap_app)]
async fn incomplete_bootstrap_configuration_fails(app: Application) {
    app.command("admin:bootstrap").await.assert_failed();
    app.assert_database_count("users", 0).await;
}
