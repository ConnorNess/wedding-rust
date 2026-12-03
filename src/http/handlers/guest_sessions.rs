use super::sessions;
use crate::actions::access;
use crate::models::{AccessPurpose, Role, User};
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

#[laravel::input]
#[validate(anyone)]
pub struct GuestLogin {
    #[validate(required)]
    code: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/GuestAccess", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<GuestLogin>) -> laravel::Result<Redirect> {
    let key = format!("guest-access:{}", form.request().ip());
    let limit = Limit::per_minute(10);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;
    let code = access::normalize_code(form.code.as_str());
    let Some(credential) = access::find(&code, AccessPurpose::GuestAccess).await? else {
        invalid!(code => "This access code is invalid or has been replaced. Ask a wedding organiser for a new one.");
    };
    let user = User::find_or_fail(credential.user_id).await?;
    if user.role != Role::Guest {
        invalid!(code => "This access code is invalid or has been replaced. Ask a wedding organiser for a new one.");
    }
    sessions::sign_in(auth, session, &user).await
}
