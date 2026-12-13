# Conversation capture validation

Windows, 13 December 2026. These are observed runs on one machine. The live checks used temporary workspaces, real native sessions and the compiled CLI over MCP. No production chats were compacted or resumed for testing.

| Client | Dedicated session | Before second cycle | After | Compactions total |
|---|---|---:|---:|---:|
| Codex CLI 0.177.4 | Read-only exec and resume with lowered auto-compaction limit | 6 | 8 | 2 |
| Claude Code 2.1.346 | Print mode with tools disabled, resume and /compact | 6 | 8 | 2 |
| OpenCode 2.5.1 | Archived session, session.compact and resume | 8 | 10 | 2 |

## Reproduction

1. Use a disposable directory and a private workspace. Register each test session via MCP with its native ID and provider. Supply the Claude hook event with the actual JSONL path. Keep registration credentials in memory only.
2. Send a marker prompt, resume and repeat an identical prompt twice. Trigger native compaction. Sync through the CLI and compare the file before and after a retry byte for byte.
3. Keep the same database. Trigger another native compaction, resume and send the repeated prompt again. Require the old JSONL bytes as a prefix and exactly two new entries. Save and verify a second authenticated Bernard Run for that same native session.
4. Compare ordered (source ID, role, text) tuples against the native record independently. For Codex inspect completed native message events. For Claude use the known marker prompts and assistant text blocks. For OpenCode compare the local session_message and session_part tables in sequence and part order. Exclude internal summaries, tool calls, reasoning, local command output and metadata.
5. Check SQLite, all CLI pages and the agent JSONL against the same expected list. Run the offline regressions with `cargo test --locked --offline`.

All three final comparisons had identical IDs, roles, order and bodies with no duplicate IDs. Separate read-only long-session checks matched a Codex desktop thread at 188 messages after one compaction and an OpenCode thread at 603 messages after seven. The sampled counts are checkpoints, not fixed expectations for an active session.

The earlier OpenCode sanitized export matched every ID while returning placeholder text. The Claude transcript included internal records labeled as user messages. A prior Codex history exposed a replacement ID sequence. Each case is why counts alone are insufficient.

## Hands-off Claude hook delivery (14 December 2026)

Windows, Claude Code 2.1.346, starting from the documented one-time setup
with no MCP server and no prior session in the workspace. Steps and results:

1. **MCP setup from the guide fails verbatim in PowerShell.** PowerShell
   consumes the `--` separator, so `claude mcp add --transport stdio
   agentspaces -- $exe --workspace $ws mcp` errors with `unknown option
   '--workspace'`. Running the same command through `cmd /c` works and the
   server reports `Connected`. The guide now shows the working form.
2. **Registration is blocked in non-interactive mode without a tool allow
   rule.** A `claude -p` session reached the MCP call, supplied its native
   session ID from the SessionStart hook context, and stopped at the
   permission prompt with nothing registered. Rerun with
   `--allowedTools "mcp__agentspaces__register_agent"` completed
   registration hands-off and replied with its AgentSpaces agent ID
   (`HOOKDELIVERY-OK c468aa1d`). Interactive use is unaffected because the
   developer approves the prompt directly. The guide now documents the
   allow rule.
3. **Hook delivery is fully automatic.** With the background watcher also
   running, the Stop hook delivered the transcript with no manual
   `capture sync`: capture status `available`, 5 messages, no duplicates,
   and `transcript.jsonl` (1644 bytes) written into the agent folder,
   ending on the marker reply. The first blocked attempt is itself captured,
   including the agent's reasoning about the registration key.
4. **SessionStart context is the identity source.** Both print-mode runs
   received their native session ID through the hook context and used it
   for registration without any manual lookup.

Disconnect and failure retention are covered by the Rust suite
(`claude_retry_stream_update_and_failure_preserve_conversation`) and the
live failure cases above: a failed hook keeps earlier retained text and
reports the reason instead of silently truncating. Version coverage is
2.1.346 on Windows only; other versions and operating systems remain a
release-day check for V8.

## Limits

The Claude integration check forwarded the hook payload for a real transcript through the CLI. Automatic hook installation and delivery in every editor remain separate checks. The trials did not verify every client version, OS, remote-only conversation, interrupted tool execution, or cross-client identity takeover. Missing events the provider never persisted cannot be recovered from its history.
