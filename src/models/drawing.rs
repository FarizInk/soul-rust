use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Drawing {
    pub id: Uuid,
    pub user_id: u64,
    #[default]
    pub title: String,
    pub data: Option<serde_json::Value>,
    pub thumbnail: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// Drawings belong to the user who made them; soul answered anyone else with `403 Forbidden`.
pub struct DrawingPolicy;

#[policy]
impl DrawingPolicy {
    pub fn view(user: &User, drawing: &Drawing) -> Access {
        Self::owner_only(user, drawing)
    }

    pub fn update(user: &User, drawing: &Drawing) -> Access {
        Self::owner_only(user, drawing)
    }

    pub fn delete(user: &User, drawing: &Drawing) -> Access {
        Self::owner_only(user, drawing)
    }
}

impl DrawingPolicy {
    fn owner_only(user: &User, drawing: &Drawing) -> Access {
        if drawing.user_id == user.id {
            Access::allow()
        } else {
            Access::deny("Forbidden")
        }
    }
}
