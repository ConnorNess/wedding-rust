use crate::models::User;
use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn ensure_account_access(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await? {
        if request.session()?.get::<i64>("account_access_version") != Some(user.access_version) {
            auth.logout().await?;
            return Ok(Redirect::to("/login").into_response());
        }
    }
    Ok(next
        .run(request)
        .await
        .with_header("cache-control", "no-store")
        .with_header("referrer-policy", "no-referrer"))
}
