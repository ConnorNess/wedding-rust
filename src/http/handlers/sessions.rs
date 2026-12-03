use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::validation::invalid;

use crate::http::handlers::welcome;
use crate::models::{Role, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(40), regex(r"\A[a-z0-9._-]+\z"))]
    username: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.username, form.request().ip());
    rate_limit::check(&key, limit).await??;
    let user = auth.validate(&form.username, &form.password).await?;
    let Some(user) = user.filter(|user| user.role != Role::Guest) else {
        rate_limit::hit(&key, limit).await?;
        invalid!(username => "These credentials do not match our records.");
    };
    rate_limit::clear(&key).await?;
    sign_in(auth, session, &user).await
}

pub async fn sign_in(auth: Auth<User>, session: Session, user: &User) -> laravel::Result<Redirect> {
    auth.login(user).await?;
    session.put("account_access_version", user.access_version);
    Ok(Redirect::intended(welcome::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}
