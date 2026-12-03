use laravel::db::{self, col, values};
use laravel::model::{create, update};
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::{AccessCredential, AccessPurpose, Role, User};

pub async fn replace(user_id: i64) -> laravel::Result<String> {
    db::transaction(async |_| {
        let mut user = User::find_or_fail(user_id).await?;
        if user.role == Role::Admin {
            laravel::abort!(403);
        }
        update!(user {
            password: None::<laravel::hash::PasswordHash>,
            remember_token: None::<laravel::auth::RememberToken>
        })
        .await?;
        let purpose = if user.role == Role::Guest {
            update!(user {
                username: None::<String>
            })
            .await?;
            AccessPurpose::GuestAccess
        } else {
            AccessPurpose::AccountSetup
        };
        issue(user.id, purpose).await
    })
    .await
}

pub async fn revoke(user_id: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut user = User::find_or_fail(user_id).await?;
        if user.role == Role::Admin {
            laravel::abort!(403);
        }
        AccessCredential::query()
            .filter(AccessCredential::user_id.eq(user.id))
            .delete()
            .await?;
        update!(user {
            password: None::<laravel::hash::PasswordHash>,
            remember_token: None::<laravel::auth::RememberToken>
        })
        .await?;
        invalidate_sessions(user.id).await
    })
    .await
}

pub async fn invalidate_sessions(user_id: i64) -> laravel::Result<()> {
    db::table("users")
        .filter(col("id").eq(user_id))
        .update(values! { access_version: col("access_version") + 1 })
        .await?;
    Ok(())
}

pub async fn issue(user_id: i64, purpose: AccessPurpose) -> laravel::Result<String> {
    let secret = match purpose {
        AccessPurpose::GuestAccess => laravel::str::random(20).to_ascii_uppercase(),
        AccessPurpose::AccountSetup => laravel::str::random(64),
    };
    let expires_at = match purpose {
        AccessPurpose::GuestAccess => None,
        AccessPurpose::AccountSetup => Some(laravel::now() + 7.days()),
    };
    db::transaction(async |_| {
        AccessCredential::query()
            .filter(AccessCredential::user_id.eq(user_id))
            .delete()
            .await?;
        create!(AccessCredential {
            user_id,
            purpose,
            secret_hash: digest(&secret),
            expires_at
        })
        .await?;
        db::table("users")
            .filter(col("id").eq(user_id))
            .update(values! { access_version: col("access_version") + 1 })
            .await?;
        Ok(secret)
    })
    .await
}

pub async fn find(secret: &str, purpose: AccessPurpose) -> laravel::Result<Option<AccessCredential>> {
    AccessCredential::query()
        .filter(
            AccessCredential::secret_hash.eq(digest(secret))
                & AccessCredential::purpose.eq(purpose)
                & (AccessCredential::expires_at.is_null() | AccessCredential::expires_at.gt(laravel::now())),
        )
        .first()
        .await
}

pub async fn consume(secret: &str) -> laravel::Result<Option<i64>> {
    let Some(credential) = find(secret, AccessPurpose::AccountSetup).await? else {
        return Ok(None);
    };
    let deleted = AccessCredential::query()
        .filter(
            AccessCredential::id.eq(credential.id)
                & AccessCredential::secret_hash.eq(digest(secret))
                & AccessCredential::expires_at.gt(laravel::now()),
        )
        .delete()
        .await?;
    Ok((deleted == 1).then_some(credential.user_id))
}

pub fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .collect::<String>()
        .to_ascii_uppercase()
}

fn digest(secret: &str) -> String {
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
