# CLI, terminal and MCP

The executable is a set of small adapters over one `Bernard` handle. Start at [`main.rs`](../../src/agentspaces/main.rs#L10), then follow [`commands.rs`](../../src/agentspaces/commands.rs#L106). The CLI parses arguments, chooses the data workspace, opens Bernard and dispatches; it does not contain the SQL rules.

## CLI dispatch

The global option `--workspace <PATH>` selects the local state root. `agentspaces init` is special: it creates/upgrades the SQLite schema and workspace instructions. Other commands require an initialized root. With no subcommand, an interactive terminal opens only when both stdin and stdout are terminals; otherwise the command prints the text overview.

Current commands are `init`, `space create`, `task create`, `agent inspect`, `approval list`, `approval decide`, `overview [--json]`, and `mcp`. Clap declares their shapes in `commands.rs`; the `match` in `Cli::run` shows each dispatch. Space and Task creation return JSON. JSON output is useful for scripts and does not change the underlying Bernard operation.

## Terminal UI

[`terminal/mod.rs`](../../src/agentspaces/terminal/mod.rs#L164) enables raw mode and the alternate screen, creates the Ratatui terminal, and restores the console through `ScreenGuard` even on normal error/return paths. It polls input with a two-second refresh interval. Up/Down or `j`/`k` moves selection, Enter opens an Agent detail view, A opens Approvals, Esc returns, and Q exits. It re-reads the overview and pending approval count while visible.

`terminal/overview.rs` owns the table/list rendering and the printable overview. At widths under 100 columns it uses multi-line Agent rows; wider terminals use a table. Rows are reordered parent-first using the recorded `parent_agent_id`. “Quiet” means the status says working and the last activity is at least five minutes old; it is a time-based display label, not process-level stuck detection.

`terminal/inspect.rs` prints an Agent/Run detail summary. Transcript capture is currently shown as unavailable. `terminal/approvals.rs` renders pending/recent decisions and calls Bernard after a confirmation step; Esc cancels that confirmation without deciding. The TUI has no chat pane, no session terminal, no Start/Stop action, no diff viewer and no VS Code launch.

## MCP stdio

Native coding clients start `agentspaces --workspace <PATH> mcp` as a subprocess. The process reads JSON-RPC messages from stdin and writes protocol replies to stdout; diagnostics belong on stderr. `mcp/mod.rs` is only the adapter entry point. [`mcp/protocol.rs`](../../src/agentspaces/mcp/protocol.rs#L39) owns bounded frame reading and JSON-RPC lifecycle. It checks initialization before listing/calling tools, validates fields, converts payloads into typed Bernard requests, and converts Bernard errors into structured MCP tool errors.

The current tool list in `tools()` is:

| Tool | Purpose |
| --- | --- |
| `register_agent` | Resolve the supplied Space/Task, create or resume the Agent's Run, and return identity plus file paths. Reuse its registration key only for the same Run retry. |
| `report_activity` | Change a Run's status/activity with its registration key and expected activity version. |
| `request_approval` | Store a scoped approval request with an idempotency key and rationale. |
| `check_approval` | Let the requesting Run read its own approval decision. |

There is no `send_message`, `poll_messages`, `acknowledge_message`, `submit_result`, `record_qa_decision`, or stop tool in the root CLI MCP implementation. No user-to-agent or peer-to-peer chat is routed through Bernard here. Continue human/agent conversation in the native coding client; this MCP tracks only the operations above.

## Identity boundary

In the generic CLI MCP path, the registration key is supplied by the caller and is not provider-attested. Bernard hashes it and binds operations to the Run. This protects against accidental cross-Run reads through the API; it is not a process sandbox. The client must be configured with the same workspace path and required instruction guidance. MCP does not prove that the coding client read PACT or followed its instructions.

For every new or changed tool, follow one wire-to-rule path: `tools()` schema → `call_tool()` parse/dispatch → typed model in `bernard/model.rs` → public Bernard workflow method → store/workspace effect → structured response. Keep the adapter as translation code; put policy and durable state changes in Bernard.

