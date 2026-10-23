# Prototype validation — shared handoff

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
2. `CODEX_START_HERE.md`, `UX_PRODUCT_SPEC.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `MODULE_DESIGN.md`, `PACT.md`, `CHECKPOINT.md`, `CONVERSATION_RECORD.md` in repository root. Read these directly; historical planning-only passages are superseded by the authorized native prototype scope.
3. `IMPLEMENTATION_PLAN.md` for this slice and `native-prototype/README.md` for the actual implementation contract.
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
