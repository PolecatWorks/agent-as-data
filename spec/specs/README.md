# Task Specifications (Specs) Registry

This directory contains task specifications and historical build snapshots for **Agent-As-Data (AAD)**. 

## Specification Lifecycle & Status Rules
- **Status Types**:
  - `draft`: Spec is under active authoring or refinement. **Modifications are only permitted in `draft` status**.
  - `complete`: Features and test definitions are fully implemented. **Complete specs are immutable** (cannot be modified except to transition to `deprecated`).
  - `deprecated`: Historical spec superseded by a newer specification.
- **Task-Focused & Ephemeral**: Spec files describe specific implementation tasks, schema designs, API contracts, and user journeys.
- **Historical Auditability**: Past specs are preserved to observe what was built and why design choices evolved.

## Implementation Build Order & Dependency Graph

The modular specifications must be implemented in the following strict dependency sequence:

```mermaid
flowchart TD
    subgraph CrossCuttingSpecs ["Cross-Cutting Architectural Reference Specs"]
        SchemaSpec["agent-schema-spec.md<br/>(Master DDL & REST/MCP Payloads)"]
        JourneysSpec["user-journeys-spec.md<br/>(Sequence Flows & End-to-End User Journeys)"]
    end

    subgraph Phase1 ["Phase 1: Foundation Layer"]
        Spec01["01-core-storage-spec.md<br/>(Database DDL & Migrations)"]:::complete
    end

    subgraph Phase2 ["Phase 2: Core Domain Engines"]
        Spec02["02-knowledge-engine-spec.md<br/>(RAG & Graph Store Engine)"]:::complete
        Spec03["03-declarative-agent-registry-spec.md<br/>(Agent & Skills Registry)"]:::complete
    end



    subgraph Phase3 ["Phase 3: Execution Runtimes & MCP"]
        Spec04["04-mcp-server-spec.md<br/>(Native MCP Server & Remote MCP Caching)"]:::complete
        Spec05["05-execution-guardrails-engine-spec.md<br/>(Sync/Async Runtimes & OCC State Sync)"]:::complete
    end



    subgraph Phase4 ["Phase 4: Quality, Compiler & Developer UI"]
        Spec06["06-agent-test-judge-engine-spec.md<br/>(Unit Testing & LLM-as-a-Judge Engine)"]:::complete
        Spec07["07-refactoring-compiler-engine-spec.md<br/>(Refactoring & Pre-Flight Compiler)"]:::complete
        Spec08["08-developer-ui-studio-spec.md<br/>(Angular 18+ Developer UI Workbench)"]:::complete
        Spec10["10-workbench-spec.md<br/>(Workbench File Management)"]:::complete
    end

    subgraph Phase5 ["Phase 5: Codebase Architecture & Agent Automation"]
        Spec09["09-backend-modular-architecture-spec.md<br/>(Backend Modular Layout & Webservice Routing)"]:::complete
        Spec11["11-workspace-agent-tool-execution-spec.md<br/>(Rig Tool Trait & Autonomous Multi-Turn Execution)"]:::complete
        Spec12["12-workbench-multiturn-context-and-agent-dispatch-spec.md<br/>(Multi-Turn Conversational History & Dynamic Dispatch)"]:::complete
    end

    subgraph Phase6 ["Phase 6: Workbench Benches & Project Memory"]
        Spec13["13-workbench-benches-domain-and-scoped-execution-spec.md<br/>(Bench Domain, Schema & Scoped Execution)"]:::complete
        Spec14["14-workbench-benches-and-threads-ui-navigation-spec.md<br/>(Benches & Scoped Threads UI Navigation)"]:::complete
        Spec15["15-workbench-bench-working-memory-spec.md<br/>(Bench Working Memory & Rig Tools)"]:::complete
    end

    subgraph Phase7 ["Phase 7: Action Lifecycle & Distributed Cancellation"]
        Spec16["16-workbench-persistent-action-tracking-and-cancellation-spec.md<br/>(Persistent Action Tracking & Pre-Tool Cancellation Backend)"]:::complete
        Spec17["17-workbench-action-in-progress-reload-and-cancellation-ui-spec.md<br/>(In-Progress Reload State & Cancellation UI)"]:::complete
    end

    subgraph Phase8 ["Phase 8: Platform Overview & Developer Orientation"]
        Spec18["18-home-page-architecture-overview-spec.md<br/>(Home Page Architecture Overview & Launchpad)"]:::complete
        Spec19["19-traits-registry-concept-guide-spec.md<br/>(Trait Registry Zero-Footprint Concept Guide)"]:::complete
        Spec20["20-global-concept-guide-component-spec.md<br/>(Global Concept Guide Reusable Component)"]:::complete
        Spec21["21-title-view-switcher-dropdown-spec.md<br/>(Top Bar Workspace Title View Switcher Dropdown)"]:::complete
        Spec22["22-universal-top-bar-consistency-spec.md<br/>(Universal Top Bar Consistency & Concept Guide Integration)"]:::complete
    end

    subgraph Phase9 ["Phase 9: Standalone MCP Container & Services"]
        Spec23["23-mcp-server-container-spec.md<br/>(MCP Server Container & Hello Tool)"]:::complete
    end

    classDef complete fill:#10B981,stroke:#047857,stroke-width:2px,color:#ffffff;
    classDef draft fill:#3B82F6,stroke:#1D4ED8,stroke-width:2px,color:#ffffff;

    SchemaSpec -.->|Informs Schema & Payloads| Spec01
    SchemaSpec -.->|Informs Schema & Payloads| Spec02
    SchemaSpec -.->|Informs Schema & Payloads| Spec03
    SchemaSpec -.->|Informs Schema & Payloads| Spec04
    SchemaSpec -.->|Informs Schema & Payloads| Spec05

    JourneysSpec -.->|Validates User Flows| Spec04
    JourneysSpec -.->|Validates User Flows| Spec05
    JourneysSpec -.->|Validates User Flows| Spec07
    JourneysSpec -.->|Validates User Flows| Spec08

    Spec01 --> Spec02
    Spec01 --> Spec03

    Spec02 --> Spec04
    Spec03 --> Spec04
    Spec03 --> Spec05

    Spec05 --> Spec06
    Spec03 --> Spec07
    
    Spec04 --> Spec08
    Spec05 --> Spec08
    Spec06 --> Spec08
    Spec07 --> Spec08
    Spec08 --> Spec10
    Spec08 --> Spec09
    Spec10 --> Spec09
    Spec09 --> Spec11
    Spec10 --> Spec11
    Spec11 --> Spec12
    Spec12 --> Spec13
    Spec13 --> Spec14
    Spec14 --> Spec15
    Spec15 --> Spec16
    Spec16 --> Spec17
    Spec17 --> Spec18
    Spec18 --> Spec19
    Spec19 --> Spec20
    subgraph Phase10 ["Phase 10: Remote MCP Ingestion, Sync & Execution"]
        Spec24["24-mcp-tool-ingestion-and-sync-spec.md<br/>(MCP Tool Ingestion, Sync & Execution)"]:::complete
        Spec25["25-mcp-tool-management-and-verification-ui-spec.md<br/>(MCP Tool Management & Verification UI)"]:::complete
    end

    subgraph Phase11 ["Phase 11: Production Observability & Startup Telemetry"]
        Spec26["26-startup-metrics-initialization-spec.md<br/>(Startup Metrics & Telemetry)"]:::complete
        Spec27["27-tokio-runtime-metrics-spec.md<br/>(Tokio Runtime Telemetry)"]:::complete
        Spec28["28-telemetry-pod-endpoint-resolution-spec.md<br/>(Telemetry Pod Endpoint Resolution)"]:::complete
    end

    subgraph Phase12 ["Phase 12: Knowledge Registry UI & BREAD"]
        Spec29["29-knowledge-registry-ui-bread-spec.md<br/>(Knowledge Registry UI & BREAD)"]:::complete
    end

    subgraph Phase13 ["Phase 13: Workbench Tool Execution Cards UI"]
        Spec30["30-workbench-tool-execution-cards-ui-spec.md<br/>(Tool Execution Cards UI)"]:::complete
    end

    subgraph Phase15 ["Phase 15: Knowledge Explorer Relational Tuples"]
        Spec32["32-knowledge-explorer-relational-tuples-spec.md<br/>(Knowledge Explorer Relational Tuples UI)"]:::complete
    end

    subgraph Phase17 ["Phase 17: Automated Entity Embeddings & Reverse References"]
        Spec34["34-automated-entity-embeddings-and-reverse-references-spec.md<br/>(Automated Entity Embeddings & Reverse References)"]:::complete
    end

    subgraph Phase22 ["Phase 22: Workbench Run Telemetry & Error Visualization"]
        Spec39["39-workbench-run-telemetry-and-error-visualization-spec.md<br/>(Run Telemetry & Error UI)"]:::complete
    end

    subgraph Phase23 ["Phase 23: Configurable Service Prefixes & VirtualService Composition"]
        Spec40["40-configurable-service-prefixes-and-virtualservice-spec.md<br/>(Configurable Service Prefixes & VirtualService)"]:::complete
    end

    subgraph Phase24 ["Phase 24: CLI Hydration Tools & Ecosystem Manifest Pack"]
        Spec41["41-cli-hydration-and-manifest-tool-spec.md<br/>(CLI Manifest Hydration, Validation & Export)"]:::complete
        Spec42["42-ecosystem-hydration-manifests-pack-spec.md<br/>(Canonical PolecatWorks Ecosystem Manifest Pack)"]:::complete
    end

    subgraph Phase25 ["Phase 25: Statistical Analytics Manifests & Rigor Guardrails"]
        Spec43["43-statistical-analytics-manifests-pack-spec.md<br/>(Statistical Analytics Manifests Extension)"]:::complete
        Spec44["44-statistical-rigor-guardrails-and-ablation-spec.md<br/>(Statistical Rigor Guardrails & STAT-TRAP Evaluation)"]:::complete
    end

    Spec20 --> Spec21
    Spec21 --> Spec22
    Spec09 --> Spec23
    Spec23 --> Spec24
    Spec24 --> Spec25
    Spec09 --> Spec26
    Spec23 --> Spec26
    Spec26 --> Spec27
    Spec27 --> Spec28
    Spec02 --> Spec29
    Spec08 --> Spec29
    Spec17 --> Spec30
    Spec30 --> Spec39
    Spec29 --> Spec32
    Spec03 --> Spec34
    Spec08 --> Spec34
    Spec09 --> Spec40
    Spec23 --> Spec40
    Spec24 --> Spec41
    Spec34 --> Spec41
    Spec40 --> Spec41
    Spec41 --> Spec42
    Spec42 --> Spec43
    Spec05 --> Spec44
    Spec06 --> Spec44
    Spec43 --> Spec44
```

## Index of Task Specifications

| Phase / Scope | Specification Document | Status | Category / Scope | Primary PRD Reference | Dependencies & Role |
| :---: | :--- | :---: | :--- | :--- | :--- |
| **Reference** | [agent-schema-spec.md](./agent-schema-spec.md) | `draft` | Consolidated Schema DDL Reference, Indices, & REST/MCP Payload Specifications | [Master PRD](../prds/agent-as-data-prd.md) | **Cross-Cutting Spec**: Source of truth for database DDL tables and JSON payloads across Phases 1-4 |
| **Reference** | [user-journeys-spec.md](./user-journeys-spec.md) | `draft` | Sequence Diagrams & End-to-End User Journeys (Knowledge, RAG, MCP, Compiler) | [Master PRD](../prds/agent-as-data-prd.md) | **Cross-Cutting Spec**: E2E integration test criteria and sequence flows validating Phases 2-4 |
| **Phase 1** | [01-core-storage-spec.md](./01-core-storage-spec.md) | `complete` | Database DDL Tables, Extension Init (`pgvector`), `sqlx` Migrations, & Seed Engine | [Master PRD](../prds/agent-as-data-prd.md) | Root Phase 1 Spec (Informed by `agent-schema-spec.md`) |
| **Phase 2** | [02-knowledge-engine-spec.md](./02-knowledge-engine-spec.md) | `complete` | Text Chunks RAG, SPO Graph Store, Canonical Entity Resolution, & Pruning | [Knowledge PRD](../prds/knowledge-data-system-prd.md) | Depends on [01-core-storage-spec.md](./01-core-storage-spec.md) |
| **Phase 2** | [03-declarative-agent-registry-spec.md](./03-declarative-agent-registry-spec.md) | `complete` | Declarative Agents, Managed Skills, Skill Promotion, & Trait Verification | [Agent Registry PRD](../prds/agent-registry-execution-prd.md) | Depends on [01-core-storage-spec.md](./01-core-storage-spec.md) |
| **Phase 3** | [04-mcp-server-spec.md](./04-mcp-server-spec.md) | `complete` | Native MCP Server (Stdio/SSE), 11 Tools, & Remote MCP Registration | [Master PRD](../prds/agent-as-data-prd.md) | Depends on [02-knowledge-engine-spec.md](./02-knowledge-engine-spec.md) & [03-declarative-agent-registry-spec.md](./03-declarative-agent-registry-spec.md) |
| **Phase 3** | [05-execution-guardrails-engine-spec.md](./05-execution-guardrails-engine-spec.md) | `complete` | Sync/Async Execution Engine, Guardrails, OCC State Sync, & Webhooks | [Agent Registry PRD](../prds/agent-registry-execution-prd.md) | Depends on [01-core-storage-spec.md](./01-core-storage-spec.md) & [03-declarative-agent-registry-spec.md](./03-declarative-agent-registry-spec.md) |
| **Phase 4** | [06-agent-test-judge-engine-spec.md](./06-agent-test-judge-engine-spec.md) | `complete` | Probabilistic Unit Testing, LLM-as-a-Judge Evaluation, & CI Quality Gates | [Agent Registry PRD](../prds/agent-registry-execution-prd.md) | Depends on [03-declarative-agent-registry-spec.md](./03-declarative-agent-registry-spec.md) & [05-execution-guardrails-engine-spec.md](./05-execution-guardrails-engine-spec.md) |
| **Phase 4** | [07-refactoring-compiler-engine-spec.md](./07-refactoring-compiler-engine-spec.md) | `complete` | Overlap Cluster Refactoring Engine & Pre-Flight Agent Network Compiler | [Agent Registry PRD](../prds/agent-registry-execution-prd.md) | Depends on [03-declarative-agent-registry-spec.md](./03-declarative-agent-registry-spec.md) |
| **Phase 4** | [08-developer-ui-studio-spec.md](./08-developer-ui-studio-spec.md) | `complete` | Angular 18+ Web Dashboard (`aad-fe-container`), Interactive Testing Studio (Skills Layout & Prompt Inspector), & Rig Ollama Execution | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Depends on [04-mcp-server-spec.md](./04-mcp-server-spec.md), [05-execution-guardrails-engine-spec.md](./05-execution-guardrails-engine-spec.md), [06-agent-test-judge-engine-spec.md](./06-agent-test-judge-engine-spec.md), & [07-refactoring-compiler-engine-spec.md](./07-refactoring-compiler-engine-spec.md) |
| **Phase 4** | [10-workbench-spec.md](./10-workbench-spec.md) | `complete` | Workbench Thread File Management UI | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Depends on [08-developer-ui-studio-spec.md](./08-developer-ui-studio-spec.md) |
| **Phase 5** | [09-backend-modular-architecture-spec.md](./09-backend-modular-architecture-spec.md) | `complete` | Backend Codebase Layout, CLI Separation (`main.rs`), App Runtime (`lib.rs`), Webservice Router (`webserver/`), & Domain Models (`models/`) | [Master PRD](../prds/agent-as-data-prd.md) | Depends on Phases 1-4 |
| **Phase 5** | [11-workspace-agent-tool-execution-spec.md](./11-workspace-agent-tool-execution-spec.md) | `complete` | Rig `Tool` Trait Implementation, Autonomous Multi-Turn `AgentBuilder` Execution Loop, & Self-Correcting Tool Error Recovery | [Workspace Tools PRD](../prds/workspace-filesystem-tools-prd.md) | Depends on [09-backend-modular-architecture-spec.md](./09-backend-modular-architecture-spec.md) & [10-workbench-spec.md](./10-workbench-spec.md) |
| **Phase 5** | [12-workbench-multiturn-context-and-agent-dispatch-spec.md](./12-workbench-multiturn-context-and-agent-dispatch-spec.md) | `complete` | Multi-Turn Conversational History Retention, Adaptive Inference Timeout, & Thread-Aware Prompt Dispatch | [Workspace Tools PRD](../prds/workspace-filesystem-tools-prd.md) | Depends on [11-workspace-agent-tool-execution-spec.md](./11-workspace-agent-tool-execution-spec.md) |
| **Phase 6** | [13-workbench-benches-domain-and-scoped-execution-spec.md](./13-workbench-benches-domain-and-scoped-execution-spec.md) | `complete` | Benches Domain Models, Database Migrations, Scoped Filesystem APIs (`/tmp/workspace/benches/<id>`), and Rig Tool Scoping | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Step 1 of Phase 6 (Depends on Spec 12) |
| **Phase 6** | [14-workbench-benches-and-threads-ui-navigation-spec.md](./14-workbench-benches-and-threads-ui-navigation-spec.md) | `complete` | Scoped Bench Switcher Dropdown, Inline Non-Modal Management, Offset Deletion Confirmation, Top Bar Breadcrumbs & Smart Routing | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Step 2 of Phase 6 (Depends on Spec 13) |
| **Phase 6** | [15-workbench-bench-working-memory-spec.md](./15-workbench-bench-working-memory-spec.md) | `complete` | Bench Working Memory Schema (`bench_memory`), UI Scratchpad Editor Tab, and Rig Memory Tools (`read_bench_memory`, `update_bench_memory`) | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Step 3 of Phase 6 (Depends on Spec 13 & 14) |
| **Phase 7** | [16-workbench-persistent-action-tracking-and-cancellation-spec.md](./16-workbench-persistent-action-tracking-and-cancellation-spec.md) | `complete` | Thread Runs Persistence Schema (`thread_runs`), Async Worker Dispatch (`202 Accepted`), Active Run Query, & Distributed Pre-Tool Cancellation | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Step 1 of Phase 7 (Depends on Spec 13 & 15) |
| **Phase 7** | [17-workbench-action-in-progress-reload-and-cancellation-ui-spec.md](./17-workbench-action-in-progress-reload-and-cancellation-ui-spec.md) | `complete` | Active Run Screen Reload State Restoration, Animated Phase Banner, Interactive Cancel Action, & System Badge Formatting | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Step 2 of Phase 7 (Depends on Spec 14 & 16) |
| **Phase 8** | [18-home-page-architecture-overview-spec.md](./18-home-page-architecture-overview-spec.md) | `complete` | Home Page Architecture Overview, 5-Stage System Lifecycle Flow, Trait Contract Deep-Dive & 10-Module Launchpad | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 8 Spec (Depends on Spec 17) |
| **Phase 8** | [19-traits-registry-concept-guide-spec.md](./19-traits-registry-concept-guide-spec.md) | `complete` | Trait Registry Zero-Footprint Concept Guide (Hover/Pinned Popover & Editor Tab Mappings) | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 8 Spec (Depends on Spec 18) |
| **Phase 8** | [20-global-concept-guide-component-spec.md](./20-global-concept-guide-component-spec.md) | `complete` | Global Concept Guide Reusable Component & Multi-View Top Bar Integration | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 8 Spec (Depends on Spec 19) |
| **Phase 8** | [21-title-view-switcher-dropdown-spec.md](./21-title-view-switcher-dropdown-spec.md) | `complete` | Top Bar Workspace Title View Switcher Dropdown | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 8 Spec (Depends on Spec 20) |
| **Phase 8** | [22-universal-top-bar-consistency-spec.md](./22-universal-top-bar-consistency-spec.md) | `complete` | Universal Top Bar Consistency & Concept Guide Integration Across All Views | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 8 Spec (Depends on Spec 21) |
| **Phase 9** | [23-mcp-server-container-spec.md](./23-mcp-server-container-spec.md) | `deprecated` | Dedicated MCP Server Container (`aad-mcp-container`), Helm Chart (`charts/agent-as-data-mcp`), Backend Config Parity & `hello` Tool *(superseded by Spec 45)* | [MCP Server Container PRD](../prds/mcp-server-container-prd.md) | Phase 9 Spec (Depends on Spec 09; superseded by Spec 45) |
| **Phase 10** | [24-mcp-tool-ingestion-and-sync-spec.md](./24-mcp-tool-ingestion-and-sync-spec.md) | `complete` | Remote MCP Tool Ingestion, Handshake, Schema Discovery (`tools/list`), On-Demand / Webhook Sync & Execution Bridge | [Agent Registry PRD](../prds/agent-registry-execution-prd.md) | Phase 10 Spec (Depends on Spec 23) |
| **Phase 10** | [25-mcp-tool-management-and-verification-ui-spec.md](./25-mcp-tool-management-and-verification-ui-spec.md) | `complete` | HTTP Transport Selection, "Sync Now" Refresh, Discovered Tools Schema Inspector & In-Browser Interactive Tool Verification Console | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 10 Spec (Depends on Spec 24) |
| **Phase 11** | [26-startup-metrics-initialization-spec.md](./26-startup-metrics-initialization-spec.md) | `complete` | Baseline Startup Metrics Initialization (`app_info`), Safe HaMS Closure Registration & MCP HTTP Telemetry Layer | [Master PRD](../prds/agent-as-data-prd.md), [MCP PRD](../prds/mcp-server-container-prd.md) | Phase 11 Spec (Depends on Spec 09 & Spec 23) |
| **Phase 11** | [27-tokio-runtime-metrics-spec.md](./27-tokio-runtime-metrics-spec.md) | `complete` | Tokio Runtime Metrics Telemetry Instrumentation (`tokio-metrics`) in HaMS Prometheus Exports | [Master PRD](../prds/agent-as-data-prd.md), [MCP PRD](../prds/mcp-server-container-prd.md) | Phase 11 Spec (Depends on Spec 26) |
| **Phase 11** | [28-telemetry-pod-endpoint-resolution-spec.md](./28-telemetry-pod-endpoint-resolution-spec.md) | `complete` | Test Harness Telemetry & Pod Endpoint Resolution Abstraction (Local vs. In-Cluster Pod IPs) | [Master PRD](../prds/agent-as-data-prd.md), [Testing Kit PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 11 Spec (Depends on Spec 27) |
| **Phase 12** | [29-knowledge-registry-ui-bread-spec.md](./29-knowledge-registry-ui-bread-spec.md) | `complete` | Knowledge Registry UI/UX parity, Data Model expansion (`description`, `tags`), and BREAD capabilities | [Knowledge PRD](../prds/knowledge-data-system-prd.md) | Phase 12 Spec (Depends on Spec 02 & 08) |
| **Phase 13** | [30-workbench-tool-execution-cards-ui-spec.md](./30-workbench-tool-execution-cards-ui-spec.md) | `complete` | Workbench Tool Execution Cards UI & Structured Outcome Rendering | [Workspace Tools PRD](../prds/workspace-filesystem-tools-prd.md), [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Phase 13 Spec (Depends on Spec 17) |
| **Phase 14** | [31-knowledge-mcp-journey-spec.md](./31-knowledge-mcp-journey-spec.md) | `complete` | Knowledge Base MCP Journey & Autonomous Tool Definitions | [Knowledge Base MCP Journey PRD](../prds/knowledge-mcp-journey-prd.md) | Phase 14 Spec (Depends on Spec 02 & Spec 24) |
| **Phase 15** | [32-knowledge-explorer-relational-tuples-spec.md](./32-knowledge-explorer-relational-tuples-spec.md) | `complete` | Knowledge Explorer System Relational Tuples Graph & Inspection UI | [Knowledge PRD](../prds/knowledge-data-system-prd.md), [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 15 Spec (Depends on Spec 02, 03, 08 & Spec 29) |
| **Phase 16** | [33-knowledge-markdown-import-spec.md](./33-knowledge-markdown-import-spec.md) | `complete` | Knowledge Markdown Import via LLM Extraction | [Knowledge PRD](../prds/knowledge-data-system-prd.md) | Phase 16 Spec (Depends on Spec 29) |
| **Phase 17** | [34-automated-entity-embeddings-and-reverse-references-spec.md](./34-automated-entity-embeddings-and-reverse-references-spec.md) | `complete` | Automated Entity Embeddings Lifecycle via BREAD Handlers, Reverse References, & UI Sync Button Removal | [Semantic Search Discovery PRD](../prds/semantic-search-page-prd.md), [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 17 Spec (Depends on Spec 03, Spec 08, Spec 13) |
| **Phase 18** | [35-knowledge-markdown-document-retention-spec.md](./35-knowledge-markdown-document-retention-spec.md) | `complete` | Knowledge Markdown Document Retention & Bidirectional Concept Provenance | [Knowledge PRD](../prds/knowledge-data-system-prd.md) | Phase 18 Spec (Depends on Spec 33) |
| **Phase 19** | [36-knowledge-inspector-router-selection-spec.md](./36-knowledge-inspector-router-selection-spec.md) | `complete` | Knowledge Inspector Router State Synchronization & Deep Linking | [Knowledge PRD](../prds/knowledge-data-system-prd.md), [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 19 Spec (Depends on Spec 29 & Spec 35) |
| **Phase 20** | [37-common-reusable-components-library-spec.md](./37-common-reusable-components-library-spec.md) | `draft` | Common Reusable Components Library | [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 20 Spec (Depends on UI standards) |
| **Phase 21** | [38-ui-nested-routing-refactor-spec.md](./38-ui-nested-routing-refactor-spec.md) | `draft` | UI Nested Routing Refactor (Layouts, Outlets, Master-Detail decoupling) | [Nested Routing PRD](../prds/ui-nested-routing-refactor-prd.md) | Phase 21 Spec |
| **Phase 22** | [39-workbench-run-telemetry-and-error-visualization-spec.md](./39-workbench-run-telemetry-and-error-visualization-spec.md) | `complete` | Workbench Run Telemetry, Token Metrics & Error Logging Visualization | [Workbench Bench & Thread PRD](../prds/workbench-bench-thread-prd.md) | Phase 22 Spec (Depends on Spec 16 & Spec 30) |
| **Phase 23** | [40-configurable-service-prefixes-and-virtualservice-spec.md](./40-configurable-service-prefixes-and-virtualservice-spec.md) | `complete` | Configurable Service Prefixes (`/api/aad/v1`, `/api/aad-mcp/v1`, `/mfe/aad`) & Istio VirtualService Composition | [Master PRD](../prds/agent-as-data-prd.md), [MCP PRD](../prds/mcp-server-container-prd.md), [Agent UI PRD](../prds/agent-ui-testing-kit-prd.md) | Phase 23 Spec (Depends on Spec 09 & Spec 23) |
| **Phase 24** | [41-cli-hydration-and-manifest-tool-spec.md](./41-cli-hydration-and-manifest-tool-spec.md) | `complete` | CLI Manifest Hydration (`apply`, `validate`, `get`, `delete`, `export`, `sync-tools`), DAG Topo-Sort, Name-to-UUID Resolution, Templating, Auth & REST API Parity | [CLI Manifest & Hydration Tool PRD](../prds/cli-manifest-tool-prd.md) | Step 1 of Phase 24 (Supersedes `cli-manifest-tool-spec.md`; depends on Spec 24, 34, 40) |
| **Phase 24** | [42-ecosystem-hydration-manifests-pack-spec.md](./42-ecosystem-hydration-manifests-pack-spec.md) | `complete` | Canonical PolecatWorks 5-Repo Ecosystem Hydration Manifest Pack (`manifests/ecosystem/` & `manifests/vars/`) & Makefile Targets | [CLI Manifest & Hydration Tool PRD](../prds/cli-manifest-tool-prd.md), [Data Semantic Stewardship PRD](../prds/data-semantic-stewardship-and-provenance-prd.md) | Step 2 of Phase 24 (Depends on Spec 41) |
| **Phase 25** | [43-statistical-analytics-manifests-pack-spec.md](./43-statistical-analytics-manifests-pack-spec.md) | `complete` | Statistical Analytics Manifests Extension (`AppliedStatistician` Trait, 5 Statistical Skills, `Applied Statistician Agent` in `manifests/ecosystem/`) | [Analytics Skills & Guardrails PRD](../prds/analytics-thinking-skills-and-guardrails-prd.md), [CLI Manifest & Hydration Tool PRD](../prds/cli-manifest-tool-prd.md) | Step 1 of Phase 25 (Depends on Spec 41 & Spec 42) |
| **Phase 25** | [44-statistical-rigor-guardrails-and-ablation-spec.md](./44-statistical-rigor-guardrails-and-ablation-spec.md) | `complete` | Configurable `soft`/`strict` Statistical Rigor Guardrails (4 Gates) & `STAT-TRAP-01..04` Ablation Evaluation | [Analytics Skills & Guardrails PRD](../prds/analytics-thinking-skills-and-guardrails-prd.md) | Step 2 of Phase 25 (Depends on Spec 05, Spec 06 & Spec 43) |
| **Phase 26** | [45-unified-aad-mcp-and-container-consolidation-spec.md](./45-unified-aad-mcp-and-container-consolidation-spec.md) | `complete` | Removal of standalone `aad-mcp-container` & Unified In-Process AAD MCP Server (`POST /mcp`, `/api/aad/v1/mcp`, `/api/v1/mcp`) + Internal Workbench Rig Tools | [Unified AAD MCP Server PRD](../prds/mcp-server-container-prd.md), [Master PRD](../prds/agent-as-data-prd.md) | Phase 26 Spec (Supersedes Spec 23; depends on Spec 04, 31, 40) |
| **Phase 27** | [46-keycloak-jwks-auth-and-claims-spec.md](./46-keycloak-jwks-auth-and-claims-spec.md) | `draft` | Keycloak JWKS Authentication, `agent-as-data-api` Claims Gatekeeper & `agent-as-data-sa` Service Auth | [Keycloak PRD](../prds/keycloak-claims-and-service-auth-prd.md) | Phase 27 Spec (Depends on Spec 09, 40, 45) |
| **Phase 28** | [47-secret-hot-reload-and-mount-hygiene-spec.md](./47-secret-hot-reload-and-mount-hygiene-spec.md) | `complete` | Zero-`subPath` ConfigMap Mounts, Trimmed Secret Resolution, `hams::watcher` Integration & Live `sqlx::PgPool` Credential Rotation | Canonical `PolecatWorks/Graphrag` `spec/architecture/secret-hot-reload-contract.md` | Phase 28 Spec (Depends on Spec 09, 26 & `PolecatWorks/hams` `0.4.0`) |
| **Phase 28** | [47-mfe-shell-embedded-routing-and-styling-spec.md](./47-mfe-shell-embedded-routing-and-styling-spec.md) | `complete` | MFE-Shell Embedded Routing (`AadRouteService`, `AadRoutePipe`, `aadMountRoot`) & Master-Detail Editor Parity | [MFE-Shell Embedded Navigation PRD](../prds/mfe-shell-embedded-navigation-prd.md) | Phase 28 Spec (Depends on Spec 38, 40) |
| **Phase 29** | [48-local-dev-port-alignment-spec.md](./48-local-dev-port-alignment-spec.md) | `complete` | Local Dev Port Alignment (`aad-be` `:8080` / HaMS `:8090`, `aad-fe` `:3004`) | Canonical `PolecatWorks/Mfe-shell` `spec/architecture/local-dev-port-registry.md` | Phase 29 Spec |


- [CLI Manifest Tool Spec](./cli-manifest-tool-spec.md) (`deprecated` — superseded by Spec 41)


- [12. Skills Registry Tools Spec](./12-skills-tools-spec.md)
- [13. Semantic Search Discovery Page Spec](./13-semantic-search-page-spec.md)
- [29. Refactoring Lab UI Enhancement Spec](./29-refactoring-lab-ui-enhancement-spec.md)
