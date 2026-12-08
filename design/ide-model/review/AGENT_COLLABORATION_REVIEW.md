# Agent collaboration proposal review

**Scope:** read-only review of `design/ide-model/AGENT_COLLABORATION.md` against PACT, DECISIONS, ARCHITECTURE and MODULE_DESIGN. No architecture or backend files were changed.

**Assessment:** the revised proposal is a sound direction for further design, with feasibility gates still open. It preserves native CLI ownership, task scope, durable provenance, explicit review and approval, and the distinction between a delivered invocation and a verified task. It correctly treats the current prototype as one-shot captured CLI execution and does not claim to provide an interactive terminal or a validated message bridge. This review is not architecture approval.

## Previous blockers addressed in the revised proposal

1. **Sender ingress is now accurately gated.** The new version separates durable store/scheduler from a CLI-facing authenticated bridge and explicitly states that autonomous agent messages do not exist without the bridge. It names local stdio MCP as a per-CLI feasibility candidate, preserves a human/control-plane-authored fallback, and keeps the bridge unvalidated until actual invocation tests pass. This resolves the earlier ambiguity.

2. **Sender identity is now derived from the launch capability.** The revised record and bridge description derive sender agent/task/session/turn from a short-lived capability rather than tool arguments. Cross-task and stale-capability rejection tests are required. This resolves the earlier identity ambiguity.

3. **Completion semantics are now separated from Task acceptance.** The revised version requires an explicit target-agent bridge action, records actor/session/turn and evidence, rejects a different actor, and says this does not mean parent acceptance, Task completion, approval or integration. It also rejects inference from process exit. This resolves the earlier lifecycle ambiguity.

## Remaining gates before approval or implementation

- **Capability isolation:** the launch-bound bridge capability must not be exposed in prompt text, workspace files, repository instructions, global CLI configuration or ordinary CLI child-process environment. Specify and test OS-protected local transport/secret handling so an untrusted CLI workload cannot copy or reuse it outside the narrow bridge. Expiry, audience, allowed methods and task/agent/session/turn scope must be enforced by the broker, not trusted from the tool request.
- Keep context records’ authority explicit in the package manifest. Pin assignment and governed contract sources separately from agent-authored MEMORY/TODO/TRANSCRIPT records; mark the latter as observations or working notes, preserve source/confidence and revision, and escalate conflicts instead of letting memory override canonical documents. This is consistent with PACT §6 and P-027/P-028.
- For MCP delivery, retain idempotency, task membership, message-kind, reference authorization and scoped capability checks across send/list/ack/reply/complete. A tool call may submit a message but must never widen repository scope or grant an approval.
- Automatic next-turn scheduling is a new behavior, currently presented as optional and bounded. Keep it behind explicit policy/configuration and test that existing assignment, budget, stop switch, stale context, unknown prior attempts and recipient process state are enforced before launch. Require human review when any check is unknown; scheduling does not authorize new work.

## Checks that align with the source architecture

- Task-only ownership and same-task multi-repository references fit D-026; a message does not attach or authorize a repository.
- Stable AgentSpaces agent identity distinct from runtime session/turn fits P-020 and P-023.
- Durable event/outbox transition, event cursor replay, duplicate IDs and unknown-outcome reconciliation fit P-024/P-029/P-030 and O-025.
- Native CLI remains the reasoning/input surface; PTY scraping and keystroke injection are rejected as authority, consistent with the runtime boundary and P-019/P-022.
- Explicit dual approval gates, per-repository evidence and non-atomic cross-repo integration match P-018/P-025 and the architecture collaboration flow.
- The proposal correctly identifies the unresolved terminal mode: the current prototype’s captured one-shot session is not a true interactive terminal. A selector may only claim supported agent/session focus after the chosen CLI mode has been validated.

No user or architecture decision is implied by this review. The document’s five listed human decisions, especially async/new-session delivery and native terminal mode, remain open until explicitly resolved.

## Final targeted reread (2026-10-23)

The proposal now closes the remaining QA-decision contract gap. `record_qa_decision` is a distinct parent-only operation bound to the exact assigned child, report/revision and expected QA revision; it accepts only `accepted`, `changes_requested` or `blocked`, with rationale/evidence. The Control Plane validates the exact assigning parent, rejects self-review and unrelated/stale reports, and appends a separate QA decision record/event linked to but distinct from the report/message. Its capability is explicitly scoped to that exact child assignment and report/revision. The parent-child example and feasibility gate both exercise this operation and verify that QA does not accept the overall Task, grant protected-file approval or integrate changes. Human QA decisions remain attributed to a separate Control Plane action.

The proposal also passes the requested three-part ownership, default empty Pilot Task, Task-bound agent creation/global identity, Task-scoped selector, parent-child report/request/reply, durable event/recovery, and proposal-only review. The sender bridge, scheduler, context compiler, interactive terminal and message store remain unimplemented; actual per-CLI bridge behavior is still a gate, not a claim. Remaining implementation gates are capability secrecy/replay protection from the untrusted CLI workload, bounded/recoverable scheduling, and adversarial per-runtime feasibility tests. No remaining proposal-level blocker was found in this bounded reread.
