# AgentSpaces — Phase 1 Modular Architecture Proposal

Status: **Proposed for human review; not yet approved for implementation**
Date: 2026-10-22

## Product and deployment invariant
One installed lightweight desktop application. The IDE and embedded Control Plane are logical modules of the same native app, not separately installed products. Untrusted CLIs run in supervised child processes. An optional bundled, on-demand headless supervisor may retain sessions after a full app exit, subject to tested ownership handoff. Closing a window, quitting, and crashing must have explicitly different and tested semantics.

## Candidate technology, not a final stack selection
- Tauri with a native Rust backend and OS WebView is the leading hypothesis. Validate platform compatibility, packaging, memory, startup and accessibility before locking.
- TypeScript UI; lazy-loaded code editor and diff viewer (Monaco is a candidate, not a commitment).
- SQLite for transactional task/session/approval state and event outbox; Git and files remain authoritative for code and working artifacts.
- OS-specific PTY, process containment and isolation behind capability-reporting interfaces.

## Proposed repository layout
```text
agentspaces/
  apps/
    desktop/                 # Single distributable: native shell + lean UI
      src/                   # UI composition, views and state projections only
      src-tauri/             # Shell bootstrapping, commands and packaging only
  crates/                    # Native implementation; names provisional
    app-host/                # App lifecycle, embedded composition root
    domain/                  # IDs, state machines, invariants; no OS or UI deps
    control-plane/           # Tasks, agents, assignments, policies, approvals
    runtime-core/            # CLI-agnostic adapter contracts and capabilities
    runtime-codex/           # Codex integration
    runtime-claude/          # Claude Code integration
    execution/               # Supervisor orchestration, process lifecycle
    workspace/               # Repo registry, task bindings, worktrees
    integration/             # Diffs, review, merge and verification gates
    context/                 # Product/architecture contract selection/compiler
    events/                  # Durable event store, cursors, projections
    storage/                 # SQLite repositories, migrations, transactions
    terminal/                # PTY transport, bounded scrollback and streaming
    platform/                # OS abstraction, resource monitoring, sandboxing
    protocol/                # Typed UI/native and optional supervisor messages
    supervisor/              # Optional on-demand headless executable
  packages/
    ui-components/           # Reusable small presentation components
    ui-models/               # Typed projections, no domain authority
  schemas/                   # Versioned contracts and validation schemas
  tests/
    contract/                # Adapter and IPC conformance tests
    integration/             # Worktree, approval, event recovery tests
    e2e/                     # Desktop and multi-repo user flows
    performance/             # Startup, idle memory, high-output and scale
    security/                # Sandbox bypass and privilege tests
  docs/
    architecture/            # ADRs, module contracts, threat model
    product/                 # Product contract and user journeys
    engineering/             # Platform support and benchmark methodology
  tooling/                   # Build, packaging, developer scripts
```
This is a *logical* source tree. Cargo workspace and TypeScript package granularity may be reduced after profiling; do not create a crate for every tiny concept if that adds needless complexity. `src-tauri` must not become a monolithic business-logic directory.

## Ownership and dependency rules
1. `domain` has no dependency on UI, runtime vendors, OS, database or transport.
2. `control-plane` owns authoritative decisions and task/agent state; calls ports, not vendor implementations.
3. `runtime-*` adapters translate vendor events and capabilities; they never decide protected-file policy or task completion.
4. `workspace` owns task-to-repository bindings and worktree lifecycle; `integration` owns promotion of reviewed changes.
5. `events` and `storage` own durability; UI consumes read models and sends commands, never mutates SQLite directly.
6. `terminal` is high-volume, backpressured and separate from priority approval/control messages.
7. `platform` and `execution` enforce process and sandbox boundaries; prompts are never treated as security controls.
8. `context` compiles version-pinned minimal instruction packages without overriding vendor system prompts or existing repository instructions.
9. No feature imports a concrete runtime adapter except the app composition root; no circular dependencies.
10. Every module has a named owner, API, failure contract and tests. Protected entrypoints and boundary changes require approval.

## Minimal contracts (conceptual, not language signatures)
- `CreateTask(space_id, repository_bindings[], contract_revision)` -> task ID and worktree plan.
- `LaunchAgent(task_id, assignment_id, runtime_id, workspace_scope)` -> persistent agent ID and session ID, or capability/policy rejection.
- `RuntimeCapabilities(runtime_id, version, os)` -> supported structured events, permission response, interruption, resume and session handling; unsupported is explicit.
- `SubmitApproval(request_id, proposal_digest, decision, actor)` -> one-shot decision or stale-request rejection.
- `SubscribeEvents(cursor, filters)` -> snapshot/cursor plus ordered durable events; terminal bytes use separate bounded stream.
- `SubmitChanges(agent_id, repo_binding_id, base_revision, patch)` -> review artifact, never implicit integration.
- `IntegrateReviewedChanges(task_id, review_ids[])` -> per-repository results and task-wide verification record; no false cross-repo atomicity.

## Task workspace invariants
- Global registry assigns canonical repo identity; tasks hold bindings and their own worktrees.
- Agents receive explicit subset scopes for repositories, paths and operations.
- Shared worktree edits are coordinated; conflicting or risky work uses isolated agent worktrees.
- Human unsaved buffers cannot be silently overwritten by filesystem integrations.
- A completed CLI turn does not complete the agent assignment or verify the task.

## Lightweight performance acceptance plan
Measure on representative macOS, Linux and Windows machines with identical scenarios. Set numeric release budgets only after a baseline spike. Record cold/warm launch, idle RSS and CPU, UI input latency, editor activation cost, diff rendering on large changes, 20+ visible agent projections, high-throughput PTY output, and multi-repo file watching. Require bounded queues, virtualization, lazy LSPs and editors, cancellation of obsolete work, and zero mandatory idle background service. Separate app baseline from CLI/LSP/build process memory in reporting.

## First vertical prototype and pass/fail evidence
1. Launch desktop and create a task referencing two local repositories; create distinct task worktrees.
2. Launch one Codex and one Claude Code session through adapters where installed/authenticated; demonstrate capability detection and truthful fallback if a feature is unsupported.
3. Stream terminal output while showing a high-priority approval request without starvation; reject stale approval digests.
4. Close and reopen window; restore task, sessions and pending decisions from persisted state.
5. Test full app exit with on-demand supervisor handoff; if not feasible, document limitation rather than claim continuity.
6. Produce per-repo diffs and review evidence; no automatic merge, no silent overwrites.
7. Test interruption, process crash, reconnect, log overflow and policy-denied action on all three platforms.
8. Benchmark app memory, startup and responsiveness against recorded baseline.

## Open decisions before implementation
- Select UI/native stack after prototype evidence; native WebView variance and editor compatibility are risks.
- Define exact window close / quit / crash semantics and on-demand supervisor lifetime.
- Select IPC transport and event retention policy; local embedded calls may suffice for ordinary operation, with separate supervisor IPC only when active.
- Validate Codex/Claude supported structured event, permission, session and resume interfaces by version and OS.
- Define minimum sandbox guarantee for each OS and fail-closed behavior when unavailable.
- Approve exact source tree and protected module boundaries before significant code is written.

## Stack baseline and implementation blueprint (2026-10-22)
Human selected **Tauri 2, Rust/Tokio, React/TypeScript and Bun** for the first prototype. Bun is the package manager, script/test tool and *candidate frontend bundler*; Bun.build integration with Monaco workers, CSS, WebView assets and Tauri dev/prod workflows must be proven before calling bundler suitability verified. Vite and Rspack are not the preferred toolchain. Bun is not shipped as a production service. SQLite remains native persistence; Monaco and xterm.js are UI component choices to benchmark.

### Composition and dependency direction
- `apps/desktop/src`: task-first React views, editor/terminal/diff adapters, approval inbox; state projections only. Lazy route/component loading and bounded render buffers.
- `apps/desktop/src-tauri`: Tauri bootstrap, window lifecycle, narrowly typed command/event bridge; no orchestration policy or business logic.
- `crates/app-host`: composition root, singleton embedded control plane, shutdown/handoff coordinator.
- `crates/domain`: identifiers, invariants, agent/session/turn/task states, approval revision checks; no framework dependencies.
- `crates/control-plane`: use cases, policy checks, assignment and delegation, approval workflows. Depends on domain and abstract ports, not vendor adapters.
- `crates/runtime-core` plus `runtime-codex`, `runtime-claude`: capability discovery, lifecycle, typed output, permission bridge, provenance and explicit unsupported features.
- `crates/execution`, `terminal`, `platform`: process/PTY supervision, OS isolation and containment; no UI dependencies.
- `crates/workspace`, `integration`: global repo identities, task-repo bindings and worktrees, diff snapshots, verified integration and multi-repo partial-failure reconciliation.
- `crates/context`: pinned, deduplicated assignment context and vendor-specific instruction packaging, not an attempt to replace vendor system prompts.
- `crates/events`, `storage`: transactional SQLite state and outbox, sequenced replay, retention and cursor recovery; raw high-volume PTY data is bounded separately.
- `crates/supervisor`: optional on-demand headless continuity process packaged in the app; handoff is a protocol, not an uncontrolled detached spawn.

### Internal API sketch (conceptual, not implemented)
- `CreateTask(space_id, title, repo_bindings[]) -> task_id` with each binding resolving canonical `repo_id` and task-owned worktree.
- `StartAgent(task_id, assignment_id, runtime, workspace_scope, expected_policy_revision) -> agent_id/session_id`.
- `SubscribeEvents(after_cursor, filters) -> ordered control events + snapshot/recovery instructions`.
- `RequestApproval(operation_digest, scope, policy_revision, proposal_revision) -> approval_id`; `DecideApproval(approval_id, expected_revision, decision)` rejects stale decisions.
- `InspectChanges(task_id, repo_id, baseline) -> diff snapshot`; `SubmitForReview(agent_id, change_set)` and `IntegrateVerified(change_set, expected_heads)` check revision drift.
- `HandoffSessions(supervisor_identity, expected_session_generations) -> acknowledged ownership transfer` before app exit.

### First vertical slice and acceptance gates
1. Bun produces Tauri-consumable dev and production assets with React/TS, Monaco workers and xterm.js; verify across macOS/Linux/Windows.
2. One space, one task, two registered repositories, two task worktrees, Codex and Claude adapters with real capability discovery; no fabricated structured approval support.
3. Live agent status and separate terminal stream; approval request with exact scope/revision; denied and stale approvals never execute.
4. UI close/reopen with durable event replay; full quit with active sessions requires tested supervisor handoff or an explicit stop/warn choice; crash reconciliation is distinct.
5. Agent changes remain reviewable and cannot silently overwrite human edits; test partial multi-repo integration failures.
6. Measure cold start, idle and active memory, interaction latency, log throughput, and CPU across target platforms; numeric targets set after baseline measurements.
7. Sandbox limitations must be visible and mandatory protections fail closed; CLI adapter behavior and vendor prompt overhead are recorded as test evidence.

### Unresolved before production implementation
Actual vendor CLI API/approval semantics; cross-platform OS containment and credential/network policy; whether Bun bundler needs fallback for Monaco; background supervisor ownership and packaging; concrete resource budgets; final per-crate granularity. The initial prototype must not be mistaken for a secure production release.
