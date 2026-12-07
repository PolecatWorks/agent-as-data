# Spec 47: MFE-Shell Embedded Routing & Master-Detail Editor Parity

- **Status**: `complete`
- **Derived From PRD**: [mfe-shell-embedded-navigation-prd.md](../prds/mfe-shell-embedded-navigation-prd.md)
- **Target Repo**: `PolecatWorks/agent-as-data`

---

## 1. Root Cause & Architectural Solution

When `aad-fe-container` is loaded inside `Mfe-shell` via Native Federation (`loadRemoteModule('aad', './routes')`), all AAD routes live under a host mount prefix (e.g., `/home/aad/...`). Currently, `aad-fe-container` hardcodes root-absolute paths (`/agents`, `/skills`, `/traits`, `/tools`, `['/agents', id]`, etc.) in both templates (`routerLink`) and TypeScript (`this.router.navigate(...)`, `this.router.url.split('?')[0] === '/agents'`). Any click or programmatic navigation inside `Mfe-shell` escapes `/home/aad` and hits `Mfe-shell`'s `**` redirect to `/home`.

### Solution: `AadRouteService` + `AadRoutePipe` + `aadMountRoot` Route Marker
1. **Route Marker (`src/app/app.routes.ts`)**:
   - Wrap the AAD route table in a pathless parent route `{ path: '', data: { aadMountRoot: true }, children: [...] }`.
   - Export both `routes` and `remoteRoutes` referencing this wrapped table so standalone and federated hosts behave identically.
2. **`AadRouteService` (`src/app/services/aad-route.service.ts`)**:
   - Walks `this.router.routerState.snapshot.root` to locate the active route carrying `data['aadMountRoot'] === true`, collecting all ancestor URL segments into a normalized mount prefix (e.g. `''` standalone, `'/home/aad'` inside `Mfe-shell`, or any custom host prefix `'/custom/studio'`).
   - Exposes:
     - `getMountPrefix(): string` — returns `''` (standalone) or `'/home/aad'` (embedded).
     - `resolveCommands(commands: string | readonly (string | number)[]): (string | number)[]` — prefixes the leading segment when it starts with `/` (e.g., `['/agents', '123']` -> `['/home/aad/agents', '123']` when embedded, or `['/agents', '123']` when standalone).
     - `resolvePath(path: string): string` — resolves a string path (`'/skills'` -> `'/home/aad/skills'` or `'/skills'`).
     - `navigate(commands: readonly (string | number)[], extras?: NavigationExtras): Promise<boolean>` — calls `this.router.navigate(this.resolveCommands(commands), extras)`.
     - `isAt(path: string): boolean` — compares `this.router.url.split('?')[0]` against `this.resolvePath(path)` (stripping trailing slashes) so auto-selection on `/agents`, `/skills`, `/traits`, `/tools`, and `/knowledge-inspector` works identically in standalone and embedded modes.
3. **`AadRoutePipe` (`src/app/pipes/aad-route.pipe.ts`)**:
   - Standalone Angular pipe (`name: 'aadRoute'`, `pure: false` or lightweight prefix resolution via `AadRouteService`) that transforms `'/agents' | aadRoute` or `['/agents', agent.id] | aadRoute` for `[routerLink]` bindings in templates.

---

## 2. Files to Update

| Area | Files |
| :--- | :--- |
| **Core Routing Infrastructure** | `src/app/app.routes.ts`, `src/app/services/aad-route.service.ts`, `src/app/services/aad-route.service.spec.ts`, `src/app/pipes/aad-route.pipe.ts` |
| **Shared Navigation & Guides** | `src/app/components/shared/top-navbar/top-navbar.component.{html,ts}`, `src/app/components/concept-guide/concept-guide.component.{html,ts}` |
| **Master-Detail Registries** | `src/app/pages/agent-registry/{agent-registry-layout/agent-registry-layout.component.{html,ts}, agent-detail.component.ts, agent-empty/agent-empty.component.ts}`<br>`src/app/pages/skills-registry/{skills-registry-layout/skills-registry-layout.component.{html,ts}, skill-detail.component.ts, skill-empty/skill-empty.component.ts}`<br>`src/app/pages/traits-registry/{traits-registry-layout/traits-registry-layout.component.{html,ts}, trait-detail.component.ts, trait-empty/trait-empty.component.ts}`<br>`src/app/pages/tool-manager/{tool-manager-layout/tool-manager-layout.component.{html,ts}, tool-detail.component.ts}` |
| **Secondary Studio Views** | `src/app/pages/home/home.component.{html,ts}`, `src/app/pages/detail/detail.component.{html,ts}`, `src/app/pages/knowledge-inspector/knowledge-inspector.component.ts`, `src/app/pages/workbench/workbench.component.ts`, `src/app/pages/agent-context/agent-context.component.ts`, `src/app/pages/semantic-search/semantic-search.component.ts`, `src/app/pages/refactoring-lab/refactoring-lab.component.{html,ts}`, `src/app/pages/network-visualizer/network-visualizer.component.ts` |

---

## 3. TDD Test Strategy

1. **`aad-route.service.spec.ts` (New Unit & Router Integration Tests)**:
   - **Standalone mode (root mount)**:
     - Navigating to `/agents` -> `getMountPrefix()` returns `''`, `resolvePath('/agents')` returns `'/agents'`, `resolveCommands(['/agents', 'abc'])` returns `['/agents', 'abc']`, `isAt('/agents')` returns `true`.
   - **Embedded MFE-Shell mode (`/home/aad` mount)**:
     - Configure test router with `{ path: 'home', children: [{ path: 'aad', children: remoteRoutes }] }`.
     - Navigating to `/home/aad/agents` -> `getMountPrefix()` returns `'/home/aad'`, `resolvePath('/agents')` returns `'/home/aad/agents'`, `resolveCommands(['/agents', 'abc'])` returns `['/home/aad/agents', 'abc']`, `isAt('/agents')` returns `true`.
     - Navigating to `/home/aad/home` (double `home` segment edge case) -> `getMountPrefix()` still returns `'/home/aad'`, `resolvePath('/skills')` returns `'/home/aad/skills'`.
     - Calling `aadRoute.navigate(['/skills', 'sk-1'])` from `/home/aad/agents/ag-1` navigates to `/home/aad/skills/sk-1` (never `/skills/sk-1`).
   - **`AadRoutePipe`**:
     - Transforms string and tuple inputs accurately in both standalone and `/home/aad` mounted contexts.
2. **Existing Suite Regression Check**:
   - Run `make aad-fe-test` and confirm 100% of existing Karma/Jasmine frontend tests pass with zero regressions.
