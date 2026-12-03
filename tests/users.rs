use app::models::{Role, User};
use laravel::testing::prelude::*;

async fn account(role: Role) -> laravel::Result<User> {
    User::factory().state(move |user, _| user.role(role)).create().await
}

fn details(role: &str) -> serde_json::Value {
    json!({ "name": "Alex", "email": "alex@example.com", "role": role })
}

#[laravel::test]
async fn users_are_sorted_by_tier_then_name_before_pagination(app: Application) -> laravel::Result<()> {
    for index in (0..26).rev() {
        laravel::model::create!(User {
            name: format!("Guest {index:02}")
        })
        .await?;
    }
    for (name, role) in [
        ("Zulu Partner", Role::Betrothed),
        ("A Party", Role::WeddingParty),
        ("Alpha Partner", Role::Betrothed),
        ("A Attendant", Role::ChiefAttendant),
    ] {
        laravel::model::create!(User { name, role }).await?;
    }
    let actor = account(Role::Admin).await?;
    app.get("/users")
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("users.data.0.id", actor.id)
        .equals("users.data.1.name", "Alpha Partner")
        .equals("users.data.2.name", "Zulu Partner")
        .equals("users.data.3.role", "chief_attendant")
        .equals("users.data.4.role", "wedding_party")
        .equals("users.data.5.name", "Guest 00")
        .equals("users.data.24.name", "Guest 19");
    app.get("/users?page=2")
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("users.data.0.name", "Guest 20");
    Ok(())
}

#[laravel::test]
async fn visitors_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let target = account(Role::Guest).await?;
    for path in [
        "/users".to_owned(),
        "/users/create".to_owned(),
        format!("/users/{}/edit", target.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
    }
    app.post("/users")
        .form([("name", "Alex")])
        .await
        .assert_redirect_to("/login");
    app.put(format!("/users/{}", target.id))
        .form([("name", "Alex")])
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn lower_tiers_are_denied_user_management(app: Application) -> laravel::Result<()> {
    let target = account(Role::Guest).await?;
    for role in [Role::ChiefAttendant, Role::WeddingParty, Role::Guest] {
        let actor = account(role).await?;
        app.get("/users")
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .await
            .assert_forbidden();
        app.get("/users/create")
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .await
            .assert_forbidden();
        app.get(format!("/users/{}/edit", target.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .await
            .assert_forbidden();
        app.post("/users")
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(details("guest"))
            .await
            .assert_forbidden();
        app.put(format!("/users/{}", target.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(details("betrothed"))
            .await
            .assert_forbidden();
    }
    let saved = User::find_or_fail(target.id).await?;
    assert_eq!(saved.role, Role::Guest);
    assert_eq!(saved.name, target.name);
    Ok(())
}

#[laravel::test]
async fn admins_can_view_user_pages_without_exposing_secrets(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    let target = account(Role::Guest).await?;
    app.get("/users")
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .has("users.data")
        .missing("users.data.0.password")
        .missing("users.data.0.remember_token");
    app.get("/users/create")
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Form");
    app.get(format!("/users/{}/edit", target.id))
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Form")
        .missing("account.password")
        .missing("account.remember_token");
    Ok(())
}

#[laravel::test]
async fn betrotheds_can_create_each_non_admin_role(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Betrothed).await?;
    for (index, (value, role)) in [
        ("betrothed", Role::Betrothed),
        ("chief_attendant", Role::ChiefAttendant),
        ("wedding_party", Role::WeddingParty),
        ("guest", Role::Guest),
    ]
    .into_iter()
    .enumerate()
    {
        let mut input = details(value);
        input["email"] = json!(format!("PERSON{index}@example.com"));
        app.post("/users")
            .acting_as(&admin)
            .with_session(json!({"account_access_version": admin.access_version}))
            .json(input)
            .await
            .assert_ok()
            .assert_inertia()
            .component("users/Access")
            .has_flash("access");
        let saved = User::query()
            .filter(User::email.eq(format!("person{index}@example.com")))
            .first()
            .await?
            .unwrap();
        assert_eq!(saved.role, role);
        assert!(saved.password.is_none());
        assert!(saved.username.is_none());
    }
    Ok(())
}

#[laravel::test]
async fn admins_can_edit_a_users_details_and_role(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    let target = account(Role::Guest).await?;
    let path = format!("/users/{}", target.id);
    app.put(&path)
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(json!({"name": "New name", "email": target.email, "role": "betrothed", "confirm_access_change": true}))
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Access")
        .has_flash("access");
    let saved = User::find_or_fail(target.id).await?;
    assert_eq!(saved.name, "New name");
    assert_eq!(saved.role, Role::Betrothed);
    assert!(saved.password.is_none());
    app.put(&path)
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(json!({"name": "New name", "email": "NEW@example.com", "role": "wedding_party", "confirm_access_change": true}))
        .await
        .assert_redirect_to("/users");
    assert_eq!(
        User::find_or_fail(target.id).await?.email.as_deref(),
        Some("new@example.com")
    );
    Ok(())
}

#[laravel::test]
async fn forged_admin_roles_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    let target = account(Role::Guest).await?;
    app.post("/users")
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(details("admin"))
        .await
        .assert_status(422)
        .assert_invalid(&["role"]);
    app.put(format!("/users/{}", target.id))
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(details("admin"))
        .await
        .assert_status(422)
        .assert_invalid(&["role"]);
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Guest);
    app.assert_database_count("users", 2).await;
    Ok(())
}

#[laravel::test]
async fn admin_accounts_cannot_be_edited_on_the_web(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    for target in [&admin, &account(Role::Admin).await?] {
        app.get(format!("/users/{}/edit", target.id))
            .acting_as(&admin)
            .with_session(json!({"account_access_version": admin.access_version}))
            .await
            .assert_forbidden();
        app.put(format!("/users/{}", target.id))
            .acting_as(&admin)
            .with_session(json!({"account_access_version": admin.access_version}))
            .json(details("guest"))
            .await
            .assert_forbidden();
        assert_eq!(User::find_or_fail(target.id).await?.role, Role::Admin);
    }
    Ok(())
}

#[laravel::test]
async fn invalid_user_details_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    let target = account(Role::Guest).await?;
    app.post("/users")
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(json!({"name": "", "email": "invalid", "role": "unknown", "password": "short"}))
        .await
        .assert_status(422)
        .assert_invalid(&["name", "email", "role"]);
    let mut duplicate = details("guest");
    duplicate["email"] = json!(target.email);
    app.post("/users")
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(duplicate)
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);
    app.put(format!("/users/{}", target.id))
        .acting_as(&admin)
        .with_session(json!({"account_access_version": admin.access_version}))
        .json(json!({"name": "Alex", "email": admin.email, "role": "guest"}))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);
    app.assert_database_count("users", 2).await;
    Ok(())
}

#[laravel::test]
async fn login_returns_admins_to_the_requested_users_page(app: Application) -> laravel::Result<()> {
    let admin = account(Role::Admin).await?;
    app.get("/users")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
    app.post("/login")
        .with_session(json!({"url.intended": "/users"}))
        .form([
            ("username", admin.username.as_deref().unwrap()),
            ("password", "password"),
        ])
        .await
        .assert_redirect_to("/users");
    Ok(())
}
