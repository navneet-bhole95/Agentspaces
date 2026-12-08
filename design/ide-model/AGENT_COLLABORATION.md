# Agent-to-agent collaboration — concrete proposal

**Status: proposal only; not an approved architecture baseline.** This document responds to the current product direction: one desktop app window stays bound to one Space; Tasks live inside it; the native CLI terminal is docked on the right with an agent selector. There is no custom assistant-style conversation pane. AgentSpaces should provide durable routing, context, oversight and work coordination between existing Codex/Claude CLI agents.

## Recommendation

Represent inter-agent communication as durable, typed Task messages and delegated-work records in the app-wide embedded Control Plane. A message is an addressed request, result, blocker, question or handoff with provenance and references; it is not a chat turn. Keep the receiving agent's CLI as the place where it reasons and responds. Keep the right dock focused on that agent's native terminal and selector; pending/blocked status can appear on the selector or Agent Tree, while the existing Task/Agent detail route exposes the message record. No chat pane or custom chat composer is needed.

Use two distinct layers: (1) a durable Task message store and scheduler in the embedded Control Plane; (2) a CLI-facing authenticated tool bridge through which an agent can actually send, acknowledge and reply. Without layer 2, autonomous agent-originated messages do not exist; a database row written by the UI or inferred from terminal text is not a substitute. The narrow v1 feasibility candidate is a local stdio MCP server, configured only through each CLI's supported interface, with scoped `send_task_message`, `list_delivered_messages`, `acknowledge_message`, `reply_to_message`, and parent-only `record_qa_decision` tools. `record_qa_decision` is bound to one exact child assignment and QA report, accepts only `accepted`, `changes_requested`, or `blocked`, and requires rationale/evidence plus an expected review revision. It records the parent's QA decision only; it cannot accept the Task, approve protected edits, or integrate code. This bridge is a gate, not a validated capability yet: prove it for each CLI/version in the actual noninteractive/read-only invocation mode before claiming v1 support. If a runtime cannot support the bridge safely, label agent-to-agent messaging unavailable there; human/control-plane-authored records may still be used as a transparent fallback.

The sender's MCP tool can create a durable message during its own run. For the recipient, deliver it only through a new supported CLI invocation; never inject it into an active terminal or running process. The broker may schedule the recipient's next invocation automatically when its process is idle/exited and the Task already authorizes that assignment, delivery remains inside its repository scope and policy, pinned context/evidence still validates, and execution budget/capability checks pass. The invocation is a fresh prompt package from recipient assignment/context plus the new message and authorized references; it does not assume vendor-session continuation. If the recipient is still active, keep the message queued until the next safe launch boundary. If policy, assignment, context, workspace head, runtime capability, budget or delivery outcome is uncertain, pause and surface a blocker for parent/human review. Do not imply that the agent has read, accepted or acted on a queued message.

The MCP tool connection is scoped to a short-lived launch capability bound by the Control Plane to the Task, sender `agent_id`, task assignment, `session_id`, `turn_id`, permitted message operations and expiry; revoke it on session/turn termination. Only a capability held by the exact assigning parent may include `record_qa_decision`, and then only for its assigned child assignment plus one specified QA report/revision. That call appends a separate QA decision record/event linked to the report and assignment; it is not a message completion or mutation of the message lifecycle. The tool input cannot choose or override its sender identity. In v1 it can address only the sender's immediate assigning parent or assigned child, create typed records and cite evidence the sender can see. It cannot start arbitrary processes, read arbitrary files, expand repo scope, change policy, resolve approvals, or integrate code. Agent-authored content remains lower-trust task input. This capability identifies and scopes bridge requests; it is not an OS sandbox or proof that another same-user process cannot replay it. Keep it out of model-visible context, terminal output, workspaces and durable logs, and validate its secrecy/replay threat model before making stronger security claims. PTY scraping and keystroke injection are not message transport.

## Three logical parts and ownership

These are three logical responsibilities inside one installed desktop product, not three separately deployed services. In particular, inter-agent messaging is a logical Control Plane service that uses Control Plane APIs, persistence and events; it is not a new daemon or process.

```mermaid
flowchart LR
  UI[1. Space UI\nfixed Space · explicit Task\nright native terminal + selector]
  CP[2. App-wide Control Plane\nSpaces · Tasks · agents · assignments\nsessions · context · events · policy]
  BR[3. Agent communication\nscoped CLI tool bridge · message broker\nQA routing · next-invocation scheduler]
  CLI[Selected native Codex / Claude CLI]
  UI <--> CP
  CLI <--> BR
  BR <--> CP
  CP -->|validated fresh launch package| CLI
```

**1. UI.** One app window stays bound to one Space. Each Space is created with a default empty Pilot Task so an agent can only be created from a known Task context; the Pilot Task does not implicitly choose or attach a repository. The user explicitly selects a Task. The right terminal selector is filtered to that active Task and focuses one of its agent sessions; switching Tasks restores that Task's previous agent selection, and an empty Task has an explicit empty state. Selecting an agent never silently changes Task or repo context. UI events and badges are projections, not message/policy authority. There is no custom chat UI.

**2. App-wide Control Plane.** One embedded authority tracks Spaces and Tasks globally, and a global stable `agent_id` registry across all of them. It owns agent/task bindings, assignments and revisions, parent/depth, runtime/session/turn identities and state, selected repo/worktree scope, context package provenance, durable event cursors, message records, policy and audit. A proposed data shape is:

| Record | App-wide Control Plane responsibility |
|---|---|
| Space | Stable id, display metadata, explicit default `pilot_task_id` |
| Task | `space_id`, acceptance/context revisions, repo bindings and worktrees, review/integration status |
| Agent | Global stable identity, display name, chosen runtime, creation provenance; not a terminal or vendor session |
| Task assignment | Binds `agent_id` to a known `task_id`, parent agent (if delegated), depth, accepted role/assignment revision, repo/path scope, budgets and operational docs |
| Session/turn | Vendor CLI session and process/turn identities, runtime capability, status, process lifecycle, output/event evidence; linked to agent + task assignment |
| Message / QA record | Task-scoped author/recipient, typed request/report/reply, correlation and parent links, context/evidence provenance, delivery/ack/completion actors and status |
| Event/audit | Sequenced durable transitions for UI projections, delivery attempts, parent review and recovery |

Creating an agent is a Task command: `CreateAgent(task_id, runtime, assignment, repo_scope, parent_agent_id?)`. The Control Plane validates that the Task belongs to the active Space, that selected repos/worktrees are attached to that Task, that caller authority permits the assignment, and that delegation depth will not exceed 2. It creates a globally unique agent identity and an initial Task assignment before any CLI process launches. An agent cannot be created from an unscoped Space/global screen and later silently acquire a Task. The global registry lets the app find/reconcile every agent across all Spaces, but it does not imply cross-Task communication or access. Recommendation: one active Task assignment/session per agent identity; reassignment to another Task is an explicit, audited operation after the old session is reconciled.

Proposed Control Plane state is intentionally separate from CLI process state:

| Entity | Conceptual state progression | Authority |
|---|---|---|
| Global Agent identity | `registered → archived`; derived availability may be `idle`, `working` or `reconciling` | Control Plane; stable across CLI sessions, not derived from one process exit |
| Task assignment | `draft → assigned → working → submitted → under_review → accepted` with `changes_requested`, `blocked`, `cancelled`, `closed` paths | Control Plane/parent/human; acceptance is never self-issued by the agent |
| Runtime session | `created → preparing → starting → active → stopping → stopped` with `failed`, `lost`, `reconciling` | Supervisor/adapter evidence, persisted by Control Plane |
| Runtime turn | `queued → running → awaiting_input → running → completed` or `failed`, `cancelled`, `unknown` | Adapter evidence; PTY-derived status is labeled inferred and cannot authorize policy |
| Task message | `queued → delivered_to_turn → acknowledged → completed` with blocked/cancelled/superseded/failed paths | Broker events and explicit bridge receipts; “completed” is only the recipient's reported request fulfillment |
| QA review | `not_requested → report_received → under_review → accepted` or `changes_requested` / `blocked` | Exact assigned parent reviewer via `record_qa_decision`, or authorized human; separate from a message's completion and Task integration |

Persist each authoritative transition with an actor, source, timestamp, task/assignment/session/turn IDs as relevant, event sequence, and causal message/request ID. A process can stop while an assignment remains open; a completed turn does not complete an assignment; a completed message does not accept a QA report; accepted QA does not integrate changes. Recovery marks uncertainty explicitly and reconciles processes, worktrees, messages and evidence before any retry.

The Control Plane is authoritative for identities, task membership, assignments, messages, parent/child relationships, event history, and review state. CLI output and MCP payloads are observations/agent-authored records; they never mutate approvals, policies, protected contracts, or integration state by themselves. Code and diffs remain in task-owned worktrees; canonical product/architecture decisions remain in governed docs; message records coordinate work but are not themselves code or canonical decisions.

**3. Inter-agent communication.** This is a logical message/QA-routing service inside the Control Plane, using its APIs, transactional storage, event stream and scheduler. Its CLI-facing bridge is a runtime adapter capability, not a new daemon/process. A launch-bound tool server lets a CLI author `QA report`, `QA request`, `QA reply`, blocker or handoff records; a scheduler packages addressed messages into a recipient's next eligible fresh CLI invocation. The bridge cannot expand the Control Plane's task assignment or approval authority. V1 permits routing only along an existing Task parent/child edge: child→assigning parent and parent→assigned child. Siblings do not message each other directly; the parent reviews and relays only the scoped information/action needed. Peer and cross-Space messaging are future questions, not v1 behavior. A human creates a new Task assignment explicitly when work needs to cross Space boundaries; this is a separate governed action and context package.

Agent identity and scope therefore flow in one direction: explicit Space → Task selection → agent creation/Task assignment → session capability → allowed message operations. Context flows as pinned, recipient-specific package + typed incoming message + authorized evidence refs; it never flows as “whatever the previous agent said is now policy.” App-wide tracking does not collapse per-agent MEMORY/TODO/TRANSCRIPT/CHECKPOINT records or make another Space's operational context visible.

## Scope and ownership

- A Space window contains its Tasks. Each message belongs to exactly one Task; no implicit cross-Task or global inbox is in scope for v1.
- A message addresses a stable AgentSpaces `agent_id`, not a CLI process, terminal tab or vendor session ID. Delivery attempts additionally identify the recipient `session_id` and `turn_id` when those exist.
- Task-scoped agent collaboration may cross that Task's selected repository workspaces. Each agent invocation still receives only its assigned workspace set and primary repository. A message does not grant access to an unassigned repo, another Space, a credential, a tool, or an approval.
- Parent delegation depth remains 0–2. The parent owns child assignment and verifies the child's result. At depth two, the child cannot delegate further. V1 permits messages only along an existing parent/child edge: child→assigning parent and parent→assigned child. Sibling agents do not message each other directly; the parent reviews and relays only the scoped information/action needed. Peer routing may be considered later as a separately approved capability.
- The app window is fixed to one Space. The user selects a Task explicitly within that Space; switching Tasks restores that Task's remembered agent selection, and an empty Task shows an explicit empty state. The right dock's agent selector lists only agents attached to the active Task and only focuses that agent's native CLI terminal. It does not switch Task/repository context or change the meaning/sender of a message. Pending-message indicators identify the owning Task and addressed Agent; navigation changes context only through explicit Task selection, then focuses the selected Task's agent. They do not open a chat composer.

## Message record and lifecycle

Suggested v1 record (field names illustrative, schema open):

| Field | Meaning |
|---|---|
| `message_id` | Stable idempotency key for this logical message |
| `space_id`, `task_id` | Owning context; task membership is validated on write and delivery |
| `author_kind`, `author_id`, `from_agent_id`, `to_agent_id` | Explicit `agent`, `human`, or `control_plane` author; agent identity is derived from the launch-bound capability; stable recipient agent id |
| `kind` | `request`, `result`, `qa_report`, `qa_request`, `qa_reply`, `question`, `blocker`, `handoff`, or `decision_request` |
| `subject`, `body` | Concise instruction or finding; bounded plain text, not an executable command channel |
| `content_trust` | Explicit `agent_authored_untrusted`, `human_authored_unreviewed`, or `control_plane_generated`; an agent message never becomes an authoritative contract just because its sender is a parent |
| `parent_message_id`, `correlation_id`, `reply_to` | Causal chain, related work and explicit reply target |
| `assignment_revision`, `context_manifest_hash` | Context contract under which it was authored/delivered |
| `source_session_id`, `source_turn_id` | Provenance when produced by an agent run |
| `acknowledged_by_agent_id`, `acknowledged_by_session_id`, `acknowledged_by_turn_id` | Explicit target actor that acknowledged receipt through the bound bridge; human viewing is tracked separately |
| `completed_by_agent_id`, `completed_by_session_id`, `completed_by_turn_id`, `completion_evidence[]` | Explicit recipient actor and cited evidence for fulfilling a request; completion is not Task acceptance |
| `references[]` | Typed links to repository/worktree/path+revision, diff, event, approval, test result, operational doc, or artifact plus digest/provenance |
| `status`, `created_at`, `updated_at` | Durable state and timestamps |
| `delivery_attempts[]` | Attempt id, recipient session/turn, delivery mode/capability, result/error and timestamps |

Use a small durable lifecycle: `queued → delivered_to_turn → acknowledged → completed`, with `blocked`, `cancelled`, `superseded`, and `failed` terminal or recovery paths as appropriate. `delivered_to_turn` means the message was included in the input package for a specific supported CLI invocation; it is not proof the model attended to it. `acknowledged` requires an explicit `acknowledge_message` call from the target-bound capability, recording the target actor/session/turn. A human viewing a message is a separate `human_seen` observation, not agent acknowledgement. `completed` means only the target agent explicitly reports its requested work finished through the bridge and cites result evidence; it does not mean the parent accepted the result, the Task is done, approval was granted, or code was integrated. Store the completing target actor/session/turn and evidence refs; reject attempts by a different agent or generic scheduler to mark it complete. Do not infer acknowledgement or completion from terminal quiet, a read receipt, or process exit. A failure or lost process remains visible and is never silently retried into a potentially different turn.

Persist the message state transition and its sequenced event together before notifying the UI. `message_id` is the idempotency key, and each attempt has a unique ID. Reconnect by snapshot/cursor; deduplicate events. Retry may recreate an undelivered launch package only after process/session reconciliation proves the prior attempt did not start. Never replay a message into a new turn automatically when its outcome is uncertain. Automatic scheduling is bounded by the existing assignment's turn/message budget, task policy, delegation depth, and a human stop switch; it cannot manufacture new authority or continue indefinitely.

## Context and evidence flow

The sender writes to the Task's AgentSpaces message record by calling the authenticated bridge, not by editing the recipient's terminal, workspace file, transcript, or memory. The Control Plane derives the sender from the bridge capability, never from a model-provided `from_agent_id`. Treat sender-authored text as lower-trust task input: it cannot replace vendor/system instructions, approved assignment, product/architecture contracts or policy. Before a new invocation, the Context Compiler creates an immutable package containing:

1. The recipient's own assignment and relevant independent operational records (TODO, MEMORY, TRANSCRIPT, CHECKPOINT) with pinned revisions.
2. Current Task acceptance criteria and selected repository/worktree identities, branches and heads.
3. Applicable authoritative product/architecture/PACT revisions and relevant excerpts, including unresolved decisions.
4. The addressed message, causal/thread references, and only those evidence references the recipient is authorized to read.
5. A provenance manifest with package hash, source revisions, selected excerpts, delivery mechanism and trust labels for each segment. Agent-authored messages remain labeled `agent_authored_untrusted` at every delegation depth; a human's typed message is not a canonical decision until it is recorded in the governed contract/approval mechanism.

The parent summary is useful but never substitutes for direct authoritative context. Repository instructions remain conventions, not policy authorization. An attachment reference does not copy or expose secrets, change repository assignment, or make a mutable document trustworthy. Resolve and validate every reference at delivery; mark stale diffs, artifacts or baselines explicitly. Messages are operational coordination records. Code lives in its worktree, canonical product/architecture decisions live in their governed documents, and test claims must point to actual evidence.

Do not silently append an incoming message to a running agent's prompt or rewrite its assignment/context. A target-bound `list_delivered_messages` tool may expose only records already packaged for that specific invocation; acknowledgement and replies go through the same authenticated bridge and are recorded as tool evidence. The tool cannot grant access or perform an approval on behalf of the user.

## Delivery options and boundaries

| Option | Recommendation | Why |
|---|---|---|
| Durable task message store + bounded scheduler | **V1 control-plane layer** | Provides transactionality, correlation, queueing, idempotency, provenance and retry/recovery. It cannot by itself let an agent author a message. |
| Local stdio MCP send/list/ack/reply and parent-only QA-decision bridge, enabled only after per-CLI proof; target receives messages at a fresh invocation boundary | **V1 feasibility gate / candidate** | Gives native CLIs an actual supported tool transport while preserving the terminal as their interaction UI. Bind identity/scope to the launch capability. Validate sender identity, parent-reviewer authorization, exact report/revision binding, QA audit record, recipient routing, ack/completion actor, read-only tool behavior and config isolation for each CLI/version/OS. |
| Human/control-plane-authored message records where a runtime lacks a validated bridge | **Honest fallback** | Allows coordination but must be labeled human-authored; do not claim autonomous agent-to-agent messaging for that runtime. |
| In-run recipient polling/live message delivery | Later, only if specifically validated | Can support within-run exchanges if the CLI invokes a supported tool; it changes timing and context semantics. Not assumed in v1. |
| PTY output scraping for instructions or approval state | Reject as authority; use only labeled observations if ever needed | Plain text is ambiguous, incomplete and lossy. It cannot safely authenticate a sender, establish a message boundary, or authorize an action. |
| Typing a message into another agent's terminal | Reject | It is an untracked keystroke injection, can land in the wrong prompt, and makes provenance/retry/approval semantics unknowable. |
| Shared inbox files in a worktree | Reject as system of record | Concurrent writes race, CLI output becomes authority, edits can be forged, and a shared filesystem does not enforce who can read/write. Human-readable exports may be generated from durable records later. |

The native terminal is an I/O surface owned by its selected CLI session. AgentSpaces owns durable identity, task/message routing, context provenance, process lifecycle, event records, policy and review. A terminal pane never becomes the database or message broker. For runtimes without structured events, terminal observations must retain source/confidence and must not be elevated to message acknowledgement, task completion, or policy decisions.

## Example: two repositories, one Task

Task `T-42` spans registered repositories `web` and `api`. Parent agent `A-0` is at depth 0. It creates two assignments: child `A-1` (depth 1) owns the API worktree; child `A-2` (depth 1) owns the web worktree. Each receives only its repo workspace plus the Task contract and explicit cross-repo interface references.

1. `A-1` discovers that the API response shape needed by the web UI is unspecified. Its session-bound MCP `send_task_message` call creates `decision_request M-17` to `A-0`, linking the relevant API diff and exact contract revision. The broker records `from_agent_id=A-1` from the launch capability, not from tool arguments. It does not edit the web repository or choose a product contract.
2. The Control Plane persists `M-17`, correlates it with `A-1`'s session/turn and raises a Task/Agent status indicator. If `A-0` is active, the message waits for a supported launch boundary; the UI does not inject it into the active terminal.
3. If the parent assignment permits automatic next-turn scheduling, the broker starts a fresh parent CLI invocation after the current process exits, with `M-17` and its authorized evidence references. Otherwise it leaves the item queued for the parent/human to resume. The parent acknowledges `M-17` through its session-bound bridge and determines the answer is a product/API contract decision beyond its assignment; it reports `blocked` with a typed human decision request. No child is told the question was resolved.
4. The human reviews the exact proposal/diff in the Task context and records the decision in the canonical contract with a new revision. This is not a blanket file-write approval. The parent uses `reply_to_message` through its bridge; its reply references the new contract revision and updates both child assignments/context manifests.
5. `A-1` and `A-2` consume the revised contract in separate supported invocations. Each acknowledges its delivery and returns a result message through its session-bound bridge with changed paths, worktree heads, test evidence and remaining blockers. The broker records the actual sender, recipient, session and turn. They do not merge each other's work.
6. `A-0` reviews both results and cross-repo compatibility. It may mark each message completed only while acting as that request's designated recipient and with result references. For each child report it then calls `record_qa_decision` with the exact child assignment/report/revision, outcome, rationale and evidence. The Control Plane rejects self-review or an unrelated parent and emits an audited QA transition. The Task still shows per-repository diffs and integration status. Task acceptance, human-scoped protected approval and controlled integration remain separate gates; a QA decision or message exchange does not authorize protected edits or merge.

This works even if one child is offline: its message stays queued and the sender's result can state that progress is blocked. Broker scheduling can automate safe next-invocation handoffs, but there is no fake synchronized conversation or live keystroke injection.

## Parent-child QA report/request/reply

For ordinary code review, the parent-child protocol is explicit and separate from free-form conversation:

1. At child creation, the parent records the Task, allowed repo/worktree scope, acceptance criteria, expected report format and pinned contract revisions. The child receives only that assignment and its authorized context.
2. When ready, the child calls `send_task_message(kind=qa_report)` through its session-bound bridge. The report contains claimed criteria, changed files/repo heads, test results with evidence references, known risks and unresolved questions. Broker records the author and source session/turn.
3. The Control Plane routes the report to the assigning parent. If the parent is idle and its current assignment permits follow-up turns, the scheduler may start a fresh parent invocation with the report package; it never interrupts a running parent. Otherwise the report remains queued and visible in the parent/Task state.
4. The parent inspects the diff/evidence. It may send `qa_request` linked by `reply_to`/`correlation_id`, naming exact missing evidence or requested changes. That request is routed to the child and can schedule a fresh child invocation under the original assignment limits.
5. The child responds with `qa_reply` and links new evidence or a blocker. The bridge can mark the QA request responded/completed as the addressed child, but this only means the request got a response.
6. The exact assigning parent records QA outcome `accepted`, `changes_requested` or `blocked` by calling `record_qa_decision` with the child assignment id, report id/revision, rationale and evidence refs. The Control Plane verifies the reviewer is the child's assigned parent, validates the expected QA revision, and appends a separate QA decision record/event linked to (but distinct from) the report/message. It rejects self-review or a mismatched report. An authorized human can record the same scoped QA outcome from the UI. Neither action accepts the overall Task, approves protected-file edits or integrates code. The child cannot accept its own report.

This gives agents an operational request/result route without a chat composer. A report is an auditable work artifact; a QA request is scoped review feedback; a reply resolves that request with evidence. If the parent lacks a validated MCP bridge, agent-to-agent routing is unavailable for that runtime and a human-authored Control Plane record is explicitly attributed to the human.

## Failure, conflict and oversight rules

- Validate that sender and recipient belong to the Task and that the sender is permitted to create the selected message kind. Bind identity from the broker-issued bridge capability; reject caller-supplied sender IDs, expired/revoked capabilities and replay outside the bound operation. Persist attempted unauthorized messages as rejected audit events without delivering them.
- Human visibility and intervention are available at every delegation depth. Parent can inspect the original assignment, full message chain, pinned context, each selected terminal, repository diffs and tool evidence.
- A message can ask a recipient to do work; it cannot approve protected operations, change policy, change authoritative architecture/product contracts, extend delegation depth, or integrate a diff.
- If task context, assignment, contract revision, recipient status, workspace head or referenced evidence changes before delivery, mark the package stale and recompile or ask the parent/human. Never silently retarget a request to a newer revision.
- Detect duplicate requests by stable message ID/correlation key. Keep separate decisions separate; two messages with similar text are not the same authorization.
- Conflicting parallel changes trigger ownership coordination and reviewer attention. Shared worktrees are scheduling convenience, not agent isolation. Prefer separate child worktrees when edits overlap or independent review is needed; the parent reconciles and integration remains per repository.
- Backpressure may delay informational messages, but must not drop durable messages, blockers, approval requests, or lifecycle events. Bounded delivery queues expose failure explicitly.
- On crash/restart, reconcile process/session and attempt records. Unknown outcomes remain `unknown`/blocked and require review; never automatically duplicate a non-idempotent command or assume delivery.
- Keep notifications compact: sender, recipient, kind, subject, status, timestamp and task. Preserve the exact message and references in context navigation. No transcript is silently summarized into canonical docs.

## Prototype capability and feasibility

The current native prototype does not yet implement agent communication. Its Rust model has durable agents/approvals/sessions and one active process session per agent; launch sends one assignment prompt to the selected repository, captures Codex JSON events or Claude output into a bounded stored tail, and has no PTY, interactive input, resume, delegation, message table, MCP bridge, scoped context package, or terminal session selector. The current read-only integration proves real Codex read/denied-write behavior in the tested host setup, but does not prove a native interactive terminal or message delivery. Claude has only been verified to fail honestly when unauthenticated. Help-only capability inspection shows Codex offers `mcp` management including a stdio server command and noninteractive `exec`; Claude documents `--mcp-config` and `--strict-mcp-config`. This is CLI-surface evidence only: neither MCP bridge has been configured or exercised from the actual AgentSpaces read-only launch. Do not infer capabilities from the planned UI or help output.

Before claiming v1 autonomous messages, run a read-only feasibility experiment for each supported CLI/version/OS: (1) attach a local stdio MCP server using only documented CLI configuration and the same read-only invocation mode; use isolated per-run adapter config and do not edit global user config; (2) issue a short-lived launch capability bound to agent/task/session/turn and verify the bridge derives sender identity from it; (3) prove cross-task, wrong-sender, wrong-recipient, stale-capability and out-of-scope reference requests are rejected; (4) send, list-deliver, acknowledge and reply between parent/child and verify event provenance plus idempotency; (5) verify only the addressed target can mark a request complete, with actor/session/turn and evidence recorded; (6) verify only the exact assigned parent can call `record_qa_decision` for that child's specific report/revision, while self-review, unrelated-parent, stale-report and invalid-evidence attempts fail; confirm that the QA outcome is separate from Task acceptance, approval and integration; (7) queue while recipient active and verify delivery at a fresh next invocation, then test cancellation/restart/uncertain outcome; (8) verify bridge calls cannot alter sandbox mode, approvals, repository scope, or integration. Report exact provider/CLI versions and unsupported modes. No writes or integration are needed for this experiment.

## Decisions requiring human approval

1. Should v1 automatically schedule a fresh recipient invocation after delivery, within an existing preauthorized assignment, or require manual resume? Recommendation: allow bounded automatic next-invocation scheduling for already-authorized work, with human pause/stop and mandatory escalation on scope/policy/context uncertainty; no live in-run injection.
2. Should v1 permit direct peer messaging or require parent/child routing? Recommendation: parent-mediated child→parent reports/questions and parent→child QA requests only; consider peer routing later after its supervision and authorization semantics are approved.
3. Which message kinds and context references are in the first schema, and how long are records/transcripts retained? Recommendation: use the small kinds listed above and follow the eventual retention/redaction policy; do not include secrets or full terminal buffers by default.
4. How should a person inspect queued messages without adding chat UI? Recommendation: compact status on the right agent selector/Agent Tree and a typed message record in existing Task/Agent details; keep the right dock as the selected native CLI terminal.
5. What native CLI surface is approved for interaction: a true PTY terminal, current one-shot JSON capture, or both as separately labeled session modes? The prototype currently proves only captured one-shot sessions; a real interactive terminal requires separate cross-platform lifecycle and security validation.

## Direct references

- `DECISIONS.md`: D-002, D-004–D-008, D-016, D-018, D-024–D-027; P-019/P-020/P-023–P-029; collaboration O-001/O-009/O-021/O-025.
- `ARCHITECTURE.md`: app-wide embedded Control Plane direction plus task-owned repository collaboration, runtime adapter and execution boundary, session state/approval protocol, context compiler, event transport, persistence and recovery sections. This is planning material, not proof those capabilities are implemented.
- `MODULE_DESIGN.md`: existing modular blueprint places control-plane state, runtime adapters, context, events and persistence in the embedded app. This proposal adds only a logical messaging/QA service API inside that existing Control Plane blueprint, plus a runtime-adapter bridge candidate; it does not propose a new daemon/process. Both documents remain planning references, not implemented behavior.
- `PACT.md`: scoped changes, approved architecture boundaries, durable provenance and honest verification.
- Earlier native-desktop run records described one-shot read-only adapter behavior and its bounds. That source tree is not included in the current application; do not treat this as CLI capability evidence.
