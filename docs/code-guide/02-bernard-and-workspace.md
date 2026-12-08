# Bernard and workspace data

Bernard is the library that owns tracker rules. Its public entry points live in [`src/bernard/lib.rs`](../../src/bernard/lib.rs#L14); concrete operations are implemented by the `impl Bernard` blocks in `workflow/`. Adapters should call these methods instead of issuing their own SQL.

## The nouns in the database

| Name | Meaning in the current code | Stored in |
| --- | --- | --- |
| Space | Named project container | `spaces` table |
| Task | Work item inside one Space; `delivery` or repo-free `discovery` | `tasks` table |
| Agent | Stable tracker identity attached to one Task; may have a parent Agent in the same Task | `agents` table |
| Run | One registered execution attempt for an Agent. A retry creates no duplicate Run; an authorized resume creates the next sequence. | `runs` table |
| Approval | Owner decision request attached to the requesting Run and Task | `approvals` table |

An Agent is not the coding-client process. The root CLI does not spawn or monitor that process; it records the Run's last reported status/activity and optional provider, surface and session reference.

## Where the state lives

The path passed with global `--workspace` is Bernard's data root, not the user's source repository. Without that flag, [`default_workspace()`](../../src/agentspaces/commands.rs#L204) selects the OS-local app-data path. `state.sqlite3` sits at that root, alongside generated `spaces/` and `instructions/` directories.

[`store/mod.rs`](../../src/bernard/store/mod.rs#L11) initializes and opens SQLite. It verifies the AgentSpaces `application_id` and schema `user_version`, enables foreign keys, requires DELETE journal mode and uses a 250 ms busy timeout. Writes begin as immediate transactions; a busy/locked database becomes a retryable Bernard error. Ordered schema changes are in [`0001_registration.sql`](../../src/bernard/store/migrations/0001_registration.sql) and [`0002_approvals.sql`](../../src/bernard/store/migrations/0002_approvals.sql).

`0001` declares `spaces`, `tasks`, `agents` and `runs`. Foreign keys keep Tasks in a Space, and the composite parent key keeps parent/child Agents in the same Task. `agents.current_run_id` points to the latest Run. `0002` adds owner-scoped approvals and partial indexes for pending/recently resolved rows. Query text and row mapping stay in `store/agents.rs`, `store/overview.rs`, and `store/approvals.rs`.

## Registration from request to files

[`workflow/registration.rs`](../../src/bernard/workflow/registration.rs#L27) is the best file for following a new Agent:

1. Validate activity, role and optional client references; validate the caller-held registration key and hash it with a domain prefix. The raw key is not stored in SQLite.
2. Open a short write transaction. Resolve the Space and Task, then look up the hash. A repeated key must match the original intent; this is how a lost response can be retried safely.
3. For a new registration, insert the Agent and Run. For a child, check the parent is ready and in the same Task. The parent claim is caller-reported; the generic MCP tool does not attest a provider's actual child lineage.
4. Commit the database reservation, then validate/create the workspace paths and files. The Agent's own `ASSIGNMENT.md`, `TODO.md` and `MEMORY.md` are created empty so the Agent can author them. The central system does not fill those files.
5. After provisioning succeeds, publish the Run as ready and set the Agent's current Run. If provisioning is interrupted, a retry with the same key reconciles the reserved identity instead of creating another Agent.

The path shape is `spaces/<space>/tasks/<task>/agents/<parent-id>/subagents/<child-id>/...` for nested children. A top-level Agent is directly under `agents/`. Its three files are directly in its own UUID folder. Registration also returns the Task/Space paths, installed instruction paths and role path.

Path creation is centralized in [`workspace/files.rs`](../../src/bernard/workspace/files.rs#L10): it rejects symlinks/reparse points, checks canonical containment under the workspace root, and uses create-new semantics so a retry does not truncate Agent-authored text. Space/Task creation copies `SPACE.md` and `TASK.md` from `templates/` and creates `docs/product/` and `docs/engineering/` folders.

## Activity and approvals

`report_activity` in [`workflow/activity.rs`](../../src/bernard/workflow/activity.rs#L13) checks that the registration key belongs to the supplied ready Run, validates the status and summary, then updates only if `expected_version` still matches. The version prevents a stale client from silently overwriting a newer activity report. Allowed statuses are `working`, `blocked`, and `completed`; blocked requires a reason. `completed` describes a Run update, not Task acceptance.

`request_approval`, `check_approval`, and `decide_approval` in [`workflow/approvals.rs`](../../src/bernard/workflow/approvals.rs#L11) bind the request and read-back to a Run. Request keys make retries idempotent. The local owner decides a pending request once; the requester can read only its own request. Approval is a durable record/decision, not an OS permission check or a gate that enforces writes in the coding client.

## Current non-features

The CLI has no repositories/worktrees tables, process/session manager, transcript store, message table, message polling, result-submission or QA-review tables. Those are present in product/architecture plans or the separate Tauri experiment, not this Bernard database. The current `runs` table stores status and a native session reference, but does not control a native session.

