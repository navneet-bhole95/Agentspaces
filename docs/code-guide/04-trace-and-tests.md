# Trace a request and read the tests

## Worked example: an Agent registers

Assume the workspace is initialized and contains Space `support` and Task `triage`.

```text
agentspaces --workspace <data-root> overview
agentspaces --workspace <data-root> agent inspect <agent-id>
```

The human commands go through `main.rs` → `Cli::run()` in `commands.rs` → `Bernard::overview()` or `Bernard::inspect_agent()`. Those methods call `store::overview`; that query joins the current Run to its Agent, Task and Space. The terminal formats the resulting `AgentRow`; it does not issue its own SQL.

For an Agent being started in Codex, Claude Code or OpenCode, that native client starts the MCP subprocess and calls `register_agent` with the Space, Task, activity and a random registration key. Follow this call:

```text
MCP JSON-RPC frame
  → protocol::handle_json / call_tool
  → serde_json → RegisterAgent
  → Bernard::register_agent
  → validate + resolve + short SQLite transaction
  → create/verify workspace directories and empty Agent files
  → publish ready Run
  → MCP structured response containing IDs and file paths
```

The key should be generated and managed by the client integration and must not be written into Assignment/TODO/Memory or printed in logs. The request returns stable Agent ID plus Run ID; the current Run owns the activity version. On a retry after a lost response, use the same key and same registration intent. A child sends its parent's Agent ID; the workflow checks that the parent is ready and belongs to the same Task, but records that lineage as caller-reported.

After registration, Bernard has created the three Agent files as empty files. The Agent is responsible for reading the instruction files and filling its own Assignment, TODO and Memory. The implementation does not inspect file contents to enforce that step.

## How to follow a different operation

1. Find the user-facing entry point: command enum/dispatch, `tools()`/`call_tool()`, or a terminal key handler.
2. Find the typed request/response in `src/bernard/model.rs`.
3. Find the `Bernard` method in `src/bernard/workflow/`; read validation and authorization before the SQL.
4. Follow the called `store/` function into its SQL and row mapper, or follow the `workspace/` helper for filesystem effects.
5. Read the matching test for the caller-visible rule and failure case. Check whether it is a unit test, a local integration test, or a real-client smoke test.

This path lets you answer: who owns the rule, which rows/files change, what credential scopes the request, what happens on retry/conflict, and which test proves that behavior.

## Test map

| File | Main questions it tests |
| --- | --- |
| `tests/registration.rs` | Explicit initialization, repeat registration, empty file scaffolding and preservation, child parent/Task constraints, interrupted provisioning retry, concurrent retries, resume authority, activity version conflicts and symlink rejection. |
| `tests/approvals.rs` | Idempotent request, requester-only read-back, owner decision, one-winner concurrent decisions and schema upgrade preserving Runs. |
| `tests/mcp_stdio.rs` | Starts the built CLI process, performs MCP initialize/list/call, verifies parent-child registration, foreign Task rejection, malformed/oversized input, activity authorization/versioning and approval round-trip. |
| Inline `#[cfg(test)]` modules | Small local properties such as screen layout/keyboard confirmation and protocol parsing/error handling. |

Run the root Rust suite with `cargo test --locked`. It creates temporary data roots; it does not start a real coding client or prove provider authentication, provider-child registration, transcript access, message delivery or process stop. Historical desktop validation is summarized in `docs/VALIDATION.md`; the old Tauri source and Selenium test are not part of this tree.

## Implemented versus planned

| Capability | Root CLI source now | Product/older implementation notes |
| --- | --- | --- |
| Space and Task records and starter docs | Implemented in Bernard | Product spec adds repository context not yet represented in the CLI schema. |
| Agent/Run registration, child link, activity | Implemented through CLI MCP | A true provider-attested child identity remains unavailable in generic MCP. |
| Approval request, local decision and scoped read-back | Implemented in Bernard, MCP and TUI | This is tracking/governance state, not enforcement of filesystem permissions. |
| Run status / stale label | Caller-reported state; `Quiet` is derived from age | No process inspection means the tracker cannot know a Run is actually stuck or exited. |
| Agent messaging and safe-boundary poll | **Not implemented in root CLI** | Present as a distinct design goal in product docs; older Tauri `control_plane.rs` has a different message implementation. |
| Child result, review findings and parent QA | **Not implemented in root CLI** | Product/architecture proposals describe this; the root MCP tool list has no result or QA calls. |
| Start/stop native session, transcript capture, repo/worktree diff | **Not implemented in root CLI** | Do not infer these from the Tauri experiment or a stored `native_session_ref`. |

These differences are important to product planning. When someone asks whether AgentSpaces supports a workflow, name the executable and test evidence. “The spec describes it” is not the same as “the CLI implements it.”

