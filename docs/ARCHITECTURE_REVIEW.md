# Architecture review: native multi-session Control Plane prototype

> Historical review of the Tauri desktop experiment. Source paths described below are not present in the current application tree; see `docs/code-guide/` for the active Rust terminal CLI.

**Status:** independent review and implementation recommendation; not an approved architecture baseline.  
**Scope:** documentation/design review and the smallest useful native prototype for global agent tracking and parent/child message routing. The source audit below describes baseline commit `cbd3ed3`, before this implementation slice.  
**Evidence date:** 2026-10-31. The Linux runtime evidence in `VALIDATION.md` is historical and does not validate this Windows checkout or proposed messaging behavior.

## Executive assessment

The direction can fit the existing product: one Tauri desktop process with an embedded Control Plane, SQLite persistence, Rust-owned state transitions, and React as a projection. Keep the Control Plane and messaging as logical responsibilities inside the existing Tauri crate. Do not add a daemon, service process, or one-crate-per-domain structure for this slice. Before each product or engineering slice, state its actual file changes and complete user flow; the minimal shape for this authorized slice is listed below.

At baseline `cbd3ed3`, the app was a read-only task/worktree/CLI-session prototype without assignments, parent links, durable messages, an MCP polling bridge, or report/QA records. Those statements are historical baseline findings, not the current checkout status. The minimal implementation and evidence available at this review update are summarized below; live native interaction and real CLI bridge interoperability still require E2E verification.

The reviewed prototype slice puts durable state and honest message routing first: it persists assignment hierarchy and messages, exposes narrow authenticated operations, and lets each running agent poll at cooperative safe boundaries. A queued message can be consumed when its active recipient next polls; it need not wait for process exit. The prototype does not interrupt a CLI run or inject terminal input. Result submission, parent QA acceptance, Task acceptance, policy approval, and integration remain separate records and transitions.

## Source review and authority

Reviewed project guidance: `docs/CODEX_START_HERE.md`, `UX_PRODUCT_SPEC.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `MODULE_DESIGN.md`, `PACT.md`, `CHECKPOINT.md`, `CONVERSATION_RECORD.md`, `IMPLEMENTATION_PLAN.md`, and `VALIDATION.md`; the root and prototype/native-desktop READMEs; `design/ide-model/AGENT_COLLABORATION.md`, `SCREEN_MAP.md`, `REVISED_LAYOUT_PROPOSAL.md`, model README, and review notes; handoff, context manifest, and supervisor/implementation/E2E/UI-model run records. Source files reviewed include `src-tauri/src/lib.rs`, `runtime.rs`, `src/api.ts`, and `src/main.tsx`.

Authority is current user steering and the shared handoff, followed by the accepted product/stack constraints, then implementation evidence. Historical planning status and proposals are not approvals. `AGENT_COLLABORATION.md` is a proposal, not a validated MCP contract. `VALIDATION.md` supports only its stated Linux read-only scenario. The cloud patch `/workspace/agentspaces-prototype-wip.patch` is not present locally, so this review does not infer or review its contents.

## Pre-slice source review (baseline `cbd3ed3`)

The Tauri composition root and most application behavior are in `prototype/native-desktop/src-tauri/src/lib.rs`. That file owns SQLite initialization/schema, Space/repository/task/worktree/agent/approval/event operations and Tauri command registration. `runtime.rs` owns CLI capability probes, read-only Codex/Claude arguments, bounded output capture, process lifecycle, persisted session state and cancellation. The React app calls those commands through `src/api.ts`; UI state and screen composition sit in `src/main.tsx`.

This is a reasonable prototype host but not yet the modularity blueprint in `MODULE_DESIGN.md`. One `Mutex<rusqlite::Connection>` and synchronous DB/Git work sit behind UI commands, and the command/API layer is the practical domain boundary. A small next extraction could add `control_plane.rs` for use cases/invariants and `mcp.rs` for bridge operations, keeping process/session adapters in the existing `runtime.rs`. Keep Tauri wiring as composition and typed command adapters. This is an implementation proposal within the existing crate, not a settled module contract; keep storage helpers scoped unless concrete needs justify more structure. Do not add separate crates or processes for this slice.

At that baseline, implemented behavior included global canonical repository rows; Spaces, Tasks, task-owned multi-repository worktrees; task-scoped agent rows; read-only CLI sessions; stop/cancel; revision-bound human approval records; capped event/output history; restart marks active sessions interrupted; native UI persistence. The historical Linux evidence reports 5 Rust tests and 14 E2E assertions, including a live Codex read-only CLI operation and denied write. It does not prove Windows behavior, production containment, human approval enforcement at execution time, or collaboration.

## Current implementation snapshot

The authorized prototype has since added the collaboration path within the existing Tauri crate and a small Task-scoped UI. `lib.rs` wires Tauri commands and initialization; `control_plane.rs` owns durable assignments, messages, submitted results, QA decisions, and capability validation; `mcp.rs` provides bounded stdio JSON-RPC tool ingress; `runtime.rs` owns process/session lifecycle. The React surface is limited to `api.ts`, `main.tsx`, and `style.css` for roster/delegation, launch/select/stop, human-authored messages, and result/QA status. MCP bearer capabilities stay out of the frontend.

At this update, 21 deterministic Rust tests pass, frontend typecheck/build pass, and provider probe succeeds. Native end-to-end interaction and interoperability with an actual CLI MCP client remain pending E2E; passing local tests do not establish those capabilities.

## Reconciled architecture and contradictions

| Topic | Older text / mismatch | Current reconciliation |
|---|---|---|
| Process topology | `ARCHITECTURE.md` and early decisions describe an independently installed/always-on daemon; later D-028 and architecture sections specify an embedded Control Plane in the single desktop app. `CHECKPOINT.md` retains older statements such as “independent local daemon.” | Use the embedded Control Plane in the Tauri process by default. Optional headless supervisor is only a future, conditional proposal; no background survival claim. Update stale checkpoint language in a later docs cleanup. |
| Implementation state | Several planning passages say “no application code”; the baseline native prototype and validation described a tested Linux read-only slice. | Planning text and the source audit at `cbd3ed3` are historical. The current implementation snapshot above describes the collaboration additions and limits. Neither implies production containment or validated real-client MCP interoperability. |
| Stack | Earlier architecture/module text calls Tauri a candidate or stack unselected; D-030, start-here, and current source choose Tauri 2/Rust/Tokio/React/TypeScript/Bun/SQLite. | Stack is selected; specific packaging, Bun bundling details, OS containment, and platform support remain evidence gates. |
| UI | `UX_PRODUCT_SPEC.md` retains global dashboard navigation and bottom terminal; later user steering specifies one fixed-Space window, Task context, VS Code-style destinations and right native terminal/agent selector, without custom chat. Current native UI remains dashboard-like. | Current user authorization covers a minimal functional UI after the backend path. The static model can inform implementation but does not gate this slice; keep any deviations from the requested product model visible and capture actual native screenshots. |
| Agent identity/assignments | Current DB agent rows have a task_id but no stable cross-Space model details, explicit assignment revision/scope, parent/depth, or global index API. | Keep stable AgentSpaces `agent_id` distinct from session/process/turn. Add explicit task assignment and hierarchy before collaboration delivery. |
| Messaging | At baseline `cbd3ed3`, the design proposal described durable task messages, MCP bridge and next-invocation scheduling, but no such code existed. | The current prototype adds durable messages and scoped MCP tools. Do not represent human-authored UI messages as agent-authored or claim real CLI interoperability until each CLI/version is proven. |
| Acceptance states | Older docs sometimes conflate approval and task completion; latest proposal separates message completion, parent QA decision, Task acceptance, protected-edit approval and integration. | Model each separately. Parent `record_qa_decision` is scoped to exact child assignment + exact submitted report/revision; it cannot accept Task, authorize writes or integrate code. |
| Pilot Task | Latest accepted product direction requires a default empty Pilot Task per Space; current `create_space` only inserts a Space. | Add creation of Space + Pilot Task + default pointer in one transaction. Pilot Task has no repository by default; agent creation still requires explicit Task assignment. |
| Windows | Docs describe first-class macOS/Linux/Windows requirement; README says Windows process termination is unvalidated, and local handoff notes missing Windows toolchain. | Windows remains a requirement, not a validated capability. Current Linux evidence must not be generalized. |

## Minimal code shape and user journey

For this authorized prototype slice, the working file shape and flow are:

```text
prototype/native-desktop/src-tauri/src/
  lib.rs             # Tauri composition and command wiring
  control_plane.rs   # durable identities, assignments, messages, results, QA and stop rules
  mcp.rs             # scoped MCP ingress; delegates to Control Plane
  runtime.rs         # existing CLI launch, session lifecycle and cancellation
prototype/native-desktop/src/
  api.ts             # typed Tauri calls
  main.tsx           # minimal launch/select/message/status/stop UI for this slice
```

This is the authorized, minimal prototype shape and now-current file map, with behavior limits stated above. The separately referenced transfer patch was unavailable for this review; compare/reconcile it if it becomes available, without treating it as a blocker. Keep persistence and transactions inside the Control Plane; do not introduce another storage module, crate, daemon, scheduler, or generic layer without a concrete need. The Control Plane owns authoritative state and validates direct parent-child routing, Task membership, bounded delegation and stop/revocation. MCP is a transport adapter. Runtime owns process/session lifecycle. UI issues commands and renders state; it cannot assert delivery, result acceptance, or policy approval.

The authorized minimal user journey is:

1. Create a Space with its default empty Pilot Task, choose that Task, and attach an explicit repository scope.
2. Create two agent sessions under that Task and see which session is active, running, stopped, or awaiting a safe poll.
3. Send a parent-to-child or child-to-parent message. The recipient polls its scoped inbox at the next cooperative safe boundary while running; no process-exit wait, interruption, or terminal injection. If a CLI cannot use the scoped MCP bridge, show the message as unavailable/queued for a supported boundary rather than claiming delivery.
4. Child explicitly submits a result. Parent reviews that submission and separately records the exact-parent QA decision (`accepted`, `changes_requested`, or `blocked`). Neither transition accepts the Task or integrates code.
5. User stops a session; revoke its bridge capability and request runtime cancellation, then display observed stopped/failed/unknown state.

Use only the state and transaction fields needed to enforce these invariants in the concrete implementation. Do not settle a broad schema in this review. Message/result/QA state changes and their durable events should be committed together. Validate MCP support with the actual CLI/version before claiming agent-originated delivery; a local test adapter alone is not proof of CLI interoperability. A launch token is not an OS sandbox.

The user authorized these minimal session controls. The full ten-destination IDE redesign remains a separate design decision; this slice does not depend on it. Do not add automatic relaunch, background survival, autonomous writes, protected-edit mediation, Task integration, sibling/cross-Task routing, or production sandbox claims here.

## Baseline review findings and current disposition

- **P1 — Assignment authority missing at baseline:** Addressed in the current Control Plane slice; independent native/runtime race verification remains pending.
- **P1 — Space creation misses Pilot Task at baseline:** This remains a separate product-flow question; do not imply this collaboration slice has implemented automatic Pilot Task creation unless confirmed in source.
- **P1 — Result and QA lifecycle absent at baseline:** Addressed by distinct result submission and exact-parent QA operations in the current Control Plane/MCP path; native E2E remains pending.
- **P1 — No revocation boundary at baseline:** Capability revocation is implemented in the current Control Plane; cancellation/exit race behavior remains pending runtime/E2E verification.
- **Implemented check / future gap:** `runtime.rs`'s launch query joins the agent's Task to its workspaces and requires the requested `repo_id`, so it already rejects a repository outside that Task. The future assignment model still needs to constrain a child to its assigned repository/path subset rather than every repository attached to the Task; validate that narrower assignment scope when assignments are added.
- **P2 — Prototype persistence concerns:** The baseline shared SQLite mutex and Tauri functions mixed DB, Git and orchestration logic. The new Control Plane/MCP/runtime split is a small in-crate extraction; keep further storage/module separation contingent on concrete needs. Keep Git calls outside long DB transactions where feasible and reconcile failures explicitly.
- **P2 — UI/design mismatch:** Native app does not implement the right-side native terminal/selector. The user authorized minimal launch/select/message/stop controls after backend work; no false interactive-terminal claim. Keep progress moving without seeking another design approval for this scope.
- **P2 — Platform evidence:** Windows is unvalidated. E2E owns toolchain discovery/setup and Windows baseline checks; Linux evidence cannot close this gap.

## Documentation reading coverage

Read the canonical product, architecture, decisions, module, PACT, checkpoint, conversation, implementation and validation docs; root/native README; model design/review docs; shared handoff/context manifest; and all role operational records under `docs/agent-runs/prototype-native-validation/`. Reviewed direct native source boundaries named above. The in-flight docs relocation was visible during review (old root paths deleted, `docs/` copies untracked at time of inspection); conclusions refer to their current `docs/` paths. The separately referenced cloud transfer patch was unavailable and not reviewed; its later comparison is reconciliation work, not a prerequisite to the authorized prototype.
