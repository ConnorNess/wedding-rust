use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::access;
use crate::models::{AccessCredential, AccessPurpose, Role, User, UserPolicy, UserSummary};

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
    #[serde(default)]
    confirm_access_change: bool,
}

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    let users = User::query()
        .in_order_of(
            User::role,
            [
                Role::Admin,
                Role::Betrothed,
                Role::ChiefAttendant,
                Role::WeddingParty,
                Role::Guest,
            ],
        )
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .paginate(25)
        .await?;
    let ids = users.items().iter().map(|user| user.id).collect::<Vec<_>>();
    let credentials = AccessCredential::query()
        .filter(AccessCredential::user_id.is_in(ids))
        .get()
        .await?;
    let users = users.map(|user| {
        let credential = credentials.iter().find(|credential| credential.user_id == user.id);
        UserSummary::new(user, credential)
    });
    Ok(inertia::render("users/Index", props! { users }))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::manage, ()).await?;
    Ok(inertia::render("users/Form", props! { account => None::<UserSummary> }))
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
    Ok(access_page(user, secret))
}

pub async fn edit(actor: Authenticated<User>, user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;
    let credential = AccessCredential::query()
        .filter(AccessCredential::user_id.eq(user.id))
        .first()
        .await?;
    Ok(inertia::render(
        "users/Form",
        props! { account => UserSummary::new(user, credential.as_ref()) },
    ))
}

pub async fn update(
    actor: Authenticated<User>,
    auth: Auth<User>,
    mut user: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Response> {
    if input.role == Role::Admin {
        invalid!(role => "Admin roles can only be assigned outside the website.");
    }
    let role_changed = user.role != input.role;
    let guest_changed = (user.role == Role::Guest) != (input.role == Role::Guest);
    if role_changed && !input.confirm_access_change {
        invalid!(confirm_access_change => "Confirm the role change and sign-out of existing sessions.");
    }
    let secret = db::transaction(async |_| {
        update!(user {
            name: input.name,
            email: input.email,
            role: input.role
        })
        .await?;
        if guest_changed {
            update!(user {
                username: None::<String>
            })
            .await?;
            return Ok(Some(access::replace(user.id).await?));
        }
        if role_changed {
            access::invalidate_sessions(user.id).await?;
        }
        Ok(None)
    })
    .await?;
    if role_changed && actor.id == user.id {
        auth.logout().await?;
    }
    if let Some(secret) = secret {
        return Ok(access_page(user, secret).into_response());
    }
    let destination = if role_changed && actor.id == user.id {
        "/login"
    } else {
        "/users"
    };
    Ok(Redirect::to(destination)
        .with("status", "User updated.")
        .into_response())
}

pub fn access_page(user: User, secret: String) -> Page {
    inertia::render(
        "users/Access",
        props! { account => serde_json::json!({ "name": user.name, "role": user.role }) },
    )
    .flash("access", secret)
}
