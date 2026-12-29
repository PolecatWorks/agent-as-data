# Architecture, Contracts & Platform Standards (`agent-as-data`)

This directory holds cross-cutting technical architecture documents, frontend engineering standards, and service-specific IAM bindings for **agent-as-data**. Product capabilities belong in [`spec/prds/`](../prds/README.md); ephemeral TDD implementation plans live in [`spec/specs/`](../specs/README.md).

## Architecture & Platform Documents

| Document | Scope |
| :--- | :--- |
| [keycloak-service-auth-contract.md](./keycloak-service-auth-contract.md) | `agent-as-data-api` JWKS verification, domain client roles, and `agent-as-data-sa` M2M credentials. |
| [ui-nested-routing-standard.md](./ui-nested-routing-standard.md) | Angular Master-Detail nested routing architecture (`<router-outlet>`, deep-linking, and layout/selection isolation). |
| [ci-cd-workflow-patterns.md](./ci-cd-workflow-patterns.md) | PR vs. Merge Queue CI/CD split, `.yaml` naming, Helm OCI push, Docker GHA cache, and `polecatworks-runner` Garden setup. |

## Canonical Cross-Repo Contracts (Owned Elsewhere)
- **Keycloak OIDC & Realm Claims**: Owned by `PolecatWorks/Mfe-shell` (`spec/architecture/keycloak-oidc-and-claims-contract.md`).
- **Shared Canvas Protocol (`MfeCanvasController`)**: Owned by `PolecatWorks/Mfe-shell` (`spec/architecture/shared-canvas-protocol.md`).
- **Hot-Reloadable Kubernetes Secrets & `hams::watcher`**: Owned by `PolecatWorks/Graphrag` (`spec/architecture/secret-hot-reload-contract.md`) and implemented in `PolecatWorks/hams`.
- **Local Development Port Registry & Dev-Server Topology**: Owned by `PolecatWorks/Mfe-shell` (`spec/architecture/local-dev-port-registry.md`).
