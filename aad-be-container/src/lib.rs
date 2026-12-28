//! Agent-As-Data Backend (`aad-be-container`) core library.
//!
//! Provides application lifecycle orchestration, configuration loading,
//! database connection pooling, HaMS health sidecar integration, and Axum REST webservice.

pub mod cli;
pub mod config;
pub mod db;
pub mod error;
pub mod guardrails;
pub mod hams_tools;
pub mod kb_tools;
pub mod llm_tools;
pub mod mcp;
pub mod metrics;
pub mod models;
pub mod reload;
pub mod state;
pub mod tokio_tools;
pub mod webserver;

pub use state::AppState;

pub const NAME: &str = env!("CARGO_PKG_NAME");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

use ::hams::hams::Hams;
use ::hams::watcher::SecretWatcher;
use axum_prometheus::metrics_exporter_prometheus::PrometheusBuilder;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{error, info};

use crate::config::AppConfig;
use crate::db::{init_db_pool, verify_pgvector_extension};
use crate::hams_tools::HamsHarness;
use crate::metrics::init_startup_metrics;
use crate::webserver::start_webserver;

/// Main application service orchestrator.
///
/// Expects a pre-loaded and validated [`AppConfig`].
///
/// Boot sequence (fail-fast):
/// 1. Validates optional `secrets_dir` and initializes [`SecretWatcher`] baseline snapshot.
/// 2. Connects to PostgreSQL pool and verifies `pgvector` extension.
/// 3. Executes automatic database schema migrations.
/// 4. Initializes Prometheus metrics, Tokio runtime metrics reporter, and `AppState`.
/// 5. Starts HaMS sidecar on health port 8079, registers `SecretWatcher` and Prometheus closure, and enables readiness.
/// 6. Spawns the credential reload task and serves the Axum REST webservice.
pub async fn service_main(
    config: AppConfig,
    config_path: PathBuf,
    secrets_dir: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("Starting {} v{}", NAME, VERSION);

    // 1. Initialize SecretWatcher fail-fast when a mounted secrets directory is configured
    let secret_watcher = match &secrets_dir {
        Some(dir) => Some(SecretWatcher::new(
            config.secrets_watcher.to_hams_config(dir.clone()),
        )?),
        None => None,
    };

    // 2. Connect DB Pool & Verify pgvector (Fail-Fast)
    let pool = init_db_pool(&config.database)
        .await
        .map_err(|e| format!("Fail-Fast Error: Database connection failed: {}", e))?;

    verify_pgvector_extension(&pool)
        .await
        .map_err(|e| format!("Fail-Fast pgvector check failed: {}", e))?;

    // 3. Run Automatic Schema Migrations
    info!("Executing database schema migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| format!("Migration failed: {}", e))?;
    info!("Database migrations applied successfully.");

    // 4. Setup Prometheus Metrics Recorder & Build AppState
    let metric_handle = PrometheusBuilder::new()
        .install_recorder()
        .map_err(|e| format!("Failed to install Prometheus recorder: {e}"))?;

    // Initialize baseline startup telemetry (guarantees non-empty /hams/metrics)
    init_startup_metrics(NAME, VERSION);

    // Spawn Tokio runtime metrics reporter
    tokio::task::spawn(
        tokio_metrics::RuntimeMetricsReporterBuilder::default()
            .with_interval(config.runtime.metrics_interval)
            .describe_and_run(),
    );

    let watcher_settings = config.secrets_watcher.clone();
    let pool_for_reload = pool.clone();

    let app_state = AppState {
        pool,
        config: config.clone(),
        prometheus_handle: Arc::new(metric_handle),
        tokio_handle: tokio::runtime::Handle::current(),
    };

    // 5. Initialize HaMS Health Monitoring Sidecar, register watcher + Prometheus, and enable readiness
    let ct = tokio_util::sync::CancellationToken::new();

    let mut hams_config = config.hams.clone();
    hams_config.name = NAME.to_owned();
    hams_config.version = VERSION.to_owned();

    let hams = Hams::new(hams_config);
    let mut hams_harness = HamsHarness::init(hams, secret_watcher, ct.clone()).await?;

    let handle_clone = Arc::clone(&app_state.prometheus_handle);
    hams_harness
        .hams
        .register_prometheus_closure(move || handle_clone.render())
        .map_err(|e| format!("Failed to register Prometheus closure with HaMS: {e}"))?;

    let reload_task = match (hams_harness.secret_watcher_handle.clone(), secrets_dir) {
        (Some(handle), Some(dir)) => {
            info!(
                secrets_dir = %dir.display(),
                "Starting background database credential hot-reload loop"
            );
            Some(tokio::spawn(reload::run_reload_loop(
                handle,
                config_path,
                dir,
                pool_for_reload,
                watcher_settings,
                ct.clone(),
            )))
        }
        _ => None,
    };

    hams_harness.ready_signal.enable();
    info!(
        "HaMS health sidecar started on port 8079 with readiness probe enabled and shutdown hook registered."
    );

    // 6. Start Axum Main REST Webservice
    let res = start_webserver(app_state, &config.webservice, ct.clone()).await;

    ct.cancel();
    if let Some(task) = reload_task
        && let Err(err) = task.await
    {
        error!("Credential reload task join error during shutdown: {err}");
    }

    if let Err(e) = hams_harness.hams.deregister_prometheus() {
        tracing::error!("Failed to deregister Prometheus: {e}");
    }

    if let Err(e) = hams_harness.hams.stop() {
        tracing::info!("Failed to stop HaMS, it may already be stopped: {e}");
    }

    res?;

    Ok(())
}

/// Runs the database schema migrations standalone.
///
/// Expects a pre-loaded and validated [`AppConfig`].
pub async fn run_migrations(
    config: AppConfig,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let pool = init_db_pool(&config.database)
        .await
        .map_err(|e| format!("DB connection error: {}", e))?;

    verify_pgvector_extension(&pool)
        .await
        .map_err(|e| format!("Fail-Fast pgvector check failed: {}", e))?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| format!("Migration error: {}", e))?;

    println!("Migrations completed successfully.");
    Ok(())
}
