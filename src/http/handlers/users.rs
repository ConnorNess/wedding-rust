use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::access;
use crate::models::{AccessPurpose, Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255), unique(User::email))]
    email: Option<String>,
    #[validate(required)]
    role: Role,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(email, max_length(255), unique(User::email, ignore = route("user")))]
    email: Option<String>,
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

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Page> {
    if input.role == Role::Admin {
        invalid!(role => "Admin accounts can only be created through the command line or startup configuration.");
    }
    let (user, secret) = db::transaction(async |_| {
        let user = create!(User {
            name: input.name,
            email: input.email,
            role: input.role
        })
        .await?;
        let purpose = if user.role == Role::Guest {
            AccessPurpose::GuestAccess
        } else {
            AccessPurpose::AccountSetup
        };
        let secret = access::issue(user.id, purpose).await?;
        Ok((User::find_or_fail(user.id).await?, secret))
    })
    .await?;
    Ok(inertia::render("users/Form", props! { account => user }).flash("access", secret))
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
