# Codex — Start Here

You are continuing the AgentSpaces project. Read in order: `UX_PRODUCT_SPEC.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `MODULE_DESIGN.md`, `PACT.md`, `CHECKPOINT.md`, `CONVERSATION_RECORD.md`, then inspect `native-prototype/`.

## Non-negotiables
1. Deliver an exceptionally polished, cohesive, keyboard-friendly desktop IDE; prioritize complete user journeys and honest UI states over mock dashboards.
2. Preserve **Space → Task → Repository Workspaces → Agents**; global repo registry is not a space-owned physical repo tree. Multiple repos per task; task-owned worktrees.
3. Use **Tauri 2 + Rust/Tokio + React/TypeScript + Bun**, SQLite. No Python backend, Vite, Electron, VS Code extension, or mandatory separate daemon.
4. Embedded Control Plane, with optional on-demand headless supervisor for sessions continuing after window closure. Do not claim session survival until proven.
5. Integrate real Codex CLI and Claude Code using capability-aware adapters; never fake sessions or security enforcement. If unavailable, show explicit setup state.
6. Human approvals for initial architecture, architectural boundary changes and protected files. Revision-specific approvals. Agents cannot self-verify or silently integrate.
7. Delegation max depth 2; full observability, assignment/context provenance, product intent, PACT, and architecture baselines. Do not try to disable vendor system prompts; use compact context compiler and independent enforcement.
8. Lightweight: lazy editor/terminal/LSP, virtualized trees/logs, bounded streams and caches, no unnecessary always-on processes.

## Immediate engineering task
First audit the existing prototype against the specification and identify compilation failures, broken UX, stubbed CLI execution and missing states. Then implement a cohesive first vertical slice with working end-to-end flows, test it, and report evidence. Keep module boundaries explicit. Before making architectural boundary changes, propose the exact changes for human approval.

## Working protocol
- Create a `IMPLEMENTATION_PLAN.md` with milestones, acceptance criteria, and risk register.
- Provide honest status: implemented / tested / blocked / mock. Never call placeholder approvals or synthetic agent status "working".
- Validate Bun frontend build, Rust `cargo check`, Tauri desktop startup, Git worktree tests, adapter behavior and UI smoke tests on available platform; disclose unavailable toolchains.
- Add UI screenshots for major flows and inspect them visually. Include empty, loading, error, disconnected, pending approval and review states.
- Do not replace agreed stack for convenience.

## Suggested first prompt
"Read CODEX_START_HERE.md and all linked project docs. Audit the native prototype. Produce a short implementation plan and start building the first cohesive, visually excellent Tauri/Bun/Rust vertical slice. Implement real task/repo/worktree flows, honest agent adapter readiness and approval states, and a premium task cockpit. Run all available checks and document limitations. Ask before architectural boundary changes."
