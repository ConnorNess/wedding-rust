use laravel::db::{self, AnyTransaction};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !laravel::config().app.env.is_local() {
        return Ok(());
    }

    seed(tx).await
}

pub async fn seed(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let now: Timestamp = laravel::now().into();
    let password = laravel::hash::make("testing").await?;
    for (name, username, email, role) in [
        ("Test Alex", "test.alex", Some("test.alex@example.test"), "betrothed"),
        ("Test Jordan", "test.jordan", None, "betrothed"),
        (
            "Test Morgan",
            "test.morgan",
            Some("test.morgan@example.test"),
            "chief_attendant",
        ),
        (
            "Test Riley",
            "test.riley",
            Some("test.riley@example.test"),
            "wedding_party",
        ),
        ("Test Casey", "test.casey", None, "wedding_party"),
        ("Test Taylor", "test.taylor", None, "betrothed"),
        ("Test Robin", "test.robin", None, "chief_attendant"),
        ("Test Avery", "test.avery", None, "wedding_party"),
    ] {
        db::query!(
            tx,
            "INSERT INTO users (name, username, email, role, password, created_at, updated_at)
             VALUES ({name}, {username}, {email}, {role}, {password}, {now}, {now})"
        )
        .insert()
        .await?;
    }

    for (index, (name, email)) in [
        ("Test Sam", Some("test.sam@example.test")),
        ("Test Charlie", None),
        ("Test Jamie", None),
        ("Test Drew", None),
    ]
    .into_iter()
    .enumerate()
    {
        let user_id = db::query!(
            tx,
            "INSERT INTO users (name, email, role, created_at, updated_at)
             VALUES ({name}, {email}, 'guest', {now}, {now}) RETURNING id"
        )
        .insert_returning_id()
        .await?
        .expect("inserted test guest");
        let secret_hash = digest(&format!("TESTGUEST{:011}", index + 1));
        db::query!(
            tx,
            "INSERT INTO access_credentials (user_id, purpose, secret_hash, created_at, updated_at)
             VALUES ({user_id}, 'guest_access', {secret_hash}, {now}, {now})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

fn digest(secret: &str) -> String {
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
