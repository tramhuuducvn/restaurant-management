use std::sync::Arc;

use sqlx::PgPool;

use crate::auth::JwtKeys;

/// Shared application state. Cheap to clone: the pool and keys are reference-counted.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub keys: Arc<JwtKeys>,
}
