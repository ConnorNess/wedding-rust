use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{activations, guest_sessions, sessions, user_access, users, welcome};
use laravel::auth::{Authenticate, RedirectIfAuthenticated};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/access", guest_sessions::create);
        route.post("/access", guest_sessions::store);
        route.get("/activate", activations::create);
        route.post("/activate", activations::store);
    });
    route.middleware(Authenticate).group(|route| {
        route.get("/", welcome::show);
        route.post("/logout", sessions::destroy);
        route.get("/users", users::index);
        route.get("/users/create", users::create);
        route.post("/users", users::store);
        route.get("/users/{user}/edit", users::edit);
        route.put("/users/{user}", users::update);
        route.post("/users/{user}/access", user_access::store);
        route.delete("/users/{user}/access", user_access::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
