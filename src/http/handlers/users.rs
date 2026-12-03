use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required)]
    role: Role,
    #[validate(required, min_length(12))]
    password: Password,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(required)]
    role: Role,
}

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let users = User::query()
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .paginate(25)
        .await?;
    Ok(inertia::render("users/Index", props! { users }))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    Ok(inertia::render("users/Form", props! { account => None::<User> }))
}

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    if input.role == Role::Admin {
        invalid!(role => "Admin accounts can only be created through the command line or startup configuration.");
    }
    create!(User {
        name: input.name,
        email: input.email,
        role: input.role,
        password: &input.password
    })
    .await?;
    Ok(Redirect::to("/users").with("status", "User created."))
}

pub async fn edit(actor: Authenticated<User>, user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;
    Ok(inertia::render("users/Form", props! { account => user }))
}

pub async fn update(mut user: User, Valid(input): Valid<UpdateUser>) -> laravel::Result<Redirect> {
    if input.role == Role::Admin {
        invalid!(role => "Admin roles can only be assigned outside the website.");
    }
    update!(user {
        name: input.name,
        email: input.email,
        role: input.role
    })
    .await?;
    Ok(Redirect::to("/users").with("status", "User updated."))
}
