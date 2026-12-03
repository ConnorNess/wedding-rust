use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::models::{Role, User};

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

    if password.chars().count() < 12 || password.len() > 72 {
        console.error("Use at least 12 characters and at most 72 bytes.");
        return Ok(1);
    }

    create!(User {
        name: details.name,
        email: details.email,
        password: &password,
        role: Role::Admin,
    })
    .await?;
    console.success("Admin account created.");
    Ok(0)
}
