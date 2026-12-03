use app::actions::access;
use app::models::{AccessCredential, AccessPurpose, Role, User, UserSummary};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn person(role: Role) -> laravel::Result<User> {
    if role == Role::Guest {
        return create!(User { name: "Guest", role }).await;
    }
    User::factory().state(move |user, _| user.role(role)).create().await
}

#[laravel::test]
async fn both_managers_can_replace_and_revoke_guest_access(app: Application) -> laravel::Result<()> {
    for role in [Role::Admin, Role::Betrothed] {
        let actor = person(role).await?;
        let guest = person(Role::Guest).await?;
        let code = access::issue(guest.id, AccessPurpose::GuestAccess).await?;
        let session = app.post("/access").form([("code", &code)]).await;
        session.assert_authenticated_as(&guest);
        let path = format!("/users/{}/access", guest.id);
        app.post(&path)
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_ok()
            .assert_inertia()
            .component("users/Access")
            .has_flash("access");
        assert!(access::find(&code, AccessPurpose::GuestAccess).await?.is_none());
        app.get("/")
            .with_cookies_from(&session)
            .await
            .assert_redirect_to("/login")
            .assert_guest();
        app.delete(&path)
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_redirect();
        assert_eq!(
            AccessCredential::query()
                .filter(AccessCredential::user_id.eq(guest.id))
                .count()
                .await?,
            0
        );
        assert!(User::find_or_fail(guest.id).await?.password.is_none());
    }
    Ok(())
}

#[laravel::test]
async fn betrotheds_can_recover_other_betrothed_accounts(app: Application) -> laravel::Result<()> {
    let actor = person(Role::Betrothed).await?;
    let target = person(Role::Betrothed).await?;
    let session = app
        .post("/login")
        .json(json!({"username": target.username, "password": "password"}))
        .await;
    session.assert_authenticated_as(&target);
    app.post(format!("/users/{}/access", target.id))
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .json(json!({"confirm": true}))
        .await
        .assert_ok()
        .assert_inertia()
        .has_flash("access");
    let saved = User::find_or_fail(target.id).await?;
    assert!(saved.password.is_none());
    assert_eq!(saved.username, target.username);
    app.get("/")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .json(json!({"username": target.username, "password": "password"}))
        .await
        .assert_status(422);
    let token = access::replace(target.id).await?;
    app.post("/activate").json(json!({"token": token, "username": target.username, "password": "simple", "password_confirmation": "simple"}))
        .await.assert_redirect_to("/").assert_authenticated_as(&target);
    Ok(())
}

#[laravel::test]
async fn access_changes_require_confirmation_and_protect_admins(app: Application) -> laravel::Result<()> {
    let target = person(Role::Guest).await?;
    let admin = person(Role::Admin).await?;
    for role in [Role::Admin, Role::Betrothed] {
        let actor = person(role).await?;
        for confirmation in [json!({}), json!({"confirm": false})] {
            app.post(format!("/users/{}/access", target.id))
                .acting_as(&actor)
                .with_session(json!({"account_access_version": actor.access_version}))
                .json(confirmation.clone())
                .await
                .assert_status(422)
                .assert_invalid(&["confirm"]);
            app.delete(format!("/users/{}/access", target.id))
                .acting_as(&actor)
                .with_session(json!({"account_access_version": actor.access_version}))
                .json(confirmation)
                .await
                .assert_status(422)
                .assert_invalid(&["confirm"]);
        }
        app.post(format!("/users/{}/access", admin.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_forbidden();
        app.delete(format!("/users/{}/access", admin.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_forbidden();
        app.post("/users")
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"name": "Owner", "role": "admin"}))
            .await
            .assert_status(422)
            .assert_invalid(&["role"]);
    }
    app.post(format!("/users/{}/access", target.id))
        .await
        .assert_redirect_to("/login");
    for role in [Role::ChiefAttendant, Role::WeddingParty, Role::Guest] {
        let actor = person(role).await?;
        app.post(format!("/users/{}/access", target.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_forbidden();
        app.delete(format!("/users/{}/access", target.id))
            .acting_as(&actor)
            .with_session(json!({"account_access_version": actor.access_version}))
            .json(json!({"confirm": true}))
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn role_transitions_clear_only_incompatible_credentials(app: Application) -> laravel::Result<()> {
    let actor = person(Role::Betrothed).await?;
    let roles = [
        (Role::Guest, "guest"),
        (Role::Betrothed, "betrothed"),
        (Role::ChiefAttendant, "chief_attendant"),
        (Role::WeddingParty, "wedding_party"),
    ];
    for (from, _) in roles {
        for (to, value) in roles {
            if from == to {
                continue;
            }
            let target = person(from).await?;
            let response = app
                .put(format!("/users/{}", target.id))
                .acting_as(&actor)
                .with_session(json!({"account_access_version": actor.access_version}))
                .json(json!({"name": "Changed", "role": value, "confirm_access_change": true}))
                .await;
            if from == Role::Guest || to == Role::Guest {
                response.assert_ok().assert_inertia().has_flash("access");
            } else {
                response.assert_redirect_to("/users");
            }
            let saved = User::find_or_fail(target.id).await?;
            assert_eq!(saved.role, to);
            assert!(saved.access_version > target.access_version);
            if from == Role::Guest || to == Role::Guest {
                assert!(saved.password.is_none());
                assert!(saved.username.is_none());
                let credential = AccessCredential::query()
                    .filter(AccessCredential::user_id.eq(target.id))
                    .first()
                    .await?
                    .unwrap();
                assert_eq!(
                    credential.purpose,
                    if to == Role::Guest {
                        AccessPurpose::GuestAccess
                    } else {
                        AccessPurpose::AccountSetup
                    }
                );
            } else {
                assert_eq!(saved.username, target.username);
                assert!(laravel::hash::check("password", saved.password.as_ref().unwrap()).await);
            }
        }
    }
    Ok(())
}

#[laravel::test]
async fn role_changes_require_confirmation(app: Application) -> laravel::Result<()> {
    let actor = person(Role::Betrothed).await?;
    let target = person(Role::Guest).await?;
    app.put(format!("/users/{}", target.id))
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .json(json!({"name": "Changed", "role": "betrothed"}))
        .await
        .assert_status(422)
        .assert_invalid(&["confirm_access_change"]);
    assert_eq!(User::find_or_fail(target.id).await?.role, Role::Guest);
    Ok(())
}

#[laravel::test]
async fn self_recovery_and_self_demotion_sign_out_immediately(app: Application) -> laravel::Result<()> {
    for demote in [false, true] {
        let actor = person(Role::Betrothed).await?;
        if demote {
            app.put(format!("/users/{}", actor.id))
                .acting_as(&actor)
                .with_session(json!({"account_access_version": actor.access_version}))
                .json(json!({"name": actor.name, "role": "guest", "confirm_access_change": true}))
                .await
                .assert_ok()
                .assert_guest()
                .assert_inertia()
                .component("users/Access")
                .has_flash("access");
            assert_eq!(User::find_or_fail(actor.id).await?.role, Role::Guest);
        } else {
            app.post(format!("/users/{}/access", actor.id))
                .acting_as(&actor)
                .with_session(json!({"account_access_version": actor.access_version}))
                .json(json!({"confirm": true}))
                .await
                .assert_ok()
                .assert_guest()
                .assert_inertia()
                .has_flash("access");
        }
    }
    let actor = person(Role::Betrothed).await?;
    app.delete(format!("/users/{}/access", actor.id))
        .acting_as(&actor)
        .with_session(json!({"account_access_version": actor.access_version}))
        .json(json!({"confirm": true}))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn status_distinguishes_active_pending_expired_and_revoked(app: Application) -> laravel::Result<()> {
    let guest = person(Role::Guest).await?;
    let code = access::replace(guest.id).await?;
    let credential = access::find(&code, AccessPurpose::GuestAccess).await?.unwrap();
    assert_eq!(
        UserSummary::new(guest.clone(), Some(&credential)).access_status,
        "Active"
    );
    access::revoke(guest.id).await?;
    assert_eq!(
        UserSummary::new(User::find_or_fail(guest.id).await?, None).access_status,
        "Revoked"
    );
    let staff = person(Role::WeddingParty).await?;
    let token = access::replace(staff.id).await?;
    let credential = access::find(&token, AccessPurpose::AccountSetup).await?.unwrap();
    assert_eq!(
        UserSummary::new(User::find_or_fail(staff.id).await?, Some(&credential)).access_status,
        "Pending setup"
    );
    app.travel(7.days());
    assert_eq!(
        UserSummary::new(User::find_or_fail(staff.id).await?, Some(&credential)).access_status,
        "Expired"
    );
    Ok(())
}
