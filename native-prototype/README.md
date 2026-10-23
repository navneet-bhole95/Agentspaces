# AgentSpaces — native-stack vertical prototype

**Stack:** Tauri 2, Rust, React, TypeScript, Bun. **No Python backend.** The frontend calls Rust commands through Tauri IPC; SQLite and Git operations live in Rust.

## Implemented in source

- Space creation and listing, persistent SQLite state.
- Canonical registration of existing local Git repositories.
- Task creation with one or more repository-specific Git worktrees and branches.
- Task-centered navigation and per-repository Git status / tracked-file diff.
- Persistent agent *planning* records for Codex and Claude.
- Revision-labeled approval request and decision records with durable event history.
- Cohesive IDE shell with repository selection, task navigation, agent overview, changes, approvals, and activity.

## Explicitly NOT implemented

- **Actual Codex/Claude execution:** the `launch_agent` Rust command returns a clear error, deliberately. It must not be represented as functional until a real supervisor, OS sandbox, runtime adapter, native approvals, and session recovery are implemented.
- Enforcement of approval decisions: approvals are records, not security boundaries yet.
- Monaco, xterm.js, background process continuity, LSPs, integration/verification gates, agent delegation, runtime event streaming, architecture/context compilation, installer packaging.
- Git changes made after a task is created are not automatically committed or integrated. Worktree creation can leave an empty directory on failure; worktree cleanup is best effort.

## Run on a machine with prerequisites

Install Rust/Cargo, Bun, platform Tauri 2 system dependencies, and Git. Then:

```bash
bun install
bun run desktop:dev
```

`bun run build:ui` produces static frontend assets; `bun run desktop:build` attempts a desktop build (bundling is disabled in `tauri.conf.json` until icon/packaging configuration is finalized).

The development frontend preview (`bun run dev:ui`) **cannot** execute Tauri commands outside the desktop host. This is intentional; no mock state is shown as real.

## Verification status

This artifact was authored in an environment without Bun, Rust/Cargo, or Tauri system dependencies. **Native compilation and end-to-end runtime tests were not executed.** The code is a starting implementation requiring toolchain validation and iteration, not a claimed production-ready app. The existing Python prototype remains a workflow reference only.

## Important security note

Only open repositories you trust. The app currently invokes the local Git executable on user-specified paths. Do not use it as a sandbox for untrusted agents. No agent CLI processes are launched by this prototype.
