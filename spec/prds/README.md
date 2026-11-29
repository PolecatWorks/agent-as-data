# Product Requirements Documents (PRDs) Registry

This directory contains the long-term, persistent Product Requirements Documents (PRDs) defining the architecture, objectives, data models, and features of **Agent-As-Data (AAD)**.

> **Authoring Standard**: All new or refreshed PRDs must follow [`PRD_TEMPLATE.md`](./PRD_TEMPLATE.md) and the document taxonomy in [`AGENTS.md`](../../AGENTS.md).

## Document Hierarchy & Structure

| Document | Description |
| :--- | :--- |
| [agent-as-data-prd.md](./agent-as-data-prd.md) | **Master PRD**: High-level platform architecture, single-backend design (`aad-be-container`), configurable service prefixes (`/api/aad/v1`, `/mcp`, `/mfe/aad`) with zero-rewrite Istio VirtualService composition, fail-fast startup validation, HaMS sidecar health/metrics with baseline startup telemetry (`tokio-metrics`), and Pod Endpoint Resolution Abstraction for telemetry tests. |
| [knowledge-data-system-prd.md](./knowledge-data-system-prd.md) | **Knowledge System PRD**: Long-term Project Memory, RAG vector chunks (`pgvector`), Graph Tuples (SPO), BREAD Operations UI, router state synchronization & deep linking (`/knowledge-inspector/:id`), AI markdown import with source document retention & bidirectional concept provenance, Knowledge Explorer ecosystem graph with relational tuple visualization, and native MCP tools. |
| [agent-registry-execution-prd.md](./agent-registry-execution-prd.md) | **Agent Registry PRD**: Declarative agent storage, versioning (`agent_revisions`), automated entity embeddings lifecycle synchronization/purge on create/update/delete with reverse references, execution engine (sync/async & guardrails), and Remote MCP Tool Ingestion, Synchronization & Execution Engine. |
| [agent-ui-testing-kit-prd.md](./agent-ui-testing-kit-prd.md) | **Agent UI PRD**: Developer UI container (`aad-fe-container`) built with Angular 18+, TailwindCSS, and Angular Material for agent development, MFE hosting under `/mfe/aad` with dynamic `app-config.json` `apiPath` (`/api/aad/v1`) resolution, zero manual sync button UI architecture (automated backend BREAD vector synchronization), route-driven entity selection parity (`/agents/:id`, `/traits/:id`, `/skills/:id`, `/tools/:id`, `/knowledge-inspector/:id`), live testing, SSE token streaming, Mermaid network graph visualization, Knowledge Explorer with SPO tuple inspection, and MCP server management. |
| [workspace-filesystem-tools-prd.md](./workspace-filesystem-tools-prd.md) | **Workspace Tools & Agent Execution PRD**: Standardized Rig `Tool` trait implementations (`read_file`, `write_file`, `list_files`, etc.), autonomous multi-turn `AgentBuilder` execution loops, conversational history retention, structured tool execution presentation standards, and distributed pre-tool cancellation safeguards. |
| [workbench-bench-thread-prd.md](./workbench-bench-thread-prd.md) | **Workbench Benches, Threads & Workspace Memory PRD**: Isolated bench project workspaces (`/tmp/workspace/benches/<bench_id>`), immutable thread-to-bench scoping, modal-free inline management, active bench visual context & smart URL routing, phased bench memory, persistent action tracking with distributed cancellation (`thread_runs`), UI Tool Execution Card rendering, and Run Telemetry, Token Metrics & Error Logging Visualization. |
| [workbench-multiturn-journeys-prd.md](./workbench-multiturn-journeys-prd.md) | **Workbench Multi-Turn Journeys PRD**: Details 3 multi-turn chat interaction journeys to validate file manipulation, context retention, and introduces a Code Execution MCP Server sandbox for running dynamic code securely. |
| [cli-manifest-tool-prd.md](./cli-manifest-tool-prd.md) | **CLI Manifest & Hydration Tool PRD**: Defines `aad-be ctl` (`apply`, `validate`, `get`, `delete`, `export`, `sync-tools`) for declarative YAML hydration and dehydration of Traits, Tools, Skills, and Agents via the REST API—with dependency-ordered DAG execution, name-to-UUID resolution, `${VAR:-default}` templating, idempotent upsert-by-name, degraded bootstrap tool registration, offline validation, `--dry-run`, standalone `--url` targeting, Bearer JWT auth, and the canonical 5-repo PolecatWorks Ecosystem Hydration Pack (`manifests/ecosystem/`). |
| [semantic-search-page-prd.md](./semantic-search-page-prd.md) | **Semantic Search Discovery PRD**: Natural language task context discovery (`/agent-context`), automated `entity_embeddings` lifecycle synchronization across Agents, Skills, Traits, and Tools on BREAD operations, explicit reverse references (`origin_id`, `origin_type`, `origin_uri`, `origin_name`), PostgreSQL hybrid cover-density ranking (`ts_rank_cd`), enter-to-submit keydown handling, entity deduplication, and refined discovery cards with direct entity routing. |
| [data-semantic-stewardship-and-provenance-prd.md](./data-semantic-stewardship-and-provenance-prd.md) | **Data Semantic Stewardship, Algorithm Synthesis & Provenance PRD**: Orchestrates `data-engine` and `Graphrag` MCP servers for autonomous semantic layer discovery, fan-out-safe query/algorithm synthesis, epistemic HITL guardrails, algorithm-to-skill promotion, and cross-repo provenance lineage. |
| [analytics-thinking-skills-and-guardrails-prd.md](./analytics-thinking-skills-and-guardrails-prd.md) | **Analytics Thinking Skills, AppliedStatistician Trait & Statistical Guardrails PRD**: Defines the `AppliedStatistician` trait contract (extending `ProvenanceDataAnalyst`), five composable statistical methodology skills and the `Applied Statistician Agent` packaged inside `manifests/ecosystem/` (hydrated via `aad-be ctl apply`), configurable `soft`/`strict` statistical rigor guardrails (4 gates), and `STAT-TRAP-01`..`STAT-TRAP-04` evaluation criteria. |

## Architecture & Platform Standards
- [Architecture, Contracts & Platform Standards (`spec/architecture/README.md`)](../architecture/README.md)
  - [Keycloak Service Auth Contract](../architecture/keycloak-service-auth-contract.md)
  - [UI Nested Routing Standard](../architecture/ui-nested-routing-standard.md)

## Deprecated PRDs (Historical Audit Only)
- [mcp-server-container-prd.md](./mcp-server-container-prd.md) *(deprecated — standalone `aad-mcp-container` removed; superseded by [`agent-as-data-prd.md`](./agent-as-data-prd.md) and Spec 45)*
- [skills-registry-tools-prd.md](./skills-registry-tools-prd.md) *(deprecated — subsumed by [`agent-registry-execution-prd.md`](./agent-registry-execution-prd.md) and Spec 12)*
- [knowledge-mcp-journey-prd.md](./knowledge-mcp-journey-prd.md) *(deprecated — subsumed by [`knowledge-data-system-prd.md`](./knowledge-data-system-prd.md) and Spec 31)*

## Governance & Lifecycle Rules
1. **Source of Truth**: PRD files in this directory define the permanent vision and requirements for the platform.
2. **Iterative Evolution**: As new features or capabilities are conceptualized, PRDs are updated to reflect the expanded scope.
3. **Relation to Specs**: Ephemeral execution tasks and historical implementation snapshots live in `spec/specs/` and reference these PRDs.
