# Prototype validation — shared handoff

Status: active. This directory is operational context for this development run, not a new architecture baseline or a product implementation of agent memory.

## Human assignment and accepted steering

- Get the actual desktop app running, test it end to end with real coding CLIs, provide screenshots, and keep this prototype on a separate branch.
- User explicitly accepted live **Codex-only** testing. Claude should show its genuine unauthenticated state. Do not set up an alternative local model.
- User requested **GPT-6 Luna only for implementation and testing; root supervises**.
- User requested AgentSpaces-style operational docs for each agent with proper context flow.
- User rejected the dashboard-style UI. Luna produced two code-first IDE visual models; these are not yet approved. Latest steering: first inventory **all screens**, include a dedicated **Agent Tree** page, and make destinations accessible/togglable from a VS Code-style left sidebar. User has now authorized Luna to create model screens for all10 mapped destinations. Backend-connected app redesign still requires model review. Existing dashboard screenshots are runtime evidence, not an accepted product design.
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

- All10 model screens completed by GPT-6 Luna under `design/ide-model/`, with togglable left navigation, Agent Tree hierarchy/filter/inspector interactions, gallery, screenshots and portable review ZIP.
- E2E Luna independently tested actual HTTP-served HTML/assets/gallery, all10 routes,20 route×viewport combinations at1600×1000 and1280×820, context preservation, editor-tab selection, Agent Tree collapse/filter/selection and Verification feedback. No material defects; some9px status labels remain a minor visual note.
- Supervisor inspected Explorer, Agent Tree, Inbox and Settings captures, reviewed test evidence, checked JS syntax/diff hygiene and confirmed archive source matches the delivered files. This accepts the bounded model deliverable for user review, not the design on the user's behalf.
- User design approval and production UI/backend integration remain pending. Runtime14/14 proof remains separate. No production source changed in this stage.
