use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct AccessCredential {
    pub id: i64,
    pub user_id: i64,
    pub purpose: AccessPurpose,
    #[serde(skip)]
    pub secret_hash: String,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccessPurpose {
    GuestAccess,
    AccountSetup,
}
