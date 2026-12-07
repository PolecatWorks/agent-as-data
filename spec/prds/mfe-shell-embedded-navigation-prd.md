# PRD: MFE-Shell Embedded Navigation & Master-Detail Editor Parity

- **Status**: `active`
- **Owner**: `PolecatWorks Agent-as-Data UI`
- **Last Updated**: `2026-12-07`
- **Related Specs**: `[47-mfe-shell-embedded-routing-and-styling-spec.md](../specs/47-mfe-shell-embedded-routing-and-styling-spec.md)`
- **Canonical Contracts**: [UI Nested Routing Standard](../architecture/ui-nested-routing-standard.md), [Keycloak Service Auth Contract](../architecture/keycloak-service-auth-contract.md)

> [!NOTE]
> **PRD Scope Rule**: This PRD defines **Why** and **What** (product intent, user journeys, behavioral invariants, and measurable outcomes). Implementation mechanics, Angular routing helpers, and test plans live in `spec/specs/`.

---

## 1. Problem Statement & Why Now

Agent-as-Data Studio works well as a standalone application, where its Master-Detail editors (Agents, Skills, Traits, Tools, Knowledge Inspector, and Project Workbench) live at top-level routes. However, when mounted inside the PolecatWorks MFE Shell under a nested mount prefix, internal navigation breaks completely:

1. **Selecting any entity kicks the user out of the Studio**: Clicking an Agent, Skill, Trait, or Tool in the sidebar list — or clicking "New", switching views from the Studio top bar, or following cross-entity links — jumps to a root-level URL outside the MFE Shell's mount prefix. The host shell's fallback route intercepts the navigation and redirects the user back to Portal Home.
2. **Deep links and auto-selection fail when embedded**: Landing on a registry overview inside the MFE Shell does not auto-open the first entity in the editor window because route-matching checks assume standalone root URLs.
3. **Visual fidelity degrades when hosted**: Without portable styling compatibility inside the host shell, full-height Master-Detail layouts, sticky headers, and form editors lose their crisp structure.

Fixing embedded navigation and visual parity now enables operators to view, create, and edit Agents, Skills, Traits, Tools, and Knowledge seamlessly from inside the MFE Shell without sacrificing standalone operation.

---

## 2. Target Personas & Access

| Persona | Goal / Job-to-be-Done | Role / Permission Boundary |
| :--- | :--- | :--- |
| **Agent Author / Platform Engineer** | Open Agents, Skills, Traits, and Tools from the MFE Shell, inspect and edit definitions in the Master-Detail editor windows, and follow cross-links between related entities. | `DataAgentAdmins` — full create, edit, delete, and test permissions. |
| **Analyst / Reviewer** | Browse registered Agents, Skills, Knowledge documents, and Semantic Search results from the MFE Shell and open any result directly in its editor/inspector view. | `DataAgentUsers` — read and exploration access. |

---

## 3. Core Capabilities & User Journeys

```mermaid
sequenceDiagram
    actor User
    participant Shell as MFE Shell Portal
    participant Studio as Agent-as-Data Studio (Embedded)
    participant Editor as Master-Detail Editor Window

    User->>Shell: Opens Agents or Skills from Portal Nav / Launchpad
    Shell->>Studio: Mounts Studio under host mount prefix
    Studio->>Editor: Auto-selects first entity (or opens deep-linked entity ID)
    User->>Studio: Clicks another Agent, Skill, Trait, or Tool in sidebar
    Studio->>Editor: Updates editor window in-place while preserving host mount prefix
    User->>Studio: Clicks cross-entity link (e.g., Skill attached to Agent, or View Switcher)
    Studio->>Editor: Navigates to target Studio view inside host mount prefix (never exits to Portal Home)
```

### Key Capabilities
- **Mount-Prefix-Aware Navigation Everywhere**: Every in-app link, sidebar item selection, "New" creation button, post-save/post-delete redirect, view-switcher menu item, launchpad pillar card, and cross-entity reference (e.g., navigating from an Agent to a Skill, or from Semantic Search / Refactoring Lab to an entity editor) stays within the active mount prefix when embedded in MFE Shell, while continuing to work identically when run standalone.
- **Full Master-Detail Editor Parity**: Users can browse, select, create, edit, save, cancel, and delete Agents, Skills, Traits, and Tools inside MFE Shell with identical URL deep-linking, active-item highlighting, and auto-selection behavior as standalone mode.
- **Seamless Studio View Switching**: Switching between Agents, Skills, Traits, Tools, Workbench, Knowledge Inspector, Knowledge Explorer, Semantic Search, Network Visualizer, Refactoring Lab, and Architecture Detail from the Studio top bar works reliably inside MFE Shell.
- **Clean Embedded Layout**: Master-Detail split panes, scrollable sidebars, and editor forms fit cleanly inside the MFE Shell viewport with no double scrollbars or broken form outlines.

---

## 4. Product Invariants & UX Edge / Error States

### Behavioral Invariants
- **Host-Prefix Preservation**: No user action inside Agent-as-Data Studio may ever drop the host MFE Shell mount prefix or cause an unintended redirect to Portal Home.
- **Standalone / Embedded Parity**: Every route and editor workflow must work identically whether Agent-as-Data Studio is accessed standalone at root or embedded under a host shell prefix.
- **Deep-Link Shareability**: Copying and reloading a browser URL while viewing a specific Agent, Skill, Trait, Tool, Knowledge Node, or Workbench Thread inside MFE Shell must reopen that exact entity in its editor window.
- **Zero Data Loss on Navigation**: Canceling an edit or deleting an entity returns cleanly to the parent registry view within the current mount prefix.

### Edge, Failure & Degraded States
| Scenario | Expected User / Caller Experience |
| :--- | :--- |
| **Empty Registry (0 Entities)** | Displays the empty-state prompt with a working "Create New" action that opens the new-entity editor within the current mount prefix. |
| **Unknown Entity ID in URL** | Remains inside the Studio registry view and displays a clear not-found / fallback state rather than ejecting the user to Portal Home. |
| **Save / Validation Error** | Keeps the user in the active editor window with clear error feedback and preserved unsaved edits. |
| **Auth / Permission Denied (`401` / `403`)** | Surfaces an explicit permission error within the Studio view without silent fallback or redirect loops. |
| **Browser Refresh on Deep Link** | Reloads the portal and restores the exact embedded entity editor view. |

---

## 5. Measurable Success Metrics & Benchmarks

| Metric / Benchmark | Target | How Measured |
| :--- | :--- | :--- |
| **Embedded Editor Navigation Success** | 100% of registry selections, creates, saves, deletes, and view-switcher transitions preserve the mount prefix | Unit & router integration tests under both root and nested mount prefixes |
| **Zero Unintended Portal-Home Ejections** | 0 root-absolute internal route escapes across Studio pages and shared navigation components | Automated static/unit test audit |
| **Standalone Regression Rate** | 0 regressions in existing standalone frontend unit test suite | Existing frontend test suite pass |

---

## 6. Explicit Non-Goals / Out of Scope

- Changing backend REST API routes, database schemas, or entity data models.
- Redesigning the internal form fields or business logic of individual entity editors.
- Exposing Agent-as-Data editors as interactive canvas widgets inside Angry Agent's chat panel.

---

## 7. Risks, Trade-offs & Open Questions

- **Risks & Mitigations**: Relative navigation can behave subtly differently depending on whether the current route is a parent layout route (e.g., registry list) or a child detail route (e.g., entity editor). Mitigation: centralize mount-prefix resolution so both templates and programmatic navigation resolve consistently regardless of route depth, and verify with automated router tests under both standalone and nested-prefix configurations.
- **Key Trade-offs**: Using a dedicated mount-aware navigation helper vs. scattering `../` relative paths across dozens of templates. Centralizing prefix resolution avoids fragile `../` counting bugs when route depths vary (such as `/agents` vs `/agents/:id` vs `/workbench/:benchId/:threadId`).
- **Open Questions**:
  - None blocking; scope confirmed with user.

---

## 8. Cross-Repo Boundaries

| Dependency / Consumer | Direction | Canonical Contract |
| :--- | :--- | :--- |
| `PolecatWorks/Mfe-shell` | Upstream host portal | Portal Shell Navigation & Federated Styling (`Mfe-shell/spec/prds/portal-shell-navigation-and-styling-prd.md`) |
| `PolecatWorks/Mfe-shell` | Upstream IAM authority | Keycloak OIDC & Claims Contract (`Mfe-shell/spec/architecture/keycloak-oidc-and-claims-contract.md`) |

---

## PRD Quality Gate (Pre-Review Checklist)

- [x] Metadata header (`Status`, `Owner`, `Last Updated`, `Related Specs`) is complete.
- [x] Problem statement, personas, measurable metrics, explicit non-goals, and risks are filled in.
- [x] Contains **zero** source code, structs/interfaces, SQL DDL, CSS/Tailwind classes, CI/CD YAML, or file paths.
- [x] Indexed in [`spec/prds/README.md`](./README.md) with relative Markdown links.
