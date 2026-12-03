use super::users;
use crate::actions::access;
use crate::models::{User, UserPolicy};
use laravel::auth::Auth;
use laravel::inertia::Page;
use laravel::prelude::*;

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct AccessChange {
    #[validate(required, accepted)]
    confirm: bool,
}

pub async fn store(
    actor: Authenticated<User>,
    auth: Auth<User>,
    user: User,
    Valid(_input): Valid<AccessChange>,
) -> laravel::Result<Page> {
    let secret = access::replace(user.id).await?;
    if actor.id == user.id {
        auth.logout().await?;
    }
    Ok(users::access_page(user, secret))
}

pub async fn destroy(
    actor: Authenticated<User>,
    auth: Auth<User>,
    user: User,
    Valid(_input): Valid<AccessChange>,
) -> laravel::Result<Redirect> {
    access::revoke(user.id).await?;
    if actor.id == user.id {
        auth.logout().await?;
        return Ok(Redirect::to("/login"));
    }
    Ok(Redirect::to(format!("/users/{}/edit", user.id)).with("status", "Access revoked."))
}
