use std::time::Duration;

use api::{logging::init_logging, routes::setup_router, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    init_logging();
    let db_url = std::env::var("DATABASE_URL").map_err(|_| {
        error!("DATABASE_URL environment variable is not set");
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "DATABASE_URL not set")
    })?;
    let db_pool = PgPoolOptions::new()
        .max_connections(5)
        .min_connections(2)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&db_url)
        .await
        .map_err(|e| {
            error!(error = %e, "Failed to connect to the database");
            std::io::Error::other("Database connection failed")
        })?;

    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    let state = AppState::new(db_pool);
    let router = setup_router(state);

    info!("VWS API started");
    axum::serve(listener, router).await?;
    Ok(())
}
