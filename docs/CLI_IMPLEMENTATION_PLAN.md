# AgentSpaces CLI implementation plan

2026-12-06 · Engineering plan for the [terminal product specification](CLI_PRODUCT_SPEC.md).

Build Bernard as a local tracker and approval service. Codex, Claude Code and IDE clients own their sessions and native delegation. The first slice start point is a user opening an already configured coding client and giving it an AgentSpaces Task. Bernard registers the agent through MCP and presents Task state through the AgentSpaces terminal.

## Implemented in the root Rust terminal app

- `src/bernard` owns Space and Task setup, Agent and Run registration, explicit activity reporting, and approval history. The terminal and MCP stdio both use this library. `state.sqlite3` is local to the selected workspace.
- The terminal shows Agent, Space, Task, status and last reported activity. The overview marks five minutes of silence on a working Agent as Quiet. An explicit Blocked report carries the Agent's reason. Both use reported activity evidence.
- By design, the first approval migration stores a text scope and rationale, with a local owner decision. Candidate and criterion references land with result submission. The prompt author and reviewer continue their conversation in the native client.
- Windows checks cover concurrent registration, interruption recovery, same-Task lineage, versioned activity, v1 migration, and an MCP approval request through local decision and requester read-back. Provider and platform checks are tracked separately in the earlier prototype validation records, which were removed from the release source and are preserved in git history.

## What to reuse

- Port useful Task/repository persistence and Git worktree behavior from the earlier desktop experiment only if the current product scope requires it. Keep stable IDs, parameterized SQL, argument-vector Git invocation and failure compensation. The earlier source is not included in this tree; historical implementation records remain under `docs/`.
- Keep MCP stdio framing, bounded inputs, caller validation and retry protection in the CLI adapter. Message inbox, process supervision, result submission and QA acceptance remain future work unless implemented in Bernard and exposed by the root CLI.
- Keep the earlier desktop validation record as history. The CLI creates a fresh workspace. If a user needs old records imported, define an explicit import that retains old IDs and evidence with their original semantics. The Windows handoff it referenced was removed from the release source and is preserved in git history.

## Code map

The [CLI architecture proposal](CLI_ARCHITECTURE.md) owns the proposed source tree, module boundaries, SQLite schema and implementation file map. The delivery checkpoints below follow that proposal.

Use one root Rust package, SQLite with rusqlite, serde for typed payloads, clap for commands, and Ratatui with Crossterm for the terminal. Use the local Git executable to resolve worktrees and diffs.

## Local execution and registration

The terminal and stdio MCP call the same Bernard library from their own processes. SQLite coordinates short writes to one local workspace database. Keep a background service and OS-specific IPC out of the registration slice. Revisit the process boundary when a verified integration needs continuous work or measurements justify it.

Configure native MCP clients at setup. The user adds the [README startup rule](../README.md#add-the-agentspaces-startup-rule) to the instruction file their client reads. Opening a session in a Space or its registered worktree triggers the PACT read before any Task is needed. Register the Agent when the Task is known. Use provider-supported startup hooks if they improve reliability. Verify instruction loading, the PACT read where the client records it, and registration separately on each surface.

| Operation | Contract |
| --- | --- |
| `register_agent` | Required Space and Task references, short activity summary, and parent Agent ID for a child. Resolve uniquely against the workspace. Use verified provider session identity where available, or an explicit registration key that survives retry. Return Agent and Run IDs, file paths and linked Task context. |
| Status update | Record the actor, source and observation time. Explicit states include working and blocked with a reason. The overview ages the last signal without inferring a process exit. |
| `request_approval`, `check_approval` | Record scope, rationale, local owner and decision status. The local owner can resolve it. The requesting Run checks the same request from its own client. |
| Submit or review result | Record candidate revision, criteria and evidence. Keep review and Task acceptance separate. |

Resolve the actor from the configured client connection or an issued credential. Agent and Task IDs are references. Validate that a child’s reported parent is ready and belongs to the same Task. Mark lineage as provider-verified only when the integration can attest it. Children use their provider’s native spawn operation and register through the same tool. A parent’s report of a child can appear as pending and remains distinguishable from child registration.

For registration, reserve IDs and ownership in SQLite, create the agent directory and three zero-byte files with create-new semantics, then mark the record ready. Retry reconciles incomplete file creation against the same reserved IDs and never truncates agent-authored work. The response includes the authoritative role and Task references. File writes and path access are subject to the native session’s workspace permissions. Confirm that each tested client can author the returned files with ordinary supported permissions.

## Transcript and activity adapters

MCP describes the tracker calls. An adapter must separately establish which native session supplied a transcript and what it can capture. Ingest supported export, hook or event data mapped to the registered Run. Keep one bounded stream per Run, preserve source and time, redact or omit sensitive payloads, and show capture state as available, partial or unavailable. Keep decisions, approval records, and result evidence outside transcript retention. Avoid scanning provider directories or parsing terminal screen text for activity.

- Claude Code documents hook fields for session identifiers and transcript paths, and a subagent stop event can expose the child’s transcript path. Prototype those signals in a scoped fixture and verify which are available live and at completion. [Claude Code hooks](https://code.claude.com/docs/en/hooks)
- Verify Codex CLI, desktop and IDE MCP registration separately. Evaluate available session history and event interfaces for each origin. Access to a documented thread interface is not evidence that an arbitrary active conversation can be read or streamed. [Codex MCP](https://learn.chatgpt.com/docs/extend/mcp) · [Codex App Server](https://learn.chatgpt.com/docs/app-server)
- A VS Code integration depends on the agent extension in use. Treat transcript access and session links as capabilities per provider and surface. Keep the native session reference even when capture is unavailable.

The overview consumes a bounded, indexed projection with Agent, Space, Task, registration state, latest observed activity and pending approvals. It refreshes while visible and loads transcript pages on demand. Batch routine events. Test AgentSpaces resource usage separately from the provider. Start with the proposed goals of less than 1% of one core for the idle tracker, less than 64 MiB for the idle MCP process and terminal together, and under 150 ms p95 for local detail requests. Measure on Windows, macOS and Linux.

## Jira updates

After local tracking works, add Jira sync for Tasks with a configured issue link. Send agreed fields such as status or a result link from recorded Task events. Track successful delivery and make retries idempotent. The terminal shows a failed sync beside the local Task state. Keep transcript data local.

## Terminal workflows and delivery order

Open the terminal into the overview. Inspect an Agent to read its Task, client, current assignment, status, approval queue, evidence and available transcript. Open the native session where a verified client supports it. View the exact submitted diff in the Task. Open the selected live worktree in VS Code on explicit request. The interaction design is in [terminal workflows](../design/terminal/WORKFLOWS.md).

1. **Registration fixture.** Prove typed MCP requests, unique Space and Task resolution, repeat registration, parent linkage and creation of three empty files. Simulate interruption during file creation and preserve files the agent has already filled. Run the fixture on Windows, macOS and Linux.
2. **Native start and delegation.** Configure one real coding CLI. Start it manually with a Task and observe top-level registration, then have it spawn a native child with the parent ID. Verify direct child registration and file authorship before claiming support. Verify provider and IDE surfaces separately and report incompatibilities.
3. **Approval and review.** From the native conversation, issue a structured approval and verify that the user can decide it in the terminal and the agent can read the decision. Submit a candidate, link exact diff and evidence, and check the distinction between reviewer verdict and Task acceptance.
4. **Capture.** Validate transcript correlation, privacy, bounded retention and missing-source reporting. Close and reopen the AgentSpaces terminal while the native session continues. Show capture and registration outcomes independently.
5. **Broaden surfaces.** Record what works for each tested CLI, app, VS Code agent extension and OS combination. Verify startup guidance and skills installation under supported client configurations.

Use a short file-change map before implementation. Preserve one path per action, explicit typed results, idempotent writes and defined recovery. Keep platform effects at the platform boundary. Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo build --locked` once the crate exists. Keep fixture behavior and real-provider evidence separate.
