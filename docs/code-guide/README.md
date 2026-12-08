# Read the AgentSpaces code

This guide explains the source that is in the repository today. Start with the Rust terminal program at the repository root. The earlier Tauri experiment is not included in this application tree; historical handoff and validation records are labeled as such.

The planned product is larger than the current CLI. Product and architecture documents describe intended behavior. When they differ from code, the code map below says what actually runs and records the gap instead of treating a proposal as implemented.

## A five-step reading path

1. [Architecture and code map](01-architecture.md): package boundaries, top-level folders and current-versus-historical source.
2. [Bernard and workspace data](02-bernard-and-workspace.md): concepts, SQLite tables, registration and the files the tracker creates.
3. [CLI, terminal and MCP](03-cli-terminal-and-mcp.md): how a command, screen or native client reaches Bernard.
4. [Trace a request and read the tests](04-trace-and-tests.md): one worked registration, useful test cases, and a checklist for following another feature.

Keep [the docs index](../README.md), [CLI architecture proposal](../CLI_ARCHITECTURE.md), and [product spec](../CLI_PRODUCT_SPEC.md) nearby. The architecture is a proposal and the product spec is intended behavior; neither silently overrides the source.

## The short mental model

```mermaid
flowchart LR
  Client[Native coding client] <-->|MCP stdio| Adapter[agentspaces mcp]
  Human[Human] -->|terminal keys / CLI args| UI[agentspaces CLI and TUI]
  Adapter --> Bernard
  UI --> Bernard[Bernard library]
  Bernard --> Workflow[workflow rules]
  Workflow --> Store[SQLite store]
  Workflow --> Files[workspace files]
  Store --> DB[(state.sqlite3)]
```

The terminal and MCP server are separate invocations of the same executable. Both call the same Bernard library and open the same local SQLite database. There is no always-running background service in the root CLI. The native coding client launches the MCP process when it needs the tools; the human launches the terminal separately.

## What the CLI currently does

It creates Spaces and Tasks; registers an Agent and a Run; records caller-reported activity; lets a Run request an approval; lets the local owner decide it in the terminal; and lets that same Run read its decision. The TUI lists tracked records, nests children under parents, and refreshes while open.

In this code, a **Run is a tracker record**, not a process AgentSpaces started. The root CLI does not launch coding clients or stop sessions. Its MCP currently has four tools: `register_agent`, `report_activity`, `request_approval`, and `check_approval`. It has no message inbox/send/poll tool, no `submit_result`, no parent QA decision, no repository or worktree attachment, and no transcript capture. `Quiet` is derived from an old activity timestamp; it does not prove that a process is stuck.

The earlier Tauri experiment had a separate Control Plane and different capabilities, but its source is not included in this tree. Never infer that a feature exists in the CLI just because a historical product document or handoff mentions it.

## Find the code quickly

| If you want to understand… | Start here |
| --- | --- |
| Which command starts | [`src/agentspaces/main.rs`](../../src/agentspaces/main.rs#L1) and [`commands.rs`](../../src/agentspaces/commands.rs#L14) |
| A shared AgentSpaces operation | [`src/bernard/lib.rs`](../../src/bernard/lib.rs#L14), then `src/bernard/workflow/` |
| A SQL statement or row mapping | `src/bernard/store/` and `src/bernard/store/migrations/` |
| An Agent's files | [`registration.rs`](../../src/bernard/workflow/registration.rs#L27), then [`workspace/files.rs`](../../src/bernard/workspace/files.rs#L10) |
| MCP input and tool names | [`src/agentspaces/mcp/protocol.rs`](../../src/agentspaces/mcp/protocol.rs#L39) |
| Terminal screens and keyboard handling | [`src/agentspaces/terminal/mod.rs`](../../src/agentspaces/terminal/mod.rs#L164) |
| An end-to-end invariant | `tests/registration.rs`, `tests/approvals.rs`, or `tests/mcp_stdio.rs` |

