use crate::config::{AppConfig, ConfigError};
use crate::db::{DatabaseError, build_connect_options, probe_connect_options};
use ::hams::watcher::{SecretWatcherConfig, SecretWatcherHandle, WatcherError};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

#[derive(Debug, Error)]
pub enum ReloadError {
    #[error("secrets_watcher.name must not be empty")]
    EmptyWatcherName,
    #[error("secrets_watcher.debounce_ms must be greater than 0")]
    ZeroDebounce,
    #[error("secrets_watcher.poll_interval_seconds must be greater than 0")]
    ZeroPollInterval,
    #[error("secrets_watcher.max_walk_depth must be greater than 0")]
    ZeroMaxWalkDepth,
    #[error("secrets_watcher.transient_retry_delay_ms must be greater than 0")]
    ZeroTransientRetryDelay,
    #[error("secrets_watcher.probe_timeout_seconds must be greater than 0")]
    ZeroProbeTimeout,
    #[error("secrets_watcher.retry_initial_backoff_seconds must be greater than 0")]
    ZeroInitialBackoff,
    #[error("secrets_watcher.retry_max_backoff_seconds must be greater than 0")]
    ZeroMaxBackoff,
    #[error(
        "secrets_watcher.retry_initial_backoff_seconds ({initial}) must not exceed retry_max_backoff_seconds ({max})"
    )]
    InvalidBackoffBounds { initial: u64, max: u64 },
    #[error("Failed to reload configuration: {0}")]
    ConfigLoad(#[from] Box<figment::Error>),
    #[error("Reloaded configuration failed validation: {0}")]
    ConfigValidation(#[from] ConfigError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    Watcher(#[from] WatcherError),
}

/// Explicitly configured settings for the HaMS secret directory watcher and DB credential reload loop.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct SecretsWatcherSettings {
    pub name: String,
    pub debounce_ms: u64,
    pub poll_interval_seconds: u64,
    pub max_walk_depth: usize,
    pub transient_retry_delay_ms: u64,
    pub probe_timeout_seconds: u64,
    pub retry_initial_backoff_seconds: u64,
    pub retry_max_backoff_seconds: u64,
}

impl SecretsWatcherSettings {
    pub fn validate(&self) -> Result<(), ReloadError> {
        if self.name.trim().is_empty() {
            return Err(ReloadError::EmptyWatcherName);
        }
        if self.debounce_ms == 0 {
            return Err(ReloadError::ZeroDebounce);
        }
        if self.poll_interval_seconds == 0 {
            return Err(ReloadError::ZeroPollInterval);
        }
        if self.max_walk_depth == 0 {
            return Err(ReloadError::ZeroMaxWalkDepth);
        }
        if self.transient_retry_delay_ms == 0 {
            return Err(ReloadError::ZeroTransientRetryDelay);
        }
        if self.probe_timeout_seconds == 0 {
            return Err(ReloadError::ZeroProbeTimeout);
        }
        if self.retry_initial_backoff_seconds == 0 {
            return Err(ReloadError::ZeroInitialBackoff);
        }
        if self.retry_max_backoff_seconds == 0 {
            return Err(ReloadError::ZeroMaxBackoff);
        }
        if self.retry_initial_backoff_seconds > self.retry_max_backoff_seconds {
            return Err(ReloadError::InvalidBackoffBounds {
                initial: self.retry_initial_backoff_seconds,
                max: self.retry_max_backoff_seconds,
            });
        }
        Ok(())
    }

    pub fn to_hams_config(&self, watch_dir: PathBuf) -> SecretWatcherConfig {
        SecretWatcherConfig {
            name: self.name.clone(),
            watch_dir,
            debounce: Duration::from_millis(self.debounce_ms),
            poll_interval: Duration::from_secs(self.poll_interval_seconds),
            max_walk_depth: self.max_walk_depth,
            transient_retry_delay: Duration::from_millis(self.transient_retry_delay_ms),
        }
    }

    pub fn probe_timeout(&self) -> Duration {
        Duration::from_secs(self.probe_timeout_seconds)
    }

    pub fn initial_backoff(&self) -> Duration {
        Duration::from_secs(self.retry_initial_backoff_seconds)
    }

    pub fn max_backoff(&self) -> Duration {
        Duration::from_secs(self.retry_max_backoff_seconds)
    }
}

pub async fn reload_once(
    config_path: &Path,
    secrets_dir: &Path,
    pool: &PgPool,
    probe_timeout: Duration,
) -> Result<(), ReloadError> {
    let next_cfg = AppConfig::load(config_path, Some(secrets_dir))?;
    next_cfg.validate()?;

    let new_opts = build_connect_options(&next_cfg.database)?;
    probe_connect_options(&new_opts, probe_timeout).await?;

    pool.set_connect_options(new_opts);
    Ok(())
}

pub async fn run_reload_loop(
    handle: SecretWatcherHandle,
    config_path: PathBuf,
    secrets_dir: PathBuf,
    pool: PgPool,
    settings: SecretsWatcherSettings,
    ct: CancellationToken,
) {
    let probe_timeout = settings.probe_timeout();
    let initial_backoff = settings.initial_backoff();
    let max_backoff = settings.max_backoff();

    run_reload_loop_with(handle, initial_backoff, max_backoff, ct, move || {
        let cfg = config_path.clone();
        let dir = secrets_dir.clone();
        let pool = pool.clone();
        async move { reload_once(&cfg, &dir, &pool, probe_timeout).await }
    })
    .await;
}

pub(crate) async fn run_reload_loop_with<F, Fut>(
    handle: SecretWatcherHandle,
    initial_backoff: Duration,
    max_backoff: Duration,
    ct: CancellationToken,
    mut attempt_reload: F,
) where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), ReloadError>>,
{
    let mut rx = handle.subscribe();
    let mut pending_backoff: Option<Duration> = None;

    loop {
        if let Some(delay) = pending_backoff {
            tokio::select! {
                biased;
                _ = ct.cancelled() => {
                    info!("Credential reload loop cancelled during retry backoff");
                    return;
                }
                changed = rx.changed() => {
                    if changed.is_err() {
                        info!("SecretWatcher channel closed; exiting credential reload loop");
                        return;
                    }
                    pending_backoff = None;
                }
                _ = tokio::time::sleep(delay) => {}
            }
        } else {
            tokio::select! {
                biased;
                _ = ct.cancelled() => {
                    info!("Credential reload loop shutting down");
                    return;
                }
                changed = rx.changed() => {
                    if changed.is_err() {
                        info!("SecretWatcher channel closed; exiting credential reload loop");
                        return;
                    }
                }
            }
        }

        let snap = rx.borrow_and_update().clone();
        info!(
            generation = snap.generation,
            files = snap.file_count,
            digest = %snap.digest_prefix(),
            "Applying rotated secrets snapshot"
        );

        match attempt_reload().await {
            Ok(()) => {
                pending_backoff = None;
                if let Err(metric_err) = handle.record_reload_result(Ok::<(), &ReloadError>(())) {
                    error!(error = %metric_err, "Failed to record successful reload metric");
                }
                info!(
                    generation = snap.generation,
                    "Successfully hot-reloaded database credentials"
                );
            }
            Err(err) => {
                if let Err(metric_err) = handle.record_reload_result(Err(&err)) {
                    error!(error = %metric_err, "Failed to record failed reload metric");
                }
                let next_delay = match pending_backoff {
                    None => initial_backoff,
                    Some(prev) => prev.saturating_mul(2).min(max_backoff),
                };
                warn!(
                    generation = snap.generation,
                    retry_in_ms = next_delay.as_millis() as u64,
                    error = %err,
                    "Database credential reload failed; retaining active pool options and scheduling retry"
                );
                pending_backoff = Some(next_delay);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::hams::watcher::SecretWatcher;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    fn valid_settings() -> SecretsWatcherSettings {
        SecretsWatcherSettings {
            name: "aad-secrets".to_string(),
            debounce_ms: 300,
            poll_interval_seconds: 30,
            max_walk_depth: 8,
            transient_retry_delay_ms: 50,
            probe_timeout_seconds: 5,
            retry_initial_backoff_seconds: 2,
            retry_max_backoff_seconds: 30,
        }
    }

    #[test]
    fn test_secrets_watcher_settings_validation() {
        assert!(valid_settings().validate().is_ok());

        let mut s = valid_settings();
        s.name = "  ".to_string();
        assert!(matches!(s.validate(), Err(ReloadError::EmptyWatcherName)));

        let mut s = valid_settings();
        s.max_walk_depth = 0;
        assert!(matches!(s.validate(), Err(ReloadError::ZeroMaxWalkDepth)));

        let mut s = valid_settings();
        s.retry_initial_backoff_seconds = 60;
        s.retry_max_backoff_seconds = 30;
        assert!(matches!(
            s.validate(),
            Err(ReloadError::InvalidBackoffBounds {
                initial: 60,
                max: 30
            })
        ));
    }

    #[tokio::test]
    async fn test_reload_loop_retries_with_backoff_and_cancels_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("password");
        std::fs::write(&file, "v1").unwrap();

        let watcher = SecretWatcher::new(SecretWatcherConfig {
            name: "aad-test".to_string(),
            watch_dir: dir.path().to_path_buf(),
            debounce: Duration::from_millis(20),
            poll_interval: Duration::from_secs(30),
            max_walk_depth: 4,
            transient_retry_delay: Duration::from_millis(20),
        })
        .unwrap();
        let handle = watcher.handle();
        let ct = CancellationToken::new();

        let w_ct = ct.clone();
        let w_clone = watcher.clone();
        let watcher_task = tokio::spawn(async move { w_clone.run(w_ct).await });

        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_cb = attempts.clone();
        let loop_handle = handle.clone();
        let loop_ct = ct.clone();
        let reload_task = tokio::spawn(async move {
            run_reload_loop_with(
                loop_handle,
                Duration::from_millis(25),
                Duration::from_millis(50),
                loop_ct,
                move || {
                    let n = attempts_cb.fetch_add(1, Ordering::SeqCst);
                    async move {
                        if n == 0 {
                            Err(ReloadError::Database(DatabaseError::ProbeTimeout(5)))
                        } else {
                            Ok(())
                        }
                    }
                },
            )
            .await;
        });

        tokio::time::sleep(Duration::from_millis(50)).await;
        std::fs::write(&file, "v2").unwrap();

        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let m = handle.metrics();
                if m.reloads_failed_total >= 1 && m.reloads_succeeded_total >= 1 && m.last_reload_ok
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("reload loop should fail once, back off, then succeed");

        assert!(attempts.load(Ordering::SeqCst) >= 2);
        ct.cancel();
        reload_task.await.unwrap();
        watcher_task.await.unwrap().unwrap();
    }
}
