# Specification 47: Agent-As-Data Secret Hot-Reload & Mount Hygiene

- **Status**: `complete`
- **Repository**: `PolecatWorks/agent-as-data`
- **Derived From**: Canonical `PolecatWorks/Graphrag` `spec/architecture/secret-hot-reload-contract.md` & `PolecatWorks/hams` (`hams::watcher`)
- **Depends On**: [Spec 09 (Backend Modular Architecture)](./09-backend-modular-architecture-spec.md), [Spec 26 (Startup Metrics)](./26-startup-metrics-initialization-spec.md), `PolecatWorks/hams` `0.4.0`

---

## 1. Overview & Operational Outcomes

Enable automatic, zero-restart database credential rotation in `aad-be-container` using `hams::watcher::SecretWatcher` (`hams >= 0.4.0`) and eliminate `subPath` from the Helm deployment template.

### Operational Outcomes
1. **Eliminate `subPath` on ConfigMap**: `charts/agent-as-data/templates/deployment.yaml` mounts the ConfigMap directory at `/etc/aad-be/config` (no `subPath`) and launches `aad-be-container` with `--config-path /etc/aad-be/config/config.yaml --secrets-dir /etc/aad-be/secrets serve`.
2. **Whitespace-Safe Secret Resolution**: `UrlWithUsernamePassword::connection_url()` in `aad-be-container/src/config.rs` trims whitespace/newlines from file-backed `username` and `password`.
3. **Live `PgPool` Rotation (`sqlx 0.8`)**: `service_main` registers a `hams::watcher::SecretWatcher` on `Hams`, spawns a background reload task tied to `CancellationToken`, validates rotated credentials via a pre-swap `PgConnection` probe, and applies `pool.set_connect_options(new_opts)` without altering Axum handlers or `AppState`.
4. **Resilient Pool & Observability**: `init_db_pool` configures `min_connections(1)`, `idle_timeout`, and `max_lifetime`, and HaMS exports `hams_secret_watcher_*` counters on `/hams/metrics` alongside existing `aad-be` Prometheus metrics.

---

## 2. Architecture & Reload Flow

```mermaid
flowchart TD
    Mount["Projected Volume\n/etc/aad-be/secrets\n(db0-agent-as-data-user)"] --> Watcher["hams::watcher::SecretWatcher\n(supervised by Hams)"]
    Watcher -->|"watch::Receiver<SecretSnapshot>"| Loop["AAD Reload Task\n(aad-be Tokio Runtime)"]
    Loop --> Load["AppConfig::load(config_path, secrets_dir)\n+ validate()"]
    Load --> Probe["PgConnection::connect_with(&new_opts)\n+ SELECT 1"]
    Probe -->|OK| Apply["pool.set_connect_options(new_opts)\nrecord_reload_result(Ok(()))"]
    Probe -->|Err| Retry["Retain live pool opts\nrecord_reload_result(Err)\nExponential backoff (2s..30s)"]
```

---

## 3. Code & Chart Changes

### 3.1 Helm Chart & FluxCD
- **`charts/agent-as-data/templates/deployment.yaml`**:
  - Replace `mountPath: /etc/aad-be/config.yaml` + `subPath: config.yaml` with `mountPath: /etc/aad-be/config` (`readOnly: true`).
  - Update `command` to pass `["/usr/local/bin/aad-be-container", "--config-path", "/etc/aad-be/config/config.yaml"]` plus `"--secrets-dir", "/etc/aad-be/secrets"` when `.Values.volumeMounts` is configured, followed by `"serve"`.
- **`fluxcd-dev/agent-as-data-be.yaml`**:
  - Set `config.database.role: db0_agent_as_data` (ensuring migrations and tables are owned by the group owner role across dual-slot `_a`/`_b` rotations).
  - Ensure `volumeMounts` entry for `secrets` sets `readOnly: true`.

### 3.2 Rust Backend (`aad-be-container/`)
- **`Cargo.toml`**:
  - Point `hams` dependency to `main` (`hams::watcher` / `0.4.0`).
- **`src/config.rs`**:
  - Trim `username` and `password` inside `UrlWithUsernamePassword::connection_url()`.
  - Add `role: Option<String>`, `min_connections: u32`, `idle_timeout_seconds: u64`, and `max_lifetime_seconds: u64` to `DatabaseConfig` with fail-fast validation (zero hardcoded defaults).
  - Add explicit `secrets_watcher: SecretsWatcherSettings` section (`name`, `debounce_ms`, `poll_interval_seconds`, `max_walk_depth`, `transient_retry_delay_ms`, `probe_timeout_seconds`, `retry_initial_backoff_seconds`, `retry_max_backoff_seconds`) to `AppConfig` and all YAML configs.
- **`src/db.rs`**:
  - Add `build_connect_options(cfg: &DatabaseConfig)` (applying `.options([("role", role)])` when `role` is configured) and `probe_connect_options(opts, timeout)` helper.
  - Configure `PgPoolOptions` in `init_db_pool` with `min_connections`, `idle_timeout`, and `max_lifetime`.
- **`src/reload.rs`, `src/hams_tools.rs`, `src/main.rs`, & `src/lib.rs`**:
  - Pass `config_path: PathBuf` and `secrets_dir: Option<PathBuf>` alongside `AppConfig` into `service_main`.
  - When `secrets_dir` is set, construct `SecretWatcher::new(...)` during fail-fast boot before `HamsHarness::init`, register it via `hams.register_secret_watcher(watcher)?`, and spawn the reload task onto the main Tokio runtime using `ct.clone()`.
  - Ensure graceful shutdown drains the reload task cleanly.

---

## 4. Test Strategy (Strict TDD)

### Unit Tests (`make aad-be-test`)
1. **Trailing Newline Trimming (`src/config.rs`)**: `UrlWithUsernamePassword::connection_url()` strips `\n` / `\r\n` from `username_file` and `password_file`.
2. **Pre-Swap Validation Failure Preservation (`src/db.rs` / reload task)**: Invalid secret file or unreachable DB leaves current `PgPool` options intact and increments failure counter on `SecretWatcherHandle`.
3. **Graceful Cancellation**: Cancelling `CancellationToken` terminates the reload loop cleanly.

### Integration & Chart Validation
1. **Live Password Rotation Test**: Against PostgreSQL, rotate the role password via `ALTER ROLE`, atomically swap a Kubernetes-style `..data` symlink in a temp `secrets_dir`, and verify `aad-be` updates `PgPool` options and opens new authenticated connections with the rotated password.
2. **Chart & Metrics Check**:
   - `helm lint charts/agent-as-data` and `helm template` confirm zero `subPath` usage.
   - Verify `/hams/metrics` renders both `app_info` / Tokio metrics AND `hams_secret_watcher_*` series.
   - Run full `make aad-be-test` and `./integration-tests/run-tests-local.sh` before marking `complete`.
