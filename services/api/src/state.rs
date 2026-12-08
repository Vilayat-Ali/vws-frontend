use sqlx::PgPool;

/// Defines the context state of the REST API.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Pool instance of the PostgreSQL database.
    pub db: PgPool,
}

impl AppState {
    /// Creates a new instance of [`AppState`].
    #[must_use]
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}
