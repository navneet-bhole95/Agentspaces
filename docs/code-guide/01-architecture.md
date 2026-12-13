# Architecture and code map

## The active source tree

The root `Cargo.toml` defines one Rust package with two targets: library `bernard` and executable `agentspaces`. This is deliberate: CLI and MCP are adapters around the same operation library, not separate business-logic copies.

```text
Cargo.toml / Cargo.lock       One Rust package; binary and library targets
src/
  agentspaces/                CLI commands, MCP adapter, terminal UI
  bernard/                    Shared models, workflows, SQL store, workspace files
tests/                        Process-level and workflow integration tests
templates/                    Starter content copied into a new Space or Task
instructions/                 PACT, workflow and role guidance installed into a workspace
skills/                       Optional writing skill distributed with the product
design/terminal/              Terminal interaction guidance and visual references
docs/                         Product intent, design/architecture, validation and handoff notes
artifacts/                    Local screenshots/evidence; private subdirectory is not publishable
target/                       Local Cargo output; build products, not source
```

The package wiring is in [`Cargo.toml`](../../Cargo.toml#L1). Cargo points the library at `src/bernard/lib.rs` and the binary at `src/agentspaces/main.rs`; Rust files are grouped under named directories rather than placed directly in `src/`.

## Dependency direction

```mermaid
flowchart TD
  Cmd[CLI command adapter] --> Bernard[Bernard API]
  Tui[Terminal UI] --> Bernard
  Mcp[MCP JSON-RPC adapter] --> Bernard
  Bernard --> Workflow[workflow modules]
  Workflow --> Model[typed domain models]
  Workflow --> Store[SQLite queries and migrations]
  Workflow --> Workspace[workspace path and file operations]
  Store --> Model
```

The UI and MCP layers translate user/client input and display results. Workflows make the shared decisions. Store modules own SQL and convert rows into typed values. Workspace helpers own safe paths and file creation. The store does not call the terminal or MCP. This keeps the same registration/approval rules regardless of which front end called them.

## What each active area owns

| Folder/file | Responsibility | Read it with |
| --- | --- | --- |
| `src/agentspaces/main.rs` | Parses process args and reports top-level errors | `commands.rs` |
| `src/agentspaces/commands.rs` | Clap command model, default workspace selection and dispatch | `bernard/lib.rs` |
| `src/agentspaces/mcp/` | MCP stdio lifecycle, bounded JSON-RPC frames, schemas and translation to Bernard calls | `bernard/workflow/` |
| `src/agentspaces/terminal/` | Crossterm input, Ratatui rendering, overview/detail and approval screens | `bernard/AgentRow` and `bernard/Approval` |
| `src/bernard/model.rs` | Shared typed request/response records, states and errors | Callers in workflows and adapters |
| `src/bernard/workflow/` | Validation, scope, authorization, idempotency and transaction orchestration | `src/bernard/store/` |
| `src/bernard/store/` | SQLite connection policy, migrations, queries and row conversion | `store/migrations/*.sql` |
| `src/bernard/workspace/` | Local data-root canonicalization and ordinary directory/file operations | Registration and project workflows |
| `tests/` | Integration coverage through the library and built CLI executable | See [trace and tests](04-trace-and-tests.md) |

## The older desktop experiment is not included in this tree

An earlier local Tauri 2 experiment had a different Control Plane and process model. Its source is not part of this current application tree. Older handoff and validation records describe that experiment; treat them as history, not as code you can build from this checkout.

The active product direction is the terminal CLI; root `src/bernard` currently implements a narrower registration/activity/approval slice. Keep future product claims separate from what this tree implements.

## How to read conflicting documentation

- [`docs/CLI_ARCHITECTURE.md`](../CLI_ARCHITECTURE.md) is explicitly a proposal. Its future modules and provider boundaries are not all present in the current tree.
- [`docs/CLI_PRODUCT_SPEC.md`](../CLI_PRODUCT_SPEC.md) describes the intended product, including results/reviews, messaging, repositories and transcript behavior. Check this guide's implemented-feature list before saying any of those flows work.
- The earlier desktop-experiment handoff and supervisor records were removed from the release source and are preserved in git history. Their Control Plane, message polling and stop notes were historical unless current source implements them.
- Root `README.md` and the actual Cargo targets identify the terminal CLI as the active app.

Open product gaps to settle later: which parts of the old Tauri messaging/control-plane model should be carried into Bernard; whether CLI sessions remain entirely provider-owned or any supported client launcher is required; and which data belongs to a Run versus an Agent. This guide records the gap and does not decide those product questions.

