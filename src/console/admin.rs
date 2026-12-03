use laravel::console::{Console, command};
use laravel::model::{create, update};
use laravel::validation::Validate;
use serde::Deserialize;

use crate::config::services::AdminBootstrap;
use crate::models::{Role, User};
use laravel::config::Section;

#[derive(Deserialize, Validate)]
struct AdminDetails {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, min_length(3), max_length(40), regex(r"\A[a-z0-9._-]+\z"))]
    username: String,
    #[validate(email, max_length(255))]
    email: Option<String>,
}

/// Create an administrator without changing any existing account.
#[command("admin:create")]
async fn create_admin(
    name: String,
    username: String,
    #[arg(long)] email: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let details = AdminDetails {
        name: name.trim().to_owned(),
        username: username.trim().to_ascii_lowercase(),
        email: email.map(|value| value.trim().to_lowercase()),
    };
    details.validate().await?;

    if account_exists(&details).await? {
        console.error("An account with that username or email already exists.");
        return Ok(1);
    }

    let password = console.password("Choose an admin password").required(true).await?;

    save_admin(details, &password, console).await
}

/// Provision the configured administrator once, leaving existing credentials unchanged.
#[command("admin:bootstrap")]
async fn bootstrap(config: Section<AdminBootstrap>, console: &mut Console) -> laravel::Result<u8> {
    if config.name.is_none() && config.username.is_none() && config.email.is_none() && config.password_file.is_none() {
        return Ok(0);
    }
    let (Some(name), Some(username), Some(password_file)) = (&config.name, &config.username, &config.password_file)
    else {
        console.error("Set WEDDING_ADMIN_NAME, WEDDING_ADMIN_USERNAME and WEDDING_ADMIN_PASSWORD_FILE together.");
        return Ok(1);
    };
    let details = AdminDetails {
        name: name.trim().to_owned(),
        username: username.trim().to_ascii_lowercase(),
        email: config.email.as_ref().map(|value| value.trim().to_lowercase()),
    };
    details.validate().await?;
    if let Some(user) = User::query()
        .filter(User::username.eq(&details.username))
        .first()
        .await?
    {
        if user.role == Role::Admin {
            console.info("Admin already exists; credentials unchanged.");
            return Ok(0);
        }
        console.error("That username belongs to a non-admin account; no changes made.");
        return Ok(1);
    }
    if account_exists(&details).await? {
        console.error("That email is already in use; no changes made.");
        return Ok(1);
    }
    let password = tokio::fs::read_to_string(password_file).await?;
    save_admin(details, password.trim_end_matches(['\r', '\n']), console).await
}

async fn save_admin(details: AdminDetails, password: &str, console: &mut Console) -> laravel::Result<u8> {
    if password.chars().count() < 6 || password.len() > 72 {
        console.error("Use at least 6 characters and at most 72 bytes.");
        return Ok(1);
    }

    create!(User {
        name: details.name,
        username: details.username,
        email: details.email,
        password,
        role: Role::Admin,
    })
    .await?;
    console.success("Admin account created.");
    Ok(0)
}

/// Reset an administrator's password and revoke their existing sessions.
#[command("admin:reset-password")]
async fn reset_password(username: String, console: &mut Console) -> laravel::Result<u8> {
    let Some(mut user) = User::query()
        .filter(User::username.eq(username.trim().to_ascii_lowercase()) & User::role.eq(Role::Admin))
        .first()
        .await?
    else {
        console.error("No administrator has that username.");
        return Ok(1);
    };
    let password = console.password("Choose an admin password").required(true).await?;
    if password.chars().count() < 6 || password.len() > 72 {
        console.error("Use at least 6 characters and at most 72 bytes.");
        return Ok(1);
    }
    laravel::db::transaction(async |_| {
        update!(user {
            password: &password,
            remember_token: None::<laravel::auth::RememberToken>
        })
        .await?;
        crate::actions::access::invalidate_sessions(user.id).await
    })
    .await?;
    console.success("Admin password reset; previous sessions revoked.");
    Ok(0)
}

async fn account_exists(details: &AdminDetails) -> laravel::Result<bool> {
    if User::query()
        .filter(User::username.eq(&details.username))
        .exists()
        .await?
    {
        return Ok(true);
    }
    if let Some(email) = &details.email {
        return User::query().filter(User::email.eq(email)).exists().await;
    }
    Ok(false)
}
