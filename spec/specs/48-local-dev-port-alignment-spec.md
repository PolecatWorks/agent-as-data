# Spec 48: Local Dev Port Alignment (`aad-be` HaMS `:8090`, `aad-fe` `:3004`)

**Status:** `complete`  
**Derived From:** Canonical `PolecatWorks/Mfe-shell` `spec/architecture/local-dev-port-registry.md`  
**Last Updated:** 2026-12-24  

## Objective

Align `agent-as-data` local dev ports with the canonical PolecatWorks local port registry so `aad-be` (`:8080` HTTP, `:8090` HaMS) and `aad-fe` (`:3004`) run side-by-side with `Mfe-shell`, `Angry-agent`, `data-engine`, and `Graphrag` without port collisions.

## Changes

1. **`Makefile`**:
   - Update `aad-be_HEALTH_PORT ?= 8090` (avoiding collision with other services' container-internal `:8079`).
   - Update `aad-fe_PORT ?= 3004` (matching `Mfe-shell/mfe-shell-container/public/assets/contents/shell-config.json` and eliminating the `:4200` collision with `Mfe-shell`).
   - Pass `--port $(aad-fe_PORT)` in `aad-fe-dev` via `npx ng serve --port $(aad-fe_PORT)`.
2. **`aad-fe-container/angular.json`**:
   - Align `serve-original.options.port` from `4203` to `3004` (preserving `"proxyConfig": "proxy.conf.json"` → `http://localhost:8080`).
3. **`integration-tests/run-tests-local.sh`**:
   - Update default `LOCAL_FE_URL` to `http://localhost:3004` and `LOCAL_HAMS_BE_URL` to `http://localhost:8090`.

## Test & Verification Strategy

- Run `make aad-be-test` to verify backend unit tests pass.
- Validate `angular.json` and `proxy.conf.json` JSON syntax.
