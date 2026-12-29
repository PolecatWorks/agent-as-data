# CI/CD Workflow Patterns (`agent-as-data`)

This document captures the canonical CI/CD workflow conventions for **agent-as-data**, which consumes reusable workflows from `PolecatWorks/ci-workflows`.

## PR vs. Merge Queue Flow

```mermaid
flowchart LR
    PR["Pull Request (pr-push.yaml)"] -->|"backend-test / frontend-test / helm-test"| Gate["Branch Ruleset (GitHub Actions)"]
    Gate -->|"All checks pass"| MQ["Merge Queue (publish.yaml)"]
    MQ -->|"Docker + Helm + Garden Integration"| Main["main"]
```

- **File Naming**: All workflow files in `.github/workflows/` use `.yaml` (e.g., `pr-push.yaml`, `publish.yaml`, `helm-release.yaml`).
- **PR (`pr-push.yaml`)**: Runs `detect-changes` and executes only fast checks (`backend-test`, `frontend-test`, `helm-test`).
- **Merge Queue (`merge_group` / `publish.yaml`)**: Builds Docker images (with in-Docker tests), packages & pushes Helm charts to GHCR OCI, and runs Garden integration tests on `polecatworks-runner`.

## Key Operational Rules

- **Branch Ruleset Source**: Required status checks (`backend-test / tests-complete`, `frontend-test / tests-complete`, `helm-test / tests-complete`, `tests-complete`) must be configured with source **GitHub Actions** (not **GitHub Merge Queue**), or PRs will be `BLOCKED` before entering the merge queue.
- **Helm OCI Push**: Reusable workflows lowercase `github.repository` and run `helm package` + `helm push` directly using `helm registry login ghcr.io`.
- **Docker Cache**: `docker/build-push-action` must pair `cache-from: type=gha,...` with `cache-to: type=gha,...,mode=max`.
- **Garden on `polecatworks-runner`**: Integration jobs must install `garden`, `kubectl`, and `helm`, configure in-cluster `kubeconfig`, and pass `PR_NUMBER`, `GARDEN_KUBECONTEXT=local`, `GHCR_TOKEN`, and `GHCR_USER` to `garden test`.
