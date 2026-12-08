# AgentSpaces CLI architecture

Architecture proposal · 2026-12-06

AgentSpaces tracks work and approvals. Codex, Claude Code and IDE clients start agents, delegate to native children and own the conversation. Bernard is the Rust library that enforces AgentSpaces rules and owns tracker writes. The terminal and the MCP stdio command call that library in their own processes. A provider hook, when verified, can invoke a short-lived capture command that uses the same library.

## Process model

Start with **one package, a shared Bernard library and a local SQLite database**. Replace the implementation plan's one-running-Bernard assumption with one code path per operation. SQLite is the cross-process serialization boundary for tracker records. MCP stdio starts when its native client starts it and blocks on input when idle. The terminal refreshes only while open. Neither process needs the other for registration, approval polling, inspection or result submission. A provider event delivered as a hook can be captured at delivery time.

| Consideration | Initial choice |
| --- | --- |
| Startup and lifetime | Explicit workspace initialization. Native MCP connections and the terminal open existing workspaces independently. Closing the terminal releases its handles. |
| Concurrent access | Each process opens its own connection. Start with SQLite's default rollback journal, enabled foreign keys and a bounded busy timeout, initially 250 ms. Use short immediate transactions for competing writes and close read transactions before rendering. Strictly bound reads and keep Git, filesystem, client and network work outside transactions. Consider WAL with a patched SQLite version if reader/writer contention is measurable. [SQLite transactions](https://sqlite.org/lang_transaction.html) · [SQLite WAL](https://sqlite.org/wal.html) |
| Files outside SQLite | Use create-new and immutable names where possible. Serialize mutable transcript publication with a per-Run OS file lock. Keep the lock file stable and release the lock on handle close. Set a bounded lock wait and return a retryable error if needed. |
| Platform scope | Validate NTFS, APFS and a local Linux filesystem. Keep the active workspace, database and its journal on one machine in an OS-local data directory excluded from sync. Resolve explicitly named local workspace roots once when opening. A project source repository can live elsewhere. |
| Trust | Treat the current OS account and workspace configuration as the administrative boundary. Give the terminal the configured local owner identity. Apply narrower permissions to MCP operations. Processes that can write workspace files directly already have local authority. |

A persistent service could add provider push streams that need a continuous subscription, unattended delivery such as Jira retries, or a separately enforced trust boundary. It would add lifecycle management, IPC access control and recovery on three OSes. Use a persistent service only when a verified integration needs that lifecycle or measured contention justifies a single writer process. The typed Bernard entry points and SQLite schema can move behind an IPC adapter at that time. Start by moving only the operation that needs continuous work if the rest still works in-process. A daemon alone cannot grant transcript access or make a native client supply a child identity.

## Source and dependency boundaries

Cargo sets `[lib] path = "src/bernard/lib.rs"` and `[[bin]] path = "src/agentspaces/main.rs"`. No Rust files sit directly under `src/`. Both targets belong to one package. Keep the CLI dependencies from the implementation plan. Encapsulate OS behavior in the smallest adapter that needs it.

```text
src/
  agentspaces/
    main.rs
    commands.rs
    mcp/{mod.rs,protocol.rs}
    terminal/{mod.rs,overview.rs,inspect.rs}
  bernard/
    lib.rs
    model.rs
    workflow/
      mod.rs
      projects.rs
      registration.rs
      activity.rs
    store/
      mod.rs
      migrations.rs
      agents.rs
      overview.rs
    store/migrations/0001_registration.sql
    workspace/{mod.rs,files.rs}
tests/
  registration.rs
  mcp_stdio.rs
  fixtures/
```

| Location | Responsibility |
| --- | --- |
| `src/agentspaces/main.rs`, `commands.rs` | Process setup, clap arguments, explicit workspace selection and dispatch for terminal, MCP and later capture. Set up caller context and write MCP diagnostics to stderr. |
| `src/agentspaces/terminal/mod.rs`, `overview.rs`, `inspect.rs` | Event loop, screen state, overview, Task and Agent drill-down. Use typed library results. Add `approvals.rs` when decision entry lands. |
| `src/agentspaces/mcp/mod.rs`, `protocol.rs` | Bounded stdio framing, JSON-RPC lifecycle, MCP schemas and serde payloads. Translate wire requests and errors at the edge. Keep native client setup separated from request dispatch. |
| `src/bernard/lib.rs`, `model.rs` | Typed operation entry points and workspace handle. Shared IDs, states, principals and read/write data used across boundaries. Keep request-specific types with their operation until another module needs them. |
| `src/bernard/workflow/registration.rs`, `activity.rs` | Resolve Task and registration identity, validate parent or resume, reconcile scaffolding and write status. |
| `src/bernard/workflow/projects.rs` | Explicit Space, Task and worktree changes. The library exposes typed read-only overview, Task and Agent projections from the store. |
| `src/bernard/workflow/approvals.rs`, `results.rs` | Approval transitions and authority. Immutable evidence, revision validation, reviews, checks, findings and Task acceptance. Add these files with their workflows. |
| `src/bernard/store/` | `mod.rs` owns the connection policy, `migrations.rs` runs ordered schema SQL, `agents.rs` owns registration queries, and `overview.rs` owns tracker read queries. Keep SQL and row mapping here. Add feature-specific query modules when existing ones have distinct responsibilities to split. |
| `src/bernard/workspace/mod.rs`, `files.rs`, `git.rs` | Canonical roots and workspace path derivation, safe scaffold and immutable evidence file operations, argument-vector Git commands and worktree compensation. Keep logical IDs separate from path components. |
| `src/bernard/platform/mod.rs` | Small wrappers for OS file locks, safe replacement and native path comparison where required. Add Windows/Unix implementation files when standard Rust APIs need an OS-specific implementation. Keep client links at the terminal or provider edge. |
| `src/bernard/capture/mod.rs`, `transcript.rs`, `providers/<provider>.rs` | Correlate verified provider events to Runs, normalize bounded events, publish capped transcript files and expose paged reads. Add this subtree with the first verified source. |
| `tests/registration.rs`, `mcp_stdio.rs`, `fixtures/` | Library tests against a temporary disk workspace and an external binary MCP fixture. Add evidence, approval and capture tests when their flows land. Keep small parsing tests beside the code. |

The binary depends on Bernard. Bernard operations depend on model, store and the workspace or capture adapter they need. Store depends on model and SQLite. Filesystem adapters take paths and return results without accessing SQLite. A workflow can coordinate several adapters. Neither the terminal nor MCP imports store internals. Use concrete functions and typed inputs. Introduce an interface at an adapter boundary when a second implementation or a genuine test seam needs it.

Port only the proven patterns from the earlier desktop experiment when needed: parameterized Task persistence, argument-vector worktree creation and rollback, bounded MCP frame reading and caller validation. Adapt the handshake and fixtures to the supported provider connection. The old Tauri commands, inbox, process supervisor, captured output and desktop database reflected an earlier product and are not included in this tree. Keep the CLI workspace schema independent.

## Workspace identity and registration

- One workspace has an explicit configured root and its own database. Use opaque randomly generated IDs and unique lowercase folder slugs. Resolve Space by ID or unique slug, then Task by ID or slug within that Space. A repo-free Task is a normal Task. A client integration that can attest its working directory may supply an unambiguous match to a registered worktree, using canonical paths and ancestor checks. A Space folder alone identifies the Space. Conflicting supplied and derived references fail with an actionable error. Generic MCP cannot infer a native client's actual working directory from its own process.
- The startup rule in the native client tells the agent to read `instructions/PACT.md`, `instructions/WORKFLOW.md` and `instructions/DOCS.md` first, including when the Task is unknown. Return those paths, plus the Task and role references, in the registration response. If an integration cannot observe the PACT read, record what validation actually saw. Registration requires resolved Space and Task, a short activity summary and the parent Agent ID for a child.
- A provider-native session reference is a display locator. Use provider, surface and an integration-attested identity (including a native child discriminator where necessary) as a retry key only after verifying the integration's uniqueness and provenance. Generic MCP tool arguments are self-reported. For a generic client, require a high-entropy, caller-held registration secret, stable across retries of the intended Run. The trusted launcher or integration should supply and retain it through normal supported configuration. The MCP process can retain a generated secret across retries on its own connection, but restarting that process requires the caller to present its retained secret or verified binding. Surface that limit in the acceptance evidence. A parent session reference reused by children cannot identify those children.
- Store only a domain-separated hash of the generic secret. Bind the in-process MCP connection to the resulting Run and authorize later requests from that binding. A verified provider identity can rebind through its verified integration. A generic caller that reconnects presents its retained secret to recover the same Run. Separate process environment or a private local credential file can carry secrets where supported. Exclude them from transcripts, status, command arguments and handoffs. A bridge that serves several logical callers must establish a principal for each call rather than sharing its first connection binding. Treat unverified multiplexing as an integration gap.
- A top-level registration creates an Agent and Run. A child registration uses the same operation, checks the parent is ready and belongs to the same Task, and reserves its own IDs. Record the relationship as caller-reported after those checks. Record it as provider-attested only when the integration can verify it. Parent ID and Task references grant no authority. If a child lacks direct MCP access, the parent can describe it as pending in tracker activity. An Agent role supplies guidance. The local owner establishes any review eligibility.
- Starting a new Run for an existing Agent is an explicit resume, with a new retry identity and proof of the prior Agent's authority through a previous Run credential, attested identity or local owner handoff. An Agent ID alone grants no authority. Old Runs keep their own capture and evidence. The new Run uses the same agent-authored files. A retry of an earlier registration returns its original Run and leaves the current Run unchanged. Registration retry keys are bound to Task, Agent or parent intent as applicable. Report a conflict on mismatch. Initial activity is written once and subsequent activity uses its own operation.

### Registration and recovery

1. Open an immediate transaction. Resolve the Task, validate the caller, parent and optional resume, then look up the retry identity. Reserve Agent and Run IDs with provisioning state when absent. Competing transactions see the committed reservation after acquiring the write lock, or return a retryable busy error. Commit before touching files.
2. Derive the agent directory from the tracked Space, Task and ancestor IDs. Create missing directories and open `ASSIGNMENT.md`, `TODO.md` and `MEMORY.md` with exclusively new, zero-byte creation. An existing ordinary file is success. Reject symlinks, junctions and unexpected path types on owned paths, and keep resolved paths inside the canonical workspace. Return a retryable provisioning error for permissions or I/O failures. The same workspace owner can alter its files, so these checks protect against accidental escape and untrusted path inputs within the local trust model.
3. In a second short transaction, mark the reservation ready and publish its first activity. Promote it to current Run only if its reserved sequence is newer than the current ready Run. Normal writes and overview use ready records only. Commit before returning Agent and Run IDs, paths and context. Concurrent retries share IDs and cooperate through create-new and a conditional ready transition. A crash between transactions is recovered by repeating the same registration. Preserve contents on every retry. If a ready record later loses its files, return a workspace-integrity error and let an explicit repair recreate missing files with owner knowledge.

Agents author the three returned files under their native session's ordinary workspace permissions. Bernard never takes over their content. Space and Task briefs stay in workspace Markdown and linked repository docs.

A workspace created before a new universal instruction file existed installs it by re-running `agentspaces init`. The writer adds missing files without overwriting author content, so the upgrade is additive. Registration validates the universal files and returns a workspace-integrity error if one is missing, rather than silently running with a partial constitution.

## SQLite records

Use discrete typed columns for keys, timestamps and states. Times are integer UTC milliseconds. Stable text IDs are primary keys unless specified. SQLite checks enforce enum choices, paired nullable fields and required reasons. Transactions enforce authority and cross-row lifecycle rules. Composite foreign keys enforce same-Task relationships where two independently supplied identifiers meet. Add corresponding `UNIQUE(task_id,id)` or `UNIQUE(agent_id,id)` parent keys for those foreign keys. Use restrictive deletion for live audit records. Initial mutations archive or supersede records through explicit operations.

### Migration 0001 · Registration and activity

| Table | Proposed fields, keys and constraints |
| --- | --- |
| `spaces` | `id, slug UNIQUE, title, created_at, archived_at?`. Relative Space folder derived from the slug. Freeze slugs after provisioning. |
| `tasks` | `id, space_id → spaces, slug, title, kind, created_at, archived_at?`. Unique `(space_id,slug)`. Kind is delivery or discovery. Criteria are stable keys in the authoritative Task brief. Snapshot reviewed criterion text on submission. |
| `agents` | `id, task_id → tasks, parent_agent_id?, role, created_at, ready_at?, current_run_id?, archived_at?`. Same-Task parent FK, no self-parent or reparenting. Current Run references a Run of this Agent. Parent must already be ready so new children cannot introduce cycles. Role records local assignment guidance. |
| `runs` | `id, agent_id → agents, sequence, retry_key_hash? UNIQUE, verified_identity? UNIQUE, provider, surface, native_session_ref?, parent_link_source?, initial_activity, started_at, ready_at?, status, status_reason?, activity_version, last_activity_at?, last_activity_source?, last_activity_summary?`. Unique `(agent_id,sequence)`. Require at least one retry identity. Normalize attested identity with provider, surface and client-specific scope before storing. Status is registered, working, blocked or completed as explicitly reported. Blocked requires a reason. Capture availability is independent. |

### Migration 0002 · Repositories and approvals

| Table | Proposed fields, keys and constraints |
| --- | --- |
| `task_repositories` | `id, task_id → tasks, slug, canonical_source_path`. Unique `(task_id,slug)` and `(task_id,canonical_source_path)` after OS-aware canonical comparison. One attachment per source in a Task. |
| `worktrees` | `id, task_repository_id → task_repositories, name, relative_path, branch?, created_at`. Unique `(task_repository_id,name)` and workspace-relative path. Use `primary` for the first worktree when created. Resolve branch or detached revision against the live checkout when needed. |
| `approvals` | `id, task_id → tasks, requester_run_id → runs, request_key, owner_key, decision_type, scope, rationale, created_at, resolved_at?, resolved_by?, decision?, decision_reason?, supersedes_id?`. Unique `(requester_run_id,request_key)`. Scope is an immutable typed payload with explicit criterion keys and candidate ID where applicable. The operation validates requester and references against the Task. Resolution fields are atomic and decisions are approve or reject. Use a new request for changed scope or reversal and retain the prior decision. A same-Task supersedes FK and uniqueness of the predecessor prevent branching replacements. |

### Migration 0003 · Exact evidence and review

Add `agents.review_eligible`, false by default and owner-managed. Enable candidate-scoped approvals when submissions are available.

| Table | Proposed fields, keys and constraints |
| --- | --- |
| `submissions` | `id, task_id → tasks, submitted_by_run_id → runs, request_key, title, criteria_snapshot_json, submitted_at`. Unique `(submitted_by_run_id,request_key)`. Require at least one exact target at publication. Take immutable criterion-key and text snapshots. Keep old submissions. |
| `submission_targets` | `id, task_id, submission_id, task_repository_id, kind, base_oid, head_oid?, patch_sha256, patch_path`. Same-Task FKs to submission and attachment. Unique `(submission_id,task_repository_id)`. Kind is commit or immutable patch. Commit records full canonical base and head object IDs. Immutable patch records the base, digest and content. |
| `checks` | `id, target_id → submission_targets, checked_by_run_id → runs, request_key, criterion_key, name, outcome, evidence_path?, evidence_sha256?, detail, checked_at`. Unique `(checked_by_run_id,request_key)`. Outcomes pass, fail or incomplete. Bind each check to the target actually tested. Evidence path and digest are paired. |
| `reviews` | `id, submission_id → submissions, reviewer_run_id → runs, request_key, kind, verdict, rationale, reviewed_at`. Unique `(reviewer_run_id,request_key)`. Kind is review or parent QA. Verdict is accepted or changes requested. Verify same Task and eligibility, and require direct registered parent authority for parent QA. Preserve all reviews. |
| `findings` | `id, target_id → submission_targets, opened_by_run_id → runs, request_key, criterion_key, description, evidence, proposed_fix?, created_at`. Unique `(opened_by_run_id,request_key)`. Find the opening revision through the immutable target. Show open findings until verification. |
| `finding_verifications` | `id, finding_id → findings, verified_target_id → submission_targets, verified_by_run_id → runs, request_key, outcome, evidence, verified_at`. Unique `(verified_by_run_id,request_key)`. Same Task, repository and matching criterion required. Outcomes fixed or still present. Preserve each revision-specific verification. |
| `task_acceptances` | `id, task_id, submission_id, decided_by, request_key, decision, rationale, decided_at`. Same-Task submission FK and unique `(decided_by,request_key)`. Append owner acceptance or reopening. A later acceptance names its own candidate. Git integration occurs separately in the repository. |

### Migration 0004 · Verified capture

| Table | Proposed fields, keys and constraints |
| --- | --- |
| `run_capture` | `run_id PK → runs, source, state, coverage, last_captured_at?, detail?, source_cursor?`. State is available, partial or unavailable. No verified source defaults to unavailable. The cursor is a reconciliation aid for a verified adapter and never evidence of transcript content by itself. |

Version the workspace with `PRAGMA user_version` and forward-only transactional migrations. Explicit init creates the database and installs the workspace instructions. Apply upgrades through an explicit command with tools closed, taking the necessary schema lock. Runtime checks the supported version and stops on a mismatch. A failed migration rolls back to the preceding version. An old workspace import would be an explicit operation with its own evidence rules.

### Mutations and queries

| Entry point | Owner and write scope |
| --- | --- |
| Local terminal and workspace commands | Configured local owner creates and archives Spaces and Tasks, attaches repositories, creates worktrees, provisions authorized resumes, resolves assigned approvals and accepts or reopens submitted work. Keep workspace configuration private to the OS user. |
| MCP | A configured caller registers, then its ready Run checks in, requests and reads scoped approvals, submits and reviews evidence when authorized. Resolve approval owner against the configured local owner in the first slice. Permit history reads only within its Task scope. Older Runs may read their outstanding approval and their own results. The current Run alone can replace the Agent's latest activity. Agents have access to workspace files through the host's ordinary permissions. |
| Capture | A configured verified adapter accepts events for the Run it can correlate, writes that Run's transcript and updates capture metadata. It cannot infer working, blocked or completion from a generic transcript line. |

Keep the latest structured signal on each Run. Each approval request or submission writes its latest Run signal in the same transaction. A local decision remains visible from approvals regardless of the latest signal. Use server receipt time for tracker ordering and retain provider event time in capture evidence. Each durable MCP creation uses a caller-scoped request key, and a retry returns the prior operation if its normalized payload matches. Reused keys with different payloads fail. Status updates compare and increment `activity_version`, so a delayed duplicate cannot overwrite newer state. A caller that receives a stale-version error reads back current state before retrying. Structured history lives in approvals, submitted results and reviews, with provider transcript retention separately capped.

- **Overview.** Page ready current Runs by `(last_activity_at,id)` descending, joining Agent, Task and Space. Add one partial index on ready Runs in that order. Filter archived Spaces, Tasks and Agents. Return explicit state, source, summary and age. Join or batch-query pending approvals for the page. Use the same ready-Run query for Space-filtered views until measured selectivity requires another index. Render a child's parent breadcrumb if its parent falls outside the page. Quiet is display-time elapsed inactivity. A pending approval is a separate signal and never erases a blocked reason.
- **Task and Agent detail.** Use primary keys and scoped slug uniqueness for lookup, `agents(task_id,id)` for Task lists, unique `runs(agent_id,sequence)` for Run history and `submissions(task_id,submitted_at,id)` for submission pages. Show the latest Task signals from its Agents and current approvals and results.
- **Approval list and detail.** Use a partial index on `approvals(owner_key,created_at,id)` where unresolved. Add `approvals(task_id,created_at,id)` for Task history and a partial requester index for overview pending indicators. Use the primary key and scope checks for MCP decision reads. Resolve with an atomic update where the assigned owner matches and resolution is empty. The first conflicting decision wins. A retry of the same decision returns the stored result.
- **Evidence detail.** Use the target's unique submission index and indexes on `checks(target_id)`, `reviews(submission_id,reviewed_at,id)`, `findings(target_id)`, `finding_verifications(finding_id,verified_at,id)` and `task_acceptances(task_id,decided_at,id)`. Add these with their query. Fetch children for a selected submission or finding, and show the latest owner decision per Task. Transcript detail is a filesystem read for the selected Run. There is no transcript full-text index.

Whole-Task and evidence pages use bounded page sizes. Measure overview query plans on a representative workspace before adding denormalized projections. Use typed busy and conflict errors and allow the client to retry safe operations with the same identity or key.

For example, a new Run shows **Registered**. A check-in can report **Working** with “Running authorization checks.” A later report can set **Blocked** with “Awaiting test credentials.” As the signal ages, show its age and the blocked reason. A stale working signal can display **Quiet** while inspection still shows the last report and its source.

## Exact evidence and bounded capture

Generate a submission's diff against an explicit base and full immutable Git object IDs, with generic Git revision expressions resolved before publication. Use the attached repository and verified worktree path. Disable external diff drivers for captured evidence and pass arguments separately. Preserve the exact rendered patch bytes under the Task's evidence directory with a digest, including when the submission points to a commit. Record an immutable patch directly when there is no committed head. An appropriate base and digest are still required. Enforce an explicit input bound and return an error on an oversized submission. Never label a truncated patch as exact. Publish the validated evidence files before their SQLite references, using content-addressed names and create-new or atomic publication. A failed DB write can leave an unreferenced blob, which a retry can reuse. Leave cleanup to an explicit maintenance action once needed. On display, read and hash the same bytes that are rendered. Missing evidence or a mismatch surfaces as an error. The live worktree opens separately by explicit user action.

A result names its Task criteria, one or more immutable targets and their available checks. A renderer may page the retained diff but preserves the full patch. Reviews bind to the immutable submission, findings to their exact target, and later checks or resolution verifications to the target actually examined. Workspace and Git changes leave earlier evidence intact. A changed approval references the previous decision and affected criterion keys. The Task view flags accepted or reviewed work whose criteria intersect that changed scope. Human Task acceptance, review, parent QA and Git integration each retain their own provenance.

Keep each Run's transcript in its own `transcript.jsonl` under the workspace layout. Start with a proposal of 2 MiB retained per Run and at most 16 KiB per normalized event, with explicit coverage markers for omitted or evicted events. Accept only a provider source that can be linked to that Run. Keep allowlisted event fields, timestamps, origin, and provider event IDs or source offsets when supported. Drop secret-bearing or unsupported fields before writing. Avoid arbitrary provider directory scans and terminal screen scraping.

For an initial supported source, lock one Run, read its capped stream, deduplicate the bounded batch, retain complete most recent records that fit the cap, and publish by same-directory atomic replacement. On platforms where replacement requires cooperation from readers, take the same lock for the bounded read and release it before rendering. Retain a provider cursor or replay watermark in the published stream when available so a process crash between replacement and the SQL metadata update does not duplicate capture on retry. Treat the file as authority for retained content and reconcile metadata from it after interruption. Show source, coverage and latest event from the actually available file. A source incapable of stable event correlation or complete coverage can only claim the verified subset. There is no continuous backfill after the provider stops delivering hooks unless a later adapter adds one. A per-Run cap does not bound total disk use across retained Runs. Add workspace retention after real usage provides a basis and keep it independent of Task evidence.

## Flow traces

| Flow | Trace and result |
| --- | --- |
| Top-level registration | User opens a Space or its registered worktree in the native client → agent reads PACT and resolves or asks for the Task there → `register_agent` passes Space, Task, activity and retry identity → Bernard reserves IDs, creates three empty files and publishes a ready Run → the agent writes assignment and TODO before Task work. A repeat returns the same IDs and preserves edits. |
| Native child registration | Parent spawns a child in its own client → child receives parent ID, Space, Task and narrow assignment → child reads PACT and invokes MCP itself → Bernard validates the ready same-Task parent and creates a distinct Agent and Run → overview shows the registered relationship. Pending activity alone cannot promote the child. |
| Approval | Agent MCP creates a scoped request with an owner → terminal reads that pending approval → owner decides, committing actor and reason → agent reads the stored decision with the same request ID and continues in its own conversation. A superseding request retains the original evidence. |
| Review | Agent MCP submits exact base and target → Bernard retains a digest-verified patch and records the immutable submission → reviewer opens that diff and records checks, findings and verdict → owner may separately accept the Task. Later worktree edits do not move a review target. |
| Overview and transcript | Terminal reads the ready Run page and pending approvals → user opens an Agent and selects a Run → bounded transcript reader shows the retained provider events or the recorded gap with native session reference → user continues in the native client even after the terminal closes. |

## First implementation slice

| Change | Deliverable |
| --- | --- |
| Root Cargo files and binary entry paths | Create the package and wire explicit workspace initialization, stdio MCP and a minimal terminal overview and detail. |
| Bernard model, projects, registration, activity and store | Version the database, create a repo-free Task, resolve scoped references, authorize direct registration and retries, and expose a ready projection. |
| Workspace files and instruction resources | Derive canonical directories, create empty Agent files, and verify the PACT-first startup guidance with real provider configuration. Reuse bundled PACT and role guidance. |
| MCP protocol and fixture tests | Exercise frame bounds and typed requests. Prove wrong-Task rejection, duplicate and concurrent registrations, independent ready parent and child, restart with retained identity, newer Run on explicit resume and interruption between directory creation and ready publication. Seed agent-written content between retries and verify preservation. |
| Next acceptance increments | Add approvals and exact evidence against one attached Git fixture. Then validate capture from one actual provider source. Broaden only after recording a real native CLI start and child registration separately. |

Measure the disk-backed fixtures on Windows, macOS and Linux, then record actual provider and surface evidence separately for PACT read, registration, child MCP access, file authorship, capture and native session continuity after terminal close. For resource verification use a modest reference workspace, for example 10 Spaces, 100 Tasks and 500 Runs, and time repeated overview and detail loads while an MCP process writes. Measure tracker-only idle CPU and memory with terminal and MCP idle, then with terminal closed. Report platform, fixture size, refresh period, and median and p95 timings. Use the plan's initial targets of under 1% of one core while idle, under 64 MiB combined idle tracker memory, and under 150 ms p95 for local detail. Collect filesystem failure and SQLite contention behavior before considering a daemon or projection cache.

Keep IPC, continuous capture subscriptions, Jira delivery, legacy import, provider-specific deep links and broad installer integration outside the first registration slice. Verify each later capability with its own integration evidence. [Product specification](CLI_PRODUCT_SPEC.md) · [Implementation plan](CLI_IMPLEMENTATION_PLAN.md) · [Terminal workflows](../design/terminal/WORKFLOWS.md)
