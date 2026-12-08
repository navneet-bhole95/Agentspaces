# Architecture review — memory

- Current native implementation is a Tauri/Rust/SQLite task/worktree/read-only CLI prototype, not an implemented collaboration Control Plane.
- Keep the embedded Control Plane in one desktop process; modularize a few responsibilities inside the existing Tauri crate.
- Stable agent identity, task assignment, session/turn, message, result, QA decision, and stop/revocation are distinct concepts.
- Running recipients poll only at cooperative safe boundaries. No active terminal injection or PTY scraping.
- `submit_result` is separate from exact-parent QA acceptance; QA does not accept a Task or authorize/integrate code.
- Current Linux E2E evidence is historical and does not validate Windows or proposed messaging.
- The referenced cloud patch is not in this checkout and was not reviewed; compare/reconcile if it later arrives, without blocking work on the published baseline.
- Keep the next prototype shape simple: `lib.rs` wiring, `control_plane.rs` durable state/message/result/QA, `mcp.rs` scoped ingress, `runtime.rs` process lifecycle; existing frontend `api.ts`/`main.tsx` for minimal controls.
- User authorized the prototype layout. Missing patch is not an approval gate or blocker; implementation can proceed on the published baseline and compare later if the patch arrives.
- User journey: launch two sessions → send scoped message and consume at recipient's next safe poll → child submits result → exact parent reviews/decides → user stops session.
- Delegated source ownership: `mcp.rs` only. Newline-framed MCP JSON-RPC 2025-03-26, env token `AGENTSPACES_MCP_TOKEN`, DB path from `crate::data_dir()`, no migrations. CP methods take bearer token and tool inputs; no caller actor IDs. CP owns token verification and transaction authority.
- Tools: `send_message`, nonblocking `poll_messages`, `acknowledge_message`, `submit_result`, exact-parent `record_qa_decision`, `stop_child`. Human message/stop remains the Tauri surface. Never expose token in output or prompt.
- Added tests cover bounded frame reading, initialization/notification lifecycle, tool schema and errors, forged argument rejection, no-id no-dispatch, valid two-session message/result/QA/stop flow, and revoked child poll. Integrated targeted Rust run passed 8/8 after module wiring.
- Additional delegated UI scope: only existing `src/api.ts`, `src/main.tsx`, `src/style.css`; no new UI packages or full redesign. Minimal UI shows the Task roster/delegation, launch/session captured output/stop, human message delivery state, result and QA status. No assignment-stop control and no frontend bearer token.
- Bun `run check` passed exit 0; `run build:ui` bundled 36 modules successfully. Native app interaction verification is delegated to E2E and pending.
