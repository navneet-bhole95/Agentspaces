# Capture and optional Rex integration

Capture stores user and assistant text per Run in the workspace SQLite database.
Tool payloads, reasoning blocks and terminal scrollback are excluded. Stable native
message IDs make retries idempotent and allow assistant message updates.

After a successful sync, the agent folder also contains `transcript.jsonl`
beside the assignment, memory and todo files. Each line contains `run_id`,
`source_id`, `role`, `content` and `timestamp`. This is a generated snapshot
across the agent's runs. SQLite remains authoritative and the next sync
replaces local edits. Resuming the same native session in another Run of that
agent keeps the original Run attribution and the latest text for each native
message. The same text with a different ID remains a distinct message.
Treat this file as private conversation history. Only register sessions you
intend to capture. Conversation text may contain sensitive information.

## Commands
Use the same --workspace as registration, or the self-host agentspaces.ps1 wrapper.

- capture sync <agent> reads a Codex or OpenCode session.
- capture sync <agent> --source <file> imports and binds a client export or Claude JSONL.
- capture watch --interval 15 refreshes registered sessions.
- capture watch --once performs one refresh.
- capture status <agent> shows the poll time, last source ID, native timestamp if available and message count.
- agent transcript <agent> --after 0 --limit 50 pages through retained text.
- capture claude-hook <agent> consumes a Claude hook event from stdin.
- capture claude-hook --space <space> --task <task> matches a hook to a registered session.
- capture rex-attach <agent> --session <session> --block <block> associates a verified terminal.
- capture rex-open <agent> focuses that terminal.
- capture rex-events consumes Rex's JSON events from stdin.

## Native sources
Codex uses the app server's thread/read to locate the registered thread. The
reader checks its session header and reads completed user and assistant items
in order. It skips replacement history, reasoning and tools. Legacy sessions
or threads without an accessible local rollout use paginated thread/items/list.
The executable must be on PATH and able to read this account's thread.

OpenCode exports the selected session to an in-memory pipe. On v2.5.1 the
--sanitize flag replaced conversation bodies with placeholders. The adapter
therefore reads the unredacted export locally and stores only conversation text.
Do not redirect raw exports into a repository. V2 message/content and older
info/parts formats are supported. Synthetic records and summaries are excluded.

Claude Code uses hook-provided session IDs and transcript paths. Merge command
hooks for SessionStart, UserPromptSubmit and Stop into the project's existing
settings using absolute paths:

    agentspaces --workspace <workspace> capture claude-hook --space <space> --task <task>

SessionStart may precede registration. It then returns the session ID as additional
context for correct registration. Later hooks bind the transcript; watch follows
new writes between hook invocations. Register with provider claude-code.
SubagentStop uses agent_id and agent_transcript_path, and requires a separate child
registration using the native child ID. Its transcript may retain the parent
Claude sessionId, validated against the explicit hook binding.
Claude's normal folder-trust and hook permissions still apply.

## State and limits
Available means the last sync succeeded; age is shown separately. Partial means a
refresh failed but earlier text is retained. Unavailable means no text is retained
and the source cannot be read. Incomplete Claude JSONL tails retry after flush.
Client failures retain prior text and never change the Agent's work status.
Snapshots are limited to 64 MiB, individual messages to 1 MiB, and transcript pages
to 200 messages. Oversized histories report an error rather than silently truncate.
Workspace init upgrades schema 2 to 3, preserving Runs and agent notes.
Captured conversation text stays local and may contain sensitive information.

## Optional Rex
Capture works without Rex. After attaching an Agent to an explicit session/block:

    rex events --all --json | agentspaces --workspace <workspace> capture rex-events

Only matching terminal program_status_changed events update the Rex observation.
This observed status and timestamp are separate from Run status and Task acceptance.
Events for other terminals are ignored. Screen output verifies attachment but is
not retained as conversation history.

## Integrity and recovery

Claude's compact summary, command output, local command wrappers and metadata are
excluded from conversation turns. Check capture status after a restart. Compare
the last source event with the native conversation, especially after a long pause.
The poll time alone says nothing about when the last message was sent.

An interrupted read or a shortened, reordered or re-keyed history leaves the
previous snapshot intact. Status becomes partial if data was retained, otherwise
unavailable. Retry once the native file finishes writing or the client reconnects.
If the error persists, verify the registered ID and the source. A manually bound
export is static unless another process updates it. Preserve the database and
native history before attempting recovery. Never remove turns by matching text.
The reader limits individual text messages to 1 MiB and exports to 64 MiB.
Codex local rollouts are read incrementally by record with a 64 MiB record and
aggregate text limit. A successful sync covers only what that source supplied.

## Verification

The [Windows validation record](CAPTURE_VALIDATION.md) covers real compaction,
resume, identical prompts, retry, a second Bernard Run, and source comparisons.

## Sources
- Codex app server: https://learn.chatgpt.com/docs/app-server
- Claude hooks: https://code.claude.com/docs/en/hooks
- OpenCode exports: https://opencode.ai/docs/cli/commands/
- Rex events: https://www.superlogical.com/rex/docs/reference/events
