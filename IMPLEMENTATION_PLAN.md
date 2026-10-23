# Native prototype validation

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

## Risks

- Claude authentication is absent at initial inspection; awaiting user setup. Codex is signed in, but an inference round trip is not yet proven.
- Host lacks Rust/Bun/WebKit development packages; use an isolated Docker toolchain for native Linux validation. No Python application backend: Python is only native WebDriver test tooling.
- Linux evidence does not validate macOS/Windows. CLI-native restrictions are not an AgentSpaces OS containment backend. Governance approvals remain explicit records, not a claimed file-security boundary.
- No approved background-supervisor protocol: stop active processes on normal exit; reconcile interrupted records on restart without resuming or claiming survival.

## Status

Linux read-only runtime slice validated: 5 Rust tests and14 native E2E assertions passed, including real Codex read, denied write, cancellation and reopen. Supervisor reviewed raw artifacts and executable hash; see `VALIDATION.md` for scope/limits. The dashboard UI was rejected; the replacement IDE is a proposal only. Latest user direction requires complete screen inventory, dedicated Agent Tree and VS Code-style togglable left destinations, with only GPT-6 Luna implementing. `design/ide-model/SCREEN_MAP.md` is ready for user review before further models or UI implementation.
