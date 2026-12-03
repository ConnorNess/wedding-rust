use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::config::services::AdminBootstrap;
use crate::models::{Role, User};
use laravel::config::Section;

#[derive(Deserialize, Validate)]
struct AdminDetails {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255))]
    email: String,
}

/// Create an administrator without changing any existing account.
#[command("admin:create")]
async fn create_admin(name: String, email: String, console: &mut Console) -> laravel::Result<u8> {
    let details = AdminDetails {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
    };
    details.validate().await?;

    if User::query().filter(User::email.eq(&details.email)).exists().await? {
        console.error("An account with that email already exists.");
        return Ok(1);
    }

    let password = console.password("Choose an admin password").required(true).await?;

    save_admin(details, &password, console).await
}

/// Provision the configured administrator once, leaving existing credentials unchanged.
#[command("admin:bootstrap")]
async fn bootstrap(config: Section<AdminBootstrap>, console: &mut Console) -> laravel::Result<u8> {
    if config.name.is_none() && config.email.is_none() && config.password_file.is_none() {
        return Ok(0);
    }
    let (Some(name), Some(email), Some(password_file)) = (&config.name, &config.email, &config.password_file) else {
        console.error("Set WEDDING_ADMIN_NAME, WEDDING_ADMIN_EMAIL and WEDDING_ADMIN_PASSWORD_FILE together.");
        return Ok(1);
    };
    let details = AdminDetails {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
    };
    details.validate().await?;
    if let Some(user) = User::query().filter(User::email.eq(&details.email)).first().await? {
        if user.role == Role::Admin {
            console.info("Admin already exists; credentials unchanged.");
            return Ok(0);
        }
        console.error("That email belongs to a non-admin account; no changes made.");
        return Ok(1);
    }
    let password = tokio::fs::read_to_string(password_file).await?;
    save_admin(details, password.trim_end_matches(['\r', '\n']), console).await
}

async fn save_admin(details: AdminDetails, password: &str, console: &mut Console) -> laravel::Result<u8> {
    if password.chars().count() < 12 || password.len() > 72 {
        console.error("Use at least 12 characters and at most 72 bytes.");
        return Ok(1);
    }

    create!(User {
        name: details.name,
        email: details.email,
        password,
        role: Role::Admin,
    })
    .await?;
    console.success("Admin account created.");
    Ok(0)
}
