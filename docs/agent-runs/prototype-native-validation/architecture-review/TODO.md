# Architecture review — TODO

- [x] Read shared handoff and supervisor records first.
- [x] Read canonical docs, design proposals/reviews and role records; inspect native source/API/UI boundaries.
- [x] Reconcile current vs proposed vs implemented architecture and document contradictions.
- [x] Propose minimal embedded Control Plane/message/QA/stop boundaries and safe-boundary flow.
- [x] Record platform, MCP and cloud-patch evidence limits.
- [x] Simplify the proposed file shape and state only concrete journey invariants.
- [x] Incorporate supervisor review and user steering; recommendation accepted.
- [x] Implement the delegated `mcp.rs` stdio JSON-RPC transport against the coordinated Control Plane API.
- [x] Add protocol and two-session Control Plane interaction tests in `mcp.rs`.
- [x] Add minimal Task-scoped frontend flows in the existing `api.ts`, `main.tsx`, and `style.css` only.
- [x] Run Bun typecheck/build: check exit 0; UI bundle succeeds.
- [ ] E2E independently verify native roster/delegate, launch two sessions, message delivery/status, result/QA display, and Stop session.
- [x] Run integrated targeted Rust tests after module and `--mcp-bridge` entrypoint wiring: 8 MCP tests passed.
- [x] Independently inspect Control Plane/MCP source against completed authorization/dataflow items in the checklist below.
- [ ] Re-review cancellation/normal exit races after runtime integration; actual CLI MCP transport remains an E2E feasibility check.

## Source review checklist for forthcoming CP/MCP changes

- [x] Routing permits only direct assigning parent ↔ child in the same Task; rejects siblings, unrelated agents, and cross-Task recipients.
- [x] Caller identity comes from validated launch capability/session binding; payload cannot forge sender, assignment, parent, or recipient authority.
- [x] Revoked/stale session generations cannot poll, acknowledge, submit, decide QA, or mutate records.
- [x] Cooperative polling is bounded and nonblocking for unrelated DB/UI work; no DB lock is held while waiting; active CLI receives only at safe poll points.
- [x] Message creation/ack/result idempotency keys and uniqueness semantics agree across API, DB, retries, and event log.
- [x] Result submission is explicit and revision-bound; QA decision checks exact assigned parent and exact current report revision.
- [ ] Stop/revoke/process cancellation races and app-exit races leave truthful stopped/failed/unknown states and do not deliver/replay uncertain work.
- [x] Message completion, result submission, parent QA acceptance, Task acceptance, protected-operation approval, and integration remain separate states and commands.
