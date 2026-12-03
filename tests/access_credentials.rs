use app::actions::access;
use app::models::{AccessCredential, AccessPurpose, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn accounts_can_have_no_email_username_or_password(_app: Application) -> laravel::Result<()> {
    for _ in 0..2 {
        let user = create!(User { name: "Guest" }).await?;
        assert!(user.email.is_none());
        assert!(user.username.is_none());
        assert!(user.password.is_none());
    }
    Ok(())
}

#[laravel::test]
async fn provided_emails_and_usernames_remain_unique(_app: Application) -> laravel::Result<()> {
    create!(User {
        name: "One",
        email: "one@example.com",
        username: "one"
    })
    .await?;
    assert!(
        create!(User {
            name: "Two",
            email: "one@example.com"
        })
        .await
        .is_err()
    );
    assert!(
        create!(User {
            name: "Two",
            username: "one"
        })
        .await
        .is_err()
    );
    Ok(())
}

#[laravel::test]
async fn guest_codes_are_hashed_reusable_and_replaceable(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let secret = access::issue(user.id, AccessPurpose::GuestAccess).await?;
    let credential = access::find(&secret, AccessPurpose::GuestAccess).await?.unwrap();
    assert_eq!(secret.len(), 20);
    assert_ne!(credential.secret_hash, secret);
    assert_eq!(credential.secret_hash.len(), 64);
    assert!(credential.expires_at.is_none());
    assert!(access::find(&secret, AccessPurpose::GuestAccess).await?.is_some());
    assert!(access::find(&secret, AccessPurpose::AccountSetup).await?.is_none());
    let replacement = access::issue(user.id, AccessPurpose::GuestAccess).await?;
    assert!(access::find(&secret, AccessPurpose::GuestAccess).await?.is_none());
    assert!(access::find(&replacement, AccessPurpose::GuestAccess).await?.is_some());
    assert_eq!(User::find_or_fail(user.id).await?.access_version, 2);
    assert_eq!(AccessCredential::query().count().await?, 1);
    let encoded = serde_json::to_string(&credential)?;
    assert!(!encoded.contains(&credential.secret_hash));
    Ok(())
}

#[laravel::test]
async fn setup_tokens_expire_in_seven_days(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let secret = access::issue(user.id, AccessPurpose::AccountSetup).await?;
    assert_eq!(secret.len(), 64);
    assert!(access::find(&secret, AccessPurpose::AccountSetup).await?.is_some());
    app.travel(7.days());
    assert!(access::consume(&secret).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn setup_tokens_can_only_be_consumed_once(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let secret = access::issue(user.id, AccessPurpose::AccountSetup).await?;
    assert_eq!(access::consume(&secret).await?, Some(user.id));
    assert_eq!(access::consume(&secret).await?, None);
    Ok(())
}
