# Prototype validation — shared handoff

> Historical operational record for the earlier Tauri desktop experiment. Its source tree is not included in the current terminal application. Use `docs/code-guide/` for current CLI behavior.

Status: active. This directory is operational context for this development run, not a new architecture baseline or a product implementation of agent memory.

## Human assignment and accepted steering

- Get the actual desktop app running, test it end to end with real coding CLIs, provide screenshots, and keep this prototype on a separate branch.
- User explicitly accepted live **Codex-only** testing. Claude should show its genuine unauthenticated state. Do not set up an alternative local model.
- User requested **GPT-6 Luna only for implementation and testing; root supervises**.
- User requested AgentSpaces-style operational docs for each agent with proper context flow.
- User rejected the dashboard-style UI. Luna produced a code-first IDE visual model; it is ready for human design review, not approved for app integration. The v4 model has ten VS Code-style left-rail destinations, a fixed Space per window, Tasks inside the Space, and one native CLI terminal with an agent selector on the right. The selector is scoped to the active Task. Source Control starts with the active Task and lists its repositories and changes; branch/worktree detail is secondary. The terminal is a static mock with no PTY. Existing dashboard screenshots are runtime evidence, not an accepted product design.
- User clarified the product model: each Space gets a default empty **Pilot Task**; agent creation starts from a known Task. The app-wide embedded Control Plane owns the stable global agent registry and Task/assignment/session state across Spaces. Inter-agent communication is a third logical responsibility, using Control Plane state/events; the proposed v1 routes only parent↔child QA reports, requests, replies and decisions. Siblings do not route directly in v1.
- Branch: `prototype/native-cli-validation`; preserve `main` as the imported handoff.
- Keep Tauri 2 + Rust + React/TypeScript + Bun + SQLite. No Python application backend. Selenium/Python is test tooling only.

## Source-of-truth order

1. Current user instructions and accepted steering above.
2. `docs/CODEX_START_HERE.md`, `docs/UX_PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/MODULE_DESIGN.md`, `docs/PACT.md`, `docs/CHECKPOINT.md`, and `docs/CONVERSATION_RECORD.md`. Read these directly; historical planning-only passages are superseded by the authorized native prototype scope.
3. `docs/IMPLEMENTATION_PLAN.md` for this slice, `docs/VALIDATION.md` for runtime evidence, and `prototype/native-desktop/README.md` for the actual implementation contract.
4. Checked-in source, actual Git/worktree state, native app output, test logs and artifacts. Agent statements are not verification.

Architecture proposals stay proposals. Do not silently change foundational boundaries. This slice runs supervised read-only CLI inspections; no production containment, write execution, native interactive permission mediation, automatic integration, or background survival claims.

## Ownership and context routing

| Role | Model | Owns | Reads / reports |
|---|---|---|---|
| supervisor (`/root`) | parent | shared handoff, supervisor operational records, acceptance, final branch publication | Reviews direct specs, code diffs, test output and screenshots |
| implementation (`/root/luna_implementation`) | GPT-6 Luna | native Rust fixes, implementation operational records | Coordinates source changes/build freeze with tester; reports exact changed behavior and checks |
| e2e (`/root/luna_e2e`) | GPT-6 Luna | native test script, screenshots/evidence, VALIDATION.md, e2e operational records | Reads direct specs; tests actual app/CLI; reports failures to implementer and evidence to supervisor |
| ui-model (`/root/luna_ui_model`) | GPT-6 Luna | design/ide-model/ and ui-model operational records | Produces clearly labeled design mockup screenshots; awaits human approval before app redesign |

Agents may message each other, but material findings and deviations must reach the supervisor. No further subdelegation. Each role maintains ASSIGNMENT, MEMORY, TODO, TRANSCRIPT, CHECKPOINT. Transcripts here are concise operational summaries, not verbatim exports. A child cannot mark its own work accepted.

## Execution context (no secrets)

- Source: `/workspace/agentspaces-dev`.
- Build container: `agentspaces-desktop-test`; runtime container: `agentspaces-runtime`, native display `:99`, tauri-driver `localhost:4444` inside container.
- Rust: CARGO_HOME `/workspace/toolchains/cargo`; RUSTUP_HOME `/workspace/toolchains/rustup`. Bun/Claude binaries: `/workspace/toolchains/node_modules/.bin`; Codex: `/opt/codex/bin`.
- Runtime evidence is under `artifacts/`. Credentials and fixture worktrees/data are under ignored `artifacts/private/`. Never print, read for content, copy into evidence, commit, or transfer credential files.
- User completed a separate Codex device login. It is configured through an isolated ignored CODEX_HOME, not by modifying the platform-injected identity. Provider readiness must still be proven by inference.
- Root's initial real CLI launch and host probe both failed with the platform-injected credentials despite positive local login status. Keep that failure distinct from the later user-authenticated attempt.

## Latest coordination checkpoint

- User explicitly rejected custom chat over coding CLIs and confirmed the right-side native terminal+agent selector. The v4 model contains all ten screens, all ten current screenshots and a navigable gallery. Independent review passed 10/10 routes, 10/10 gallery images, seven interaction groups, and 20/20 route×viewport checks at 1600×1000 and 1280×820. A follow-up Source Control review confirmed Task-first grouping, Task-scoped Changes/Reviews/Integration, accurate repo/branch status, file/diff selection, and collapsed worktree details. The model is awaiting the user's design review; no production native source changed.
- Implementation Luna revised `design/ide-model/AGENT_COLLABORATION.md` to distinguish the Space UI, app-wide embedded Control Plane, and parent-mediated QA/message service. It specifies default Pilot Task creation, Task-bound agent creation, stable global agent identity, durable parent-child messages, an exact-parent `record_qa_decision` event, and a per-runtime MCP bridge candidate. Independent review passed the proposal-level flow. The Control Plane, messaging broker, bridge, scheduler, and true PTY remain unimplemented; actual per-CLI bridge behavior and capability isolation remain feasibility gates. This document is a proposal, not an approved architecture baseline.

## Windows continuation steering (2026-10-31)

- Working checkout: `C:\Users\navne\OneDrive\Desktop\proj\agentspaces`; branch `prototype/native-cli-validation`; observed HEAD `cbd3ed3` (`Simplify task-scoped source control view`). Preserve `main` as the imported handoff.
- Current user steering supersedes the older design-review gate for the minimal prototype slice: backend first, with the minimal UI following later. Prioritize the app-wide Control Plane and parent-child MCP inter-agent messaging. A recipient may cooperatively poll through its authenticated MCP bridge while its CLI session is running; do not inject terminal keystrokes. Child result submission (`submit_result`) is an explicit event and remains separate from the exact assigned parent's QA acceptance/decision. Session stop remains an explicit lifecycle operation.
- The user set simplicity as the priority: keep folder structure and flows easy to review, avoid enterprise ceremony and duplicated code, and define the file/change map before each slice. The latest instruction “for prototype i dont care go forward” authorizes the simple existing-crate map recorded in `docs/IMPLEMENTATION_PLAN.md` for this prototype, with no extra structure approval pause. This is not a production folder-architecture decision.
- A cloud backend transfer patch is expected at `/workspace/agentspaces-prototype-wip.patch`; it is not present in this Windows checkout. Proceed from the published branch. If the patch arrives, compare and reconcile it with local changes without blindly applying it or discarding local work. Its absence does not freeze product-source work.
- Keep the `Tauri 2 + Rust + React/TypeScript + Bun + SQLite` stack and prototype scope. Do not claim the proposed bridge, security boundary, autonomous delivery, or lifecycle behavior works until implemented and tested against the actual CLIs. Root supervises; Luna implements; no subdelegation.

## Current implementation checkpoint (2026-10-31)

- Current working tree implements the small existing-crate map: `control_plane.rs` owns durable assignment/message/result/exact-parent-QA/stop transactions; `mcp.rs` owns the stdio MCP protocol surface; `runtime.rs` launches the scoped bridge, supplies Task/assignment/parent/child context, handles session lifecycle and recovery; `lib.rs` wires Tauri commands and Pilot Task creation. No new daemon/crate/storage service was added.
- The Task view now exposes assignment/delegation, launch and stop controls, human-authored control messages, inbox/result status and clear distinction between report submission and parent QA. Parent QA is an MCP operation. The working user path is: choose Pilot Task → add parent and optional child → select Task repo and launch → optionally send a human control message → child explicitly submits result through MCP → exact parent records QA through MCP → inspect status and stop session/assignment as needed.
- Agent CLI prompt includes its Task ID, own assignment, direct parent and direct children, plus instructions to poll the nonblocking inbox at startup/cooperative safe boundaries/before finish, acknowledge delivered items, and call `submit_result` explicitly. Capability secrets stay out of prompt, persisted CLI args/config values and SQLite; the app passes a raw session token through environment and stores its hash. This is application-level capability scoping, not same-user process containment.
- Sessions use the real CLI process with captured stdout/stderr; there is no PTY/interactive terminal. Polling is cooperative/nonblocking, not continuous push or terminal keystroke injection. A session exit does not create a result, QA acceptance or Task completion. Startup/terminal recovery requeues unresolved deliveries and permits explicit relaunch unless the assignment was stopped.
- Windows deterministic verification: Rust `cargo fmt --all -- --check` passed; final locked suite passed 21/21 (`artifacts/windows-implementation-cargo-test.log`), independently root's 21/21 run is `artifacts/windows-supervisor-cargo-test.log`; frontend check/build passed; root's separate real Codex provider auth probe passed. E2E is rebuilding the release binary with final frontend assets, then will verify app startup, app-configured real Codex MCP interaction and screenshots. Actual app/MCP proof and final acceptance remain pending; report Claude as unavailable/unauthenticated if still so, without substituting another model.
- The expected cloud patch `/workspace/agentspaces-prototype-wip.patch` remains absent locally. Treat it as compare-later risk; continue preserving this working implementation and do not block on or blindly apply it.
