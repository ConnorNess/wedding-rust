use super::sessions;
use crate::actions::access;
use crate::models::{Role, User};
use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

#[laravel::input]
#[validate(anyone)]
pub struct Activation {
    #[validate(required)]
    token: Password,
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(40), regex(r"\A[a-z0-9._-]+\z"))]
    username: String,
    #[validate(required, min_length(6), confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Activate", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<Activation>) -> laravel::Result<Redirect> {
    let key = format!("activation:{}", form.request().ip());
    let limit = Limit::per_minute(10);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;
    let user = db::transaction(async |_| {
        let Some(user_id) = access::consume(form.token.as_str()).await? else {
            invalid!(token => "This setup link is invalid, expired or already used. Ask a wedding organiser for a new one.");
        };
        let mut user = User::find_or_fail(user_id).await?;
        if matches!(user.role, Role::Guest | Role::Admin) {
            invalid!(token => "This setup link is invalid, expired or already used. Ask a wedding organiser for a new one.");
        }
        if User::query().filter(User::username.eq(&form.username) & User::id.ne(user.id)).exists().await? {
            invalid!(username => "That username is already in use.");
        }
        update!(user { username: &form.username, password: &form.password }).await?;
        Ok(user)
    }).await?;
    sessions::sign_in(auth, session, &user).await
}
