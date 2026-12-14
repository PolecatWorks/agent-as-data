use crate::config::{ConfigError, DatabaseConfig};
use sqlx::{
    Connection, PgConnection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;
use tracing::info;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("Failed to parse PostgreSQL connect options: {0}")]
    InvalidConnectOptions(#[source] sqlx::Error),
    #[error("Database connection probe timed out after {0}s")]
    ProbeTimeout(u64),
    #[error("Database connection probe failed: {0}")]
    ProbeFailed(#[source] sqlx::Error),
    #[error("Failed to connect to database: {0}")]
    ConnectionFailed(#[source] sqlx::Error),
    #[error("Failed to query PostgreSQL available extensions: {0}")]
    AvailableExtensionQueryFailed(#[source] sqlx::Error),
    #[error(
        "Fail-Fast Error: pgvector extension is NOT installed/active in PostgreSQL (extension missing from server)"
    )]
    PgVectorMissingFromServer,
    #[error("Failed to enable pgvector extension: {0}")]
    EnablePgVectorFailed(#[source] sqlx::Error),
    #[error("Failed to query PostgreSQL extensions: {0}")]
    ExtensionQueryFailed(#[source] sqlx::Error),
    #[error("Fail-Fast Error: pgvector extension is NOT installed/active in PostgreSQL")]
    PgVectorNotEnabled,
}

/// Builds strongly typed [`PgConnectOptions`] from [`DatabaseConfig`], applying optional
/// PostgreSQL group owner `role` (`SET ROLE`) for dual-slot credential ownership.
pub fn build_connect_options(config: &DatabaseConfig) -> Result<PgConnectOptions, DatabaseError> {
    let db_url = config.url.connection_url()?;
    let mut opts = PgConnectOptions::from_str(db_url.as_str())
        .map_err(DatabaseError::InvalidConnectOptions)?;
    if let Some(role) = &config.role {
        opts = opts.options([("role", role.trim())]);
    }
    Ok(opts)
}

/// Probes a candidate [`PgConnectOptions`] by opening a single connection, executing `SELECT 1`,
/// and closing it cleanly within `timeout`. Used before calling `PgPool::set_connect_options`.
pub async fn probe_connect_options(
    opts: &PgConnectOptions,
    timeout: Duration,
) -> Result<(), DatabaseError> {
    let timeout_secs = timeout.as_secs();
    let probe_fut = async {
        let mut conn = PgConnection::connect_with(opts)
            .await
            .map_err(DatabaseError::ProbeFailed)?;
        sqlx::query("SELECT 1")
            .execute(&mut conn)
            .await
            .map_err(DatabaseError::ProbeFailed)?;
        conn.close().await.map_err(DatabaseError::ProbeFailed)?;
        Ok(())
    };

    tokio::time::timeout(timeout, probe_fut)
        .await
        .map_err(|_| DatabaseError::ProbeTimeout(timeout_secs))?
}

pub async fn init_db_pool(config: &DatabaseConfig) -> Result<PgPool, DatabaseError> {
    let connect_opts = build_connect_options(config)?;
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .idle_timeout(Duration::from_secs(config.idle_timeout_seconds))
        .max_lifetime(Duration::from_secs(config.max_lifetime_seconds))
        .connect_with(connect_opts)
        .await
        .map_err(DatabaseError::ConnectionFailed)?;

    info!("Database pool connected successfully.");
    Ok(pool)
}

/// Pre-flight Fail-Fast check verifying `pgvector` extension is active.
pub async fn verify_pgvector_extension(pool: &PgPool) -> Result<(), DatabaseError> {
    let avail: (bool,) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM pg_available_extensions WHERE name = 'vector')",
    )
    .fetch_one(pool)
    .await
    .map_err(DatabaseError::AvailableExtensionQueryFailed)?;

    if !avail.0 {
        return Err(DatabaseError::PgVectorMissingFromServer);
    }

    sqlx::query("CREATE EXTENSION IF NOT EXISTS vector")
        .execute(pool)
        .await
        .map_err(DatabaseError::EnablePgVectorFailed)?;

    let row: (bool,) =
        sqlx::query_as("SELECT EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'vector')")
            .fetch_one(pool)
            .await
            .map_err(DatabaseError::ExtensionQueryFailed)?;

    if !row.0 {
        return Err(DatabaseError::PgVectorNotEnabled);
    }

    info!("Fail-Fast Verification: pgvector extension is ACTIVE.");
    Ok(())
}
