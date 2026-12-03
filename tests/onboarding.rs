use app::actions::access;
use app::models::{AccessPurpose, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_sign_in_with_reusable_codes_and_normalized_formatting(app: Application) -> laravel::Result<()> {
    let user = create!(User { name: "Guest" }).await?;
    let code = access::issue(user.id, AccessPurpose::GuestAccess).await?;
    let formatted = code
        .as_bytes()
        .chunks(4)
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();
    for input in [&code, &formatted] {
        let response = app.post("/access").form([("code", input.as_str())]).await;
        response.assert_redirect_to("/").assert_authenticated_as(&user);
        app.get("/").with_cookies_from(&response).await.assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn setup_creates_credentials_without_email_and_signs_in(app: Application) -> laravel::Result<()> {
    for (index, role) in [Role::Betrothed, Role::ChiefAttendant, Role::WeddingParty]
        .into_iter()
        .enumerate()
    {
        let user = create!(User { name: "Partner", role }).await?;
        let token = access::issue(user.id, AccessPurpose::AccountSetup).await?;
        let username = format!("PERSON{index}");
        let input =
            json!({ "token": token, "username": username, "password": "simple", "password_confirmation": "simple" });
        let response = app.post("/activate").json(input.clone()).await;
        response.assert_redirect_to("/").assert_authenticated_as(&user);
        app.get("/").with_cookies_from(&response).await.assert_ok();
        let saved = User::find_or_fail(user.id).await?;
        assert_eq!(saved.username, Some(username.to_lowercase()));
        assert!(saved.email.is_none());
        assert!(laravel::hash::check("simple", saved.password.as_ref().unwrap()).await);
        app.post("/activate")
            .json(input)
            .await
            .assert_status(422)
            .assert_invalid(&["token"]);
    }
    Ok(())
}

#[laravel::test]
async fn expired_setup_tokens_and_invalid_guest_codes_are_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Partner",
        role: Role::Betrothed
    })
    .await?;
    let token = access::issue(user.id, AccessPurpose::AccountSetup).await?;
    app.travel(7.days());
    app.post("/activate")
        .json(json!({ "token": token, "username": "partner", "password": "simple", "password_confirmation": "simple" }))
        .await
        .assert_status(422)
        .assert_invalid(&["token"])
        .assert_guest();
    app.post("/access")
        .json(json!({"code": "invalid"}))
        .await
        .assert_status(422)
        .assert_invalid(&["code"])
        .assert_guest();
    assert!(User::find_or_fail(user.id).await?.password.is_none());
    Ok(())
}

#[laravel::test]
async fn invalid_setup_does_not_consume_the_token(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;
    let user = create!(User {
        name: "Attendant",
        role: Role::ChiefAttendant
    })
    .await?;
    let token = access::issue(user.id, AccessPurpose::AccountSetup).await?;
    app.post("/activate").json(json!({"token": token, "username": existing.username, "password": "simple", "password_confirmation": "simple"}))
        .await.assert_status(422).assert_invalid(&["username"]);
    assert!(access::find(&token, AccessPurpose::AccountSetup).await?.is_some());
    app.post("/activate")
        .json(json!({"token": token, "username": "attendant", "password": "short", "password_confirmation": "short"}))
        .await
        .assert_status(422)
        .assert_invalid(&["password"]);
    assert!(access::find(&token, AccessPurpose::AccountSetup).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn admins_can_create_email_free_guests_and_secrets_are_shown_once(app: Application) -> laravel::Result<()> {
    let actor = User::factory().state(|user, _| user.role(Role::Admin)).create().await?;
    app.post("/users")
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .json(json!({"name": "Guest", "role": "guest", "password": "ignored", "username": "ignored"}))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .has_flash("access");
    let target = User::query().filter(User::name.eq("Guest")).first().await?.unwrap();
    assert!(target.password.is_none());
    assert!(target.username.is_none());
    assert!(target.email.is_none());
    app.get(format!("/users/{}/edit", target.id))
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .missing_flash("access");
    Ok(())
}

#[laravel::test]
async fn old_or_missing_session_versions_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    let code = access::issue(user.id, AccessPurpose::GuestAccess).await?;
    let response = app.post("/access").form([("code", code)]).await;
    response.assert_authenticated_as(&user);
    access::issue(user.id, AccessPurpose::GuestAccess).await?;
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn guests_cannot_use_password_sign_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/login")
        .json(json!({"username": user.username, "password": "password"}))
        .await
        .assert_status(422)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn failed_forms_do_not_flash_access_secrets(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Attendant",
        role: Role::ChiefAttendant
    })
    .await?;
    let token = access::issue(user.id, AccessPurpose::AccountSetup).await?;
    app.post("/activate")
        .from("/activate")
        .form([
            ("token", token.as_str()),
            ("username", "invalid username"),
            ("password", "simple"),
            ("password_confirmation", "simple"),
        ])
        .await
        .assert_invalid(&["username"])
        .assert_session_missing_input("token")
        .assert_session_missing_input("password");
    app.post("/access")
        .from("/access")
        .form([("code", "invalid-secret")])
        .await
        .assert_invalid(&["code"])
        .assert_session_missing_input("code");
    Ok(())
}

#[laravel::test]
async fn guest_access_attempts_are_throttled(app: Application) {
    for _ in 0..10 {
        app.post("/access")
            .json(json!({"code": "invalid"}))
            .await
            .assert_status(422);
    }
    app.post("/access")
        .json(json!({"code": "invalid"}))
        .await
        .assert_status(429);
}
