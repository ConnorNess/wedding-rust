use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::{auth::policy, prelude::Enum};
use serde::{Deserialize, Serialize};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    #[auth(username)]
    pub username: Option<String>,
    #[default]
    #[serde(skip)]
    pub access_version: i64,
    #[default]
    pub role: Role,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Betrothed,
    ChiefAttendant,
    WeddingParty,
    Guest,
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn manage(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Betrothed)
    }

    pub fn update(user: &User, target: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Betrothed) && target.role != Role::Admin
    }
}

#[derive(Serialize)]
pub struct UserSummary {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub role: Role,
    pub access_status: &'static str,
}

impl UserSummary {
    pub fn new(user: User, credential: Option<&super::AccessCredential>) -> Self {
        let access_status = if user.role != Role::Guest && user.password.is_some() {
            "Active"
        } else if let Some(credential) = credential {
            if credential
                .expires_at
                .is_some_and(|expiry| expiry <= laravel::now().into())
            {
                "Expired"
            } else if user.role == Role::Guest {
                "Active"
            } else {
                "Pending setup"
            }
        } else {
            "Revoked"
        };
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            username: user.username,
            role: user.role,
            access_status,
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            username: laravel::str::random(16).to_ascii_lowercase(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
