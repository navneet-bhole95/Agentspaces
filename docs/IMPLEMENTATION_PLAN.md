# Native prototype validation

> Historical plan for the Tauri desktop experiment. Its source tree is not part of the current terminal application; the active CLI plan is `docs/CLI_IMPLEMENTATION_PLAN.md`.

Scope: user-authorized prototype work on `prototype/native-cli-validation`; retain Tauri 2, Rust, React/TypeScript, Bun and SQLite. No change to canonical architecture baselines or production sandbox claims.

## Audit

- Original frontend build fails: `GitDiff` is not exported by the pinned Lucide version.
- `launch_agent` always returns an error; agents are only planning records.
- Native prompt dialogs prevent cohesive forms; stale asynchronous responses can mix task/space state.
- Worktree creation can leak earlier worktrees when a later repository lookup fails.
- Approval decisions do not submit an expected revision; records do not enforce CLI operations.
- No compilation, native startup or real CLI evidence accompanied the handoff.

## Milestones and acceptance

1. Build and run the actual Linux Tauri app using Bun-built static assets. Keep dependency lockfiles. Capture actual native-window screenshots.
2. Validate space/repository/task forms, canonical repository deduplication, two-repository worktrees, rollback and persisted reopening. Fix failures inside the existing prototype.
3. Extend the existing runtime boundary with capability discovery, supervised read-only CLI sessions, bounded captured output, cancellation, durable terminal states and recovery. Codex uses native read-only sandbox; Claude uses restricted read-only tools with no permission bypass. Unsupported CLI versions fail closed. This slice does not enable autonomous writes, merge, background continuation or native permission mediation.
4. Exercise real installed Codex and Claude binaries. Report authentication/provider failures as blocked, separately from deterministic supervisor tests; never substitute synthetic responses for live evidence.
5. Test revision-bound approval records, clean/error/empty/session states and multi-repository changes. Capture screenshots and write reproducible evidence, limitations and platform scope.

## Original Linux validation risks (historical)

- Claude authentication is absent at initial inspection; awaiting user setup. Codex is signed in, but an inference round trip is not yet proven.
- Host lacks Rust/Bun/WebKit development packages; use an isolated Docker toolchain for native Linux validation. No Python application backend: Python is only native WebDriver test tooling.
- Linux evidence does not validate macOS/Windows. CLI-native restrictions are not an AgentSpaces OS containment backend. Governance approvals remain explicit records, not a claimed file-security boundary.
- No approved background-supervisor protocol: stop active processes on normal exit; reconcile interrupted records on restart without resuming or claiming survival.

## Status

Linux read-only runtime slice validated: 5 Rust tests and 14 native E2E assertions passed, including real Codex read, denied write, cancellation and reopen. Supervisor reviewed raw artifacts and executable hash; see [`VALIDATION.md`](VALIDATION.md) for scope/limits. Current user steering authorizes a backend-first minimal collaboration slice followed by its minimal functional UI; earlier design-model review status is not an additional approval gate. The [`SCREEN_MAP.md`](../design/ide-model/SCREEN_MAP.md) remains a design reference.

## Current Windows continuation: Control Plane and MCP messaging

**Status:** documentation and architecture review complete; implementation proceeds from the published branch. The expected cloud patch is absent and is a compare-later risk, not a blocker. If it arrives, inspect and reconcile it with local work; do not apply it blindly or discard current changes. Current user steering authorizes this backend-first slice and a minimal functional UI after it. Do not introduce another design approval gate. Root supervises; GPT-6 Luna implements; no subdelegation.

### 0. Reconcile the transfer patch

- The expected `/workspace/agentspaces-prototype-wip.patch` is not present in the Windows checkout as of 2026-10-31; proceed from the published branch.
- If the patch arrives, inspect it and any untracked files it omits, compare with local changes, preserve distinct work, and reconcile conflicts with the supervisor. Do not wait for it or apply it blindly.
- Keep the existing Tauri 2 + Rust + React/TypeScript + Bun + SQLite stack and the current crate boundaries. The small `control_plane.rs` and `mcp.rs` extractions in [`ARCHITECTURE_REVIEW.md`](ARCHITECTURE_REVIEW.md) are an implementation proposal; no extra daemon or crate is part of this slice.
- Preserve local work while the patch is absent; patch reconciliation is a follow-up, not a source-edit freeze.

### Prototype structure and change map (accepted for this slice)

The user prioritizes simplicity and has authorized proceeding with this prototype structure. This is the concrete working map for the current slice, not a production architecture baseline. Finalize each next slice's user flow, responsibilities and file map before editing; use the simplest fit in the existing tree. Do not add a new crate, daemon, duplicated service, storage layer, or folder structure preemptively. There is no separate structure-approval pause for this authorized prototype work.

| Existing/new file | One responsibility in this slice | Scope |
|---|---|---|
| `prototype/native-desktop/src-tauri/src/lib.rs` | Keep the Tauri composition root: app state/bootstrap, command registration and thin UI command adapters. Leave unrelated Space/repo/task/worktree flows in place. | Small edits only where wiring is needed. |
| `prototype/native-desktop/src-tauri/src/control_plane.rs` | New focused module for assignment/message/result/QA use cases, validation and atomic SQLite state+event transitions. | One source of authority; no duplicated broker or separate persistence service. |
| `prototype/native-desktop/src-tauri/src/mcp.rs` | New focused MCP protocol adapter for scoped ingress, identity/capability binding and dispatch into Control Plane methods. | Transport only; no independent business rules or durable state. |
| `prototype/native-desktop/src-tauri/src/runtime.rs` | Existing runtime/process adapter; connect the launched CLI to its scoped MCP bridge, support cooperative running-session polls, and enforce stop/revocation at supported safe boundaries. | Keep process/session lifecycle here; do not inject terminal keystrokes. |
| `prototype/native-desktop/src-tauri/src/main.rs` | Existing executable entry point. | No change expected. |
| `prototype/native-desktop/src/api.ts`, `src/main.tsx` (and existing `src/style.css` only if needed) | Later minimal UI commands and views for assignments, session selection/stop, messages, result submission and exact-parent QA. | UI follows backend; reuse existing app shell and styling. No custom coding-CLI chat wrapper. |
| Existing Rust unit-test modules and `prototype/native-desktop/tests/` | Validate invariants in the owning module and real native/CLI journeys in the existing E2E area. | Prefer colocated tests first; create no new test tree without a concrete need. |

Slice flow: proceed from the published branch → establish/record the Windows baseline as available → implement backend records and invariants → prove live MCP polling/result/QA/stop with available real CLIs → add the minimal UI → capture and inspect native screenshots. If the transfer patch arrives and reveals overlapping work, compare and reconcile while preserving local changes; do not duplicate functionality.

### 1. Establish the Windows baseline

E2E owns Windows toolchain discovery/setup and the baseline run. Use the actual Windows checkout and record tool versions, command lines, pass/fail output, startup result, and screenshots. Do not infer Windows support from Linux evidence.

- Frontend: `bun install --frozen-lockfile`, `bun run check`, and `bun run build:ui` from `prototype/native-desktop/`.
- Rust: `cargo fmt --all -- --check`, `cargo test`, and `cargo check` from `prototype/native-desktop/src-tauri/`.
- Native shell: start the actual Tauri app and capture a baseline screenshot; note any platform prerequisite or runtime failure.
- If a check cannot run because the toolchain is unavailable, record it as blocked with the missing component. Toolchain installation and E2E fixtures remain E2E-owned; implementation does not provision the test host.

### 2. Implement Control Plane state and parent-child routing

- Add stable global agent identity plus Task-scoped, revisioned assignments with direct parent links, explicit scope, and the existing maximum delegation depth of two.
- Persist durable typed messages, delivery/acknowledgement state, child result submissions, exact-parent QA decisions, stop/revocation state, and sequenced audit events. Keep actor, Task, assignment, session, turn, report and revision provenance explicit.
- Validate same-Task assignment membership, direct parent-child routing, depth/cycles, idempotency, stale revisions, and stop state at the Control Plane boundary. No sibling or cross-Task message route in v1.
- Commit each authoritative state transition and its event atomically. Message completion, `submit_result`, parent QA acceptance, Task acceptance, protected approval, and integration are separate records and transitions.
- The child explicitly calls `submit_result`; only its exact assigned parent may record a QA decision for that report/revision. A result submission never implies QA acceptance or Task completion.
- Keep Stop as an explicit, audited session/assignment lifecycle action. Stop/revocation prevents future polls and bridge actions and is enforced at the runtime boundary; do not claim an already-running vendor operation can be preempted unless verified.

### 3. Prove the MCP bridge against real CLIs

- Expose only narrow, authenticated operations through the runtime-scoped MCP bridge. Derive actor identity and authority from the active assignment/session capability, not caller-supplied agent IDs. Keep the bridge as transport only; Control Plane owns validation and state.
- A running recipient may cooperatively poll during its invocation and receive queued parent messages at safe tool/turn boundaries. Do not inject keystrokes, scrape terminal text to infer messages, or claim continuous interrupt delivery.
- Verify message send, poll, claim/acknowledge, child `submit_result`, exact-parent QA accept/changes-requested/blocked, stale-report rejection, unauthorized-parent rejection, idempotent retry, and stop/revocation behavior.
- Prove the configured bridge with real Codex CLI and Claude Code invocations individually when each runtime is available. Record runtime/version, supported MCP mode, actual tool call evidence, and unavailable/authentication outcomes separately. A mock MCP call is not real-CLI proof.
- Do not claim capability secrecy or hostile-process isolation solely from tool scoping. Report what the vendor process can access and the concrete enforcement boundary.

### 4. Add the minimal UI and native evidence

- After backend contracts work, add only the native controls needed to create/select assignments, start and stop sessions, inspect Task-scoped messages/status, submit or view results, and let the exact parent record QA. Show human-authored messages distinctly from MCP-authored agent messages.
- Keep the requested fixed-Space/Task context and right-side native CLI selector direction. Do not implement a custom chat wrapper or imply a PTY exists unless one is implemented.
- E2E captures and inspects screenshots of the actual native app for empty/setup, active polling, queued message, result pending QA, QA decision, stopped session, and error/unsupported MCP states. Include the baseline screenshot and publish exact evidence paths.

### Acceptance and current blockers

The slice is complete when the Windows baseline is recorded as available, durable Control Plane transitions and actor checks pass, running recipients can cooperatively poll through a real supported MCP integration, result submission remains distinct from exact-parent QA, stop is evidenced, and the minimal native UI screenshots match the implemented state. If the cloud patch arrives, reconcile overlapping work without losing local changes. No automatic integration, autonomous file-write authority, background survival, or production sandbox claim is included.

Current engineering risks: the transfer patch is absent locally and may contain overlapping edits; real Codex/Claude MCP behavior has not been demonstrated for this app. E2E owns Windows toolchain setup and baseline evidence. These are tracked implementation/evidence risks, not blockers to authorized coding or user-approval requests.

### Current Windows implementation status (2026-10-31)

The Rust backend slice is implemented in the existing Tauri crate. `control_plane.rs` owns durable Task assignments, parent-child messaging, nonblocking cooperative inbox polling/acknowledgement, child result submission, exact-parent revision-bound QA, stop/revocation and recovery. `mcp.rs` owns the stdio MCP protocol surface. `runtime.rs` binds each CLI process to a session capability, starts the same executable as a scoped bridge, injects assignment context without the capability, and records/reconciles session lifecycle. `lib.rs` wires the Tauri commands and atomically creates a default empty Pilot Task with each new Space. The existing UI now exposes assignment/delegation, session controls, human control messages, and message/result status; parent QA remains an MCP operation.

Verification completed so far: the full Windows locked Rust suite passed 21/21 tests both before and after formatting; raw final implementation output is `artifacts/windows-implementation-cargo-test.log`, and root's independent output is `artifacts/windows-supervisor-cargo-test.log`. `cargo fmt --all -- --check` passed; frontend check/build passed; a separate real Codex provider-auth probe passed. These results do not prove the built app launches or that an app-launched Codex session makes a real MCP call. E2E owns rebuilding the release app with the final frontend, actual app launch, configured Codex MCP flow and screenshots; acceptance remains pending that evidence. The existing native frontend uses captured CLI output, not a PTY or interactive terminal. A running recipient sees control messages only when it cooperatively calls nonblocking `poll_messages` at safe tool/turn boundaries.

The simplest user journey for this slice is: choose a Space's Pilot Task, add a parent agent and optional direct child, select a Task repository and launch the read-only CLI, send an optional human control message, let the child explicitly submit its result through MCP, let its exact parent record QA through MCP, and stop the session or assignment from the Task view. Session exit, report submission, QA acceptance, and Task completion stay distinct. The cloud transfer patch remains compare-later; its absence does not block this prototype work.
