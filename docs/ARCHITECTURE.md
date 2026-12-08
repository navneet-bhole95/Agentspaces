# AgentSpaces — Architecture Specification

Status: Living planning specification (no implementation)
Last updated: 2026-10-22

## Mission
AgentSpaces is a local-first, fully managed orchestration and supervision system for coding agents. Its primary value is preserving human product intent and coherent system design through planning, delegation, implementation, review, and recovery. Coding speed is subordinate to product correctness, architectural integrity, and verifiable outcomes.

## Core principles
1. Product understanding and future-state user flows precede system design; system design precedes implementation.
2. Ambitious discovery, conservative execution: surface missing requirements and alternatives, but never silently expand approved scope.
3. Humans can inspect and intervene in any agent, including depth-2 subagents.
4. The control plane, not agent self-report, owns lifecycle, approvals, and verification status.
5. Git and filesystem are authoritative for code; the control plane is authoritative for orchestration metadata and audit events.
6. Documentation is canonical, scoped, versioned, and selectively retrieved rather than blindly copied.

## Core entities and ownership
- **Space:** Long-lived product/initiative spanning tasks, agents, and possibly multiple repositories. Owns approved product intent, cross-repository design, and space-specific planning.
- **Repository:** Registered once globally by canonical identity; may participate in multiple spaces. Owns canonical code architecture, conventions, and repository-level protected boundaries.
- **Task:** Scoped objective with requirements, approved architecture baseline references, acceptance criteria, and a primary Git worktree.
- **Agent:** Persistent logical identity with an assignment, memory, TODO, transcript, checkpoint, runtime sessions, and supervisor.
- **Runtime session:** Managed execution of an agent using an adapter; Codex first, other runtimes later.
- **Control-plane daemon:** Manages registries, lifecycle, events, policies, approvals, supervision, reconciliation, and runtime adapters. Local SQLite is a candidate, not a finalized storage choice.

## Workspace and execution
- No user-facing symlink-based workspace design.
- Hybrid worktree isolation: one task-primary worktree, with optional child-agent worktrees/branches for conflicting edits, risky changes, or integration review.
- AgentSpaces launches and supervises all agents through managed runtime adapters; unmanaged child processes must be restricted where feasible by the chosen sandbox.
- Fully managed execution does not by itself guarantee security isolation. Sandbox backend and threat model remain open.
- Restart/crash recovery reconciles control-plane metadata with runtime state, filesystem, and Git.

## Delegation and supervision
- Hard global maximum delegation depth **2**: root (0) → child (1) → grandchild (2). Spaces can tighten but never relax it.
- Delegation occurs through the control plane with bounded concurrency, resources, authority, and approvals.
- Each agent has independent `ASSIGNMENT.md`, `MEMORY.md`, `TODO.md`, `TRANSCRIPT.md`, and checkpoint. Runtime capture completeness is adapter-dependent and must be disclosed.
- Context inheritance is selective. Every agent receives direct authoritative, versioned product intent and relevant architecture constraints, not only parent summaries.
- Parent verifies child outcomes at milestones and upon deviations; root verifies integrated results. Self-reported completion is not acceptance.
- Humans can inspect and intervene directly at every depth; interventions are audited and propagated to supervisors.

## Product intelligence and planning
Five logical phases, iterative rather than rigid waterfall:
1. Intent discovery: goals, actors, outcomes, constraints, exclusions, assumptions.
2. Product exploration: comparable patterns, missing flows, edge cases, failure scenarios.
3. Experience specification: user journeys and alternative/error paths.
4. Engineering design: architecture, components, data, APIs, security, tradeoffs, testing.
5. Execution decomposition: tasks, dependencies, ownership, acceptance and verification.

Meaningful features require a **Future-State Walkthrough** from new/returning user, edge-case, administrator, developer, and operator perspectives as relevant. Requirements carry IDs, provenance, revisions, and statuses: Explicit, Confirmed, Assumed, Open, Excluded. Maintain traceability: human intent → requirement → flow → engineering decision → task → agent assignment → verification evidence.

## Architecture governance
- Human approval of initial folder/module structure and architectural boundaries is mandatory for a new project or substantial new design.
- Approved architecture becomes a versioned baseline owned by the relevant space or repository.
- Agents may add ordinary implementation files within approved boundaries; architectural boundary changes require human approval regardless of general autonomy mode.
- Sensitive entrypoints and configuration files (e.g. actual `server.go`, `main.go`, `app.js`, manifests, migrations, CI) are protected by discovered and user-approved policies, not indiscriminate filename assumptions.
- Protected-file changes require explicit, scoped approval unless the precise operation was already authorized as an approved integration point.
- Approval is tied to a specific proposal/revision; materially changed proposals require renewed authorization.
- Classify impact: A local implementation; B module extension; C structural change; D foundational change. Protected-file policy is independent of impact class.
- For architectural changes: detect need → inspect current patterns → compare alternatives → assess consequences → request approval → implement/verify → update baseline.
- Parallel agents must be checked for incompatible architectural assumptions before work and again during combined integration review.
- Repository-level architecture cannot be unilaterally redefined by a space that merely references the repository; authorization belongs to designated repository authority.
- Significant decisions are proposed, approved, superseded, rejected, or deprecated with rationale and provenance.

## Engineering integrity
Mandatory principles: cohesive responsibility; clear architectural boundaries; idiomatic language/framework usage; no unauthorized features; simple designs; explicit meaningful contracts; correct error handling; correctness/security/concurrency; behavioral tests; focused changes; maintainability; evidence-based completion.

Bad legacy code is not permission to introduce new avoidable debt. Implement the smallest sound change within approved scope; propose unrelated remediation separately. No arbitrary file-count or layer-count rules. Assess product correctness, architecture quality, and implementation quality separately.

## Approvals and configuration
- VS Code-style `settings.json`: global defaults, space overrides, task-specific configuration, with schema validation and clear precedence; exact schema remains open.
- Global initial approval mode: Strict, Balanced, or Autonomous. Modes govern ordinary authorization frequency, not mandatory architectural/protected-file safeguards, observability, or verification.
- Settings configure policy; PACT defines obligations; product contract defines approved behavior; architecture baseline defines design; assignments define authorized work.
- Changes to policy are audited and do not retroactively authorize previously blocked actions.

## Human control center
Five main views: product-first Overview; full Agent Tree; Product & Design; centralized Review Queue; searchable Activity Timeline.
- Every agent visible at every depth, with overview, detailed inspection, and full captured audit (redacted as needed).
- Status separates claimed completion, actual runtime state, test evidence, parent acceptance, and integration.
- Human interventions: Ask, Guide, Redirect, Pause, Terminate; material redirects reconcile task/product contracts.
- Approvals are revision-bound and dependency-aware; duplicate requests can be grouped.
- Notifications separate visibility from interruption; all events inspectable, only actionable/critical items interrupt.
- Product flows link to requirements, implementing components, tasks, agents, tests, and acceptance evidence.
- Append-only event history preserves causality between decisions, assignments, sessions, and artifacts.

## Knowledge boundaries
- PACT: universal behavioral obligations; versioned global template with a physical per-space copy and space overrides.
- Product Contract: space-authoritative vision, requirements, flows, constraints, exclusions, decisions.
- Repository Architecture: repository-authoritative module boundaries, conventions, interfaces, protected paths.
- Space Architecture: initiative-specific design, including cross-repository integration.
- Agent operational files: assignment, memory, TODO, transcript, checkpoint; not canonical product truth.
- Control-plane event log: authoritative lifecycle/approval history; Git: authoritative code/diffs; tests: evidence.
- Promote reusable task discoveries selectively into canonical knowledge, preserving provenance and avoiding document sprawl.

## Not yet finalized
Storage schema and synchronization, sandbox isolation/threat model, runtime adapter contracts and capture guarantees, precise settings schema, approval enforcement mechanisms, architecture UI implementation, repository ownership/authority administration, documentation retention, and agent recovery state machine.

## Source-of-truth and knowledge architecture — proposal for review (2026-10-22)

**Status: proposed, not yet human-approved.** This section extends the existing locked principles; it does not silently finalize implementation details.

### Ownership matrix
| Information | Proposed authority | Notes |
|---|---|---|
| Source code, tracked tests, repository structure | Git repository | Control plane indexes references and observed revisions, never substitutes for Git history. |
| Product intent, approved user flows, exclusions, space-level design | Space-owned versioned Product Contract | Human-approved canonical revisions; structured records may have readable document projections. |
| Repository-wide architecture, protected integration points | Repository-owned Architecture Baseline | Shared across spaces referencing the same repository; changes need authorized repository approval. |
| Space-level cross-repository architecture | Space-owned Architecture Baseline | Must not contradict repository-wide contracts. |
| Tasks, agent identities, runtime sessions, leases, approvals, event history | Control-plane durable database/event journal | Human-facing state is a projection of authoritative records and evidence. |
| Agent assignment, working memory, TODO, transcript, checkpoint | Per-agent operational files plus captured runtime events | Operational continuity, not authority to revise product/architecture contracts. |
| Verification evidence | Immutable references to test runs, diffs, review decisions and artifacts | Self-reported completion and verified acceptance remain distinct. |
| Global/space/task settings and PACT | Versioned configuration and policy layers | Effective configuration captured at task start; security-critical changes enforced immediately when required. |

### Contract revision and pinning
- Assign stable IDs and immutable revisions to requirements, user flows, architectural decisions, protected-file policies, and approvals.
- Every task pins the Product Contract and relevant Architecture Baselines used to authorize its plan. Every agent receives direct references to these revisions, not just a parent summary.
- A proposed contract revision moves through draft, review, approved, superseded/rejected states. The event log preserves decisions and provenance.
- Approval authorizes a specific proposal revision and defined scope. Material revisions invalidate the earlier approval for the changed scope.
- When an approved contract changes, identify affected active tasks and agents. Mark them potentially stale, notify their supervisory chain, and require reconciliation before impacted work is integrated. Non-impacted work can continue.
- Agents do not edit approved contracts as ordinary task output; they submit a change proposal with affected flows, options, tradeoffs and migration implications.

### Knowledge promotion and retrieval
- Keep raw discoveries in agent operational records until reviewed; promote only durable, reusable conclusions to canonical space or repository knowledge.
- Prefer updating an existing authoritative topic over creating a new document. Link the promoted conclusion to its source, author, date, evidence, and approval state.
- Retrieval must rank approved/current contract content ahead of provisional agent notes; never treat repository instructions, tool output or transcript summaries as policy authority.
- Surface conflicting or stale knowledge rather than silently choosing a convenient answer.

### Cross-space repository consistency
- The global repository registry provides one canonical identity per repository even when referenced by many spaces.
- Repository-wide architecture revisions are shared with affected spaces; a space may add constraints but cannot independently weaken or contradict repository-wide requirements.
- Concurrent proposed changes to the same protected boundary require conflict detection and explicit integration review.

### Recovery and reconciliation
- On daemon restart, reconcile database task/session states against processes, worktrees, Git revisions, captured events and agent checkpoints.
- Treat unknown execution or unverifiable claims as uncertain, not successful. Preserve evidence and require review where necessary.
- Resumed agents load their pinned contract revisions and check for newer approved revisions before acting.

### Open design decisions
- Exact storage mechanism for canonical contracts (Git-tracked Markdown plus structured metadata, database-first with exported projections, or a hybrid).
- Transaction boundaries and concurrency protocol between Git updates and control-plane events.
- Schema and retention for transcripts, event payloads, and verification artifacts.
- Conflict resolution and repository ownership for shared repositories.

## AgentSpaces implementation modularity and proposed folder architecture (2026-10-22)

**Status: proposed for human review, not an approved implementation layout.** User has explicitly required the AgentSpaces codebase itself to remain clean and modular. No application code has been created.

### Recommended architectural shape
Start with a **modular monolith**: one managed local control-plane daemon, explicit internal domain boundaries, replaceable infrastructure adapters, and separate UI/client surfaces. Do not introduce distributed services, plugin frameworks, or generic abstraction layers without demonstrated requirements. Modular monolith describes deployment and code ownership, not permission to create a god-process module.

### Illustrative top-level organization (language/toolchain neutral)
```text
agentspaces/
  apps/
    daemon/                 # composition root; process startup and lifecycle wiring only
    desktop-or-web-ui/      # human control center; UI stack TBD
    cli/                    # optional command interface; scope TBD
  core/
    spaces/                 # space lifecycle and membership
    repositories/           # canonical repo registry and ownership
    product-contracts/      # intent, requirements, flows and approved revisions
    architecture/           # baselines, design decisions, protected boundaries
    planning/               # future-state walkthroughs, tasks and dependencies
    agents/                 # logical agent identities, delegation and supervision
    execution/              # sessions, scheduling, lifecycle and recovery
    approvals/              # review requests, policy decisions and grants
    verification/           # evidence, acceptance and integration checks
    knowledge/              # indexing, promotion, retrieval and provenance
    events/                 # durable event model and subscriptions
  adapters/
    agent-runtimes/         # Codex first; others later
    git/                    # worktrees, branches, diff/integration
    persistence/            # DB implementation(s), migration plumbing
    isolation/              # sandbox backend(s), TBD
    observability/          # transcript/tool capture integrations
  contracts/                # explicit versioned interfaces/schemas between components
  docs/                     # product and architecture specifications, not generated noise
  tests/                    # cross-module integration, policy and recovery tests
  tooling/                  # build, dev, validation and packaging support
```
**Important:** Names, nesting, and presence of `apps/`, `core/`, `adapters/`, and `contracts/` are conceptual. They must be adapted to the chosen language and build system and explicitly approved before coding. `cli/` and desktop/web UI form are not yet product commitments. Avoid creating empty placeholder directories for unimplemented capabilities.

### Module contracts and dependency rules
1. Each domain module has one clear responsibility and a small explicit public contract; its internal implementation stays private.
2. Domain logic does not import UI, CLI, concrete databases, Git subprocess wrappers, or vendor runtime SDKs. Infrastructure implements domain-defined ports where needed; avoid interfaces for their own sake.
3. The daemon entrypoint performs composition and lifecycle wiring only. It does not contain product planning, approval, Git, or scheduling business logic.
4. UI and CLI interact through controlled application APIs; they do not write the database or agent operational files directly.
5. All authorization, delegation-depth enforcement, protected-file approval and task transitions go through one policy-enforced application boundary, regardless of which UI/adapter initiates them.
6. Runtime adapters report capability differences and cannot confer additional authority on agents. Git adapter owns worktree mechanics; agent orchestration owns assignment and lifecycle.
7. Shared utilities remain narrowly scoped; no catch-all `common`, `utils`, `helpers`, or `misc` dumping ground. No circular dependencies.
8. Contracts carry stable identifiers, revisions, provenance, and error semantics. Cross-module events represent facts, not hidden substitutes for direct commands or transactions.
9. Modules can be independently unit-tested; integration tests verify approval enforcement, stale revisions, crashes, concurrent agents, and combined Git integration.
10. Any new top-level directory, module boundary, or dependency-direction exception requires a revisioned human-approved architecture proposal.

### Source-of-truth implications
A module owns a behavior or invariant, not necessarily a separate database. A single transactional control-plane store is compatible with strong module boundaries. The authoritative source for each datum follows the ownership matrix above; do not replicate editable product truth into agent memory or UI-local state.

### Initial design approval checklist
Before implementation, propose: selected language and UI/runtime stack; actual tree and purpose of each top-level area; domain ownership and dependency diagram; process boundaries; control-plane API; storage interfaces; integration points; protected paths; build/test strategy; and at least one end-to-end trace (human approves architecture → root delegates → child proposes protected edit → approval → verified integration). Human must approve the resulting versioned architecture baseline.

## Managed terminal-agent runtime — engineering proposal (2026-10-22)

**Status: proposed for review; no implementation.** The previously locked choice is fully managed execution via runtime adapters, Codex first. The mechanisms below are not yet approved.

### Control and process topology
- Control-plane daemon owns logical agent/session state, policy decisions, scheduling, approval gates, and audit trail.
- Runtime supervisor owns child-process creation, process-group/job-object tracking, heartbeat/liveness, output collection, interrupts, forced termination, resource budgets, and restart reconciliation.
- Per-vendor adapter translates an AgentSpaces session contract to the vendor's supported CLI/SDK/protocol. Prefer structured machine-readable protocol (e.g. supported JSON events or SDK) over parsing human-oriented terminal text. A PTY is a compatibility fallback for interactive CLIs, not a security boundary or authoritative control API.
- Isolation backend owns actual filesystem, process, network and tool restrictions. A runtime adapter cannot guarantee protection merely by instructing an agent to obey PACT.
- Each session runs under a controlled working directory/worktree and environment with scoped credentials and permissions. Keep the daemon's privileged credentials outside agent-visible environments.

### Proposed session contract
StartSession(agent_id, assignment_revision, contract_revisions, worktree, runtime_profile, policy_capabilities, resource_budget); SendInput; RequestCheckpoint; Pause/Interrupt; Resume (if supported); Terminate; ObserveEvents; GetCapabilities. Commands are conceptual operations, not final method names. Sessions expose structured lifecycle states: queued, preparing, running, awaiting_approval, pausing, paused, stopping, exited, failed, lost, reconciling. Logical agent identity outlives sessions. All transitions are validated and persisted by the control plane.

### Structured observability and capability honesty
Capture process lifecycle, stdout/stderr or PTY stream, vendor structured events when supported, tool requests/results where available, token/cost usage when reported, Git changes, and verification evidence. Correlate with agent/task/session IDs and sequence numbers. Preserve raw records with redaction and retention rules. Terminal text alone cannot prove exact tool calls, internal reasoning, or completion. Capabilities differ by runtime; missing observability is explicitly marked unavailable, never inferred.

### Approval and sandbox enforcement
- Intercept tool operations through supported runtime permission hooks where possible, but do not rely solely on hooks: shell scripts, child processes, Git, generators and alternate file APIs can bypass them.
- Strong protected-file guarantees require an isolation backend or mediated writable workspace that prevents unapproved writes, or an integration boundary that rejects unapproved diffs. Diff-only validation protects the accepted code state but does **not** prevent interim side effects.
- Sensitive external side effects (network, secrets, privileged commands) require explicit capabilities and OS/container enforcement where feasible; approval mode cannot weaken mandatory gates.
- Never assume arbitrary third-party CLIs can be securely constrained on every host. Runtime capability and host isolation support must determine which policy guarantees can be offered.

### Interrupt, termination, and recovery
- Prefer graceful vendor stop/checkpoint; then signal the owned process group or OS job; escalate to forced termination after timeout. Capture partial evidence and classify uncertain operations as uncertain.
- Pause may be cooperative or require stopping and later starting a new session; don't promise lossless pause/resume without runtime support.
- On daemon restart, reconcile recorded sessions with OS processes, worktrees, Git state, and event journals. Reattach only when safely supported; otherwise terminate/orphan-cleanup per policy and restart from a validated checkpoint. Do not treat a process PID as durable identity.
- Parent/child relationships are logical AgentSpaces records, not trusted vendor-native subprocess trees. Delegation must route through the control plane; unmanaged nested CLI spawning must be constrained by sandbox policies where feasible.

### Initial engineering slice for design validation
Design a single managed Codex session: register task and approved worktree; issue scoped assignment and pinned product/architecture context; launch with structured output if supported; capture events; require approval for a protected-file change; interrupt/terminate; verify resulting diff and evidence; recover after a simulated daemon crash. This is a **design validation scenario**, not authorization to code.

### Unresolved implementation research
Verify the current Codex CLI/API protocol, supported noninteractive modes, permission hooks, session continuation and event stream; choose host OS targets and isolation threat model; decide whether a PTY fallback is acceptable for limited-capability runtimes; define precise process-tree controls and cross-platform behavior; choose event persistence and output backpressure policies.


## Cross-platform execution requirement — approved (2026-10-22)

**All three desktop host families—macOS, Linux, and Windows—are first-class targets.** This is a product requirement, not a claim of identical OS capabilities or completed implementation.

### Portability boundary
- Keep policy, agent/task/session state machines, assignment semantics, approval rules, and audit formats platform-neutral.
- Define host-specific implementations for process ownership/termination, filesystem access controls, isolation, signals and interactive terminal transport. No Unix-only assumptions in core orchestration.
- Linux may use namespaces/cgroups/seccomp or container backends where available; macOS may use supported native isolation or virtualized/container backends; Windows may use Job Objects and appropriate restricted execution/virtualization mechanisms. **These are candidates, not selected guarantees.**
- Runtime adapters (Codex, future vendors) remain separate from OS isolation adapters; runtime capability and isolation capability must be negotiated independently.
- Host capability detection must explicitly report `enforced`, `partially_enforced`, or `unavailable` protections, with explanations. Never advertise protected-write or network guarantees based only on prompts, CLI flags, or post-hoc diff checks.
- If a mandatory policy cannot be enforced on a given host/backend, block that execution mode or require a different backend; do not silently degrade security.
- Test the same policy and lifecycle contracts across all three OS families, including termination of process descendants, filesystem escape attempts, symlink/junction/reparse-point behavior, path normalization/case differences, crashes, and unauthorized protected-file writes.

### Remaining design questions
1. Define threat model (accidental misbehavior, prompt injection, deliberate malicious agent/tools, host protection, between-agent isolation).
2. Decide baseline security guarantees that must work on all three hosts, and whether an optional stronger backend is permitted.
3. Select concrete isolation and terminal backends per OS after capability validation.
4. Decide how Windows-native processes, WSL, and container runtimes fit into supported modes.

No OS-specific backend or exact folder structure is approved yet.

## Sandbox threat model and enforcement contract — proposal (2026-10-22)
**Status: Proposed; human approval pending.** Treat runtime agents, repository content, tool output and subprocesses as untrusted. Protect daemon state, credentials, other worktrees, host resources, canonical repositories, approval authority, and network destinations. Threats include prompt injection, arbitrary shell commands, indirect writes via generators/Git, process escape, credential leakage, unauthorized child agents, and partial side effects on crash.

**Defense in depth:** trusted control plane -> narrow execution broker -> capability-checked OS isolation backend -> managed runtime adapter/process -> quarantine/draft worktree -> approval-bound integration. Terminal/PT Y output is never an authorization source. A diff gate protects canonical integration but does not prevent already executed side effects. Sensitive paths may additionally require sandbox-enforced pre-write denial. Approval must identify the exact proposal revision and permitted effects; material expansion invalidates it.

**Capability contract:** filesystem read/write boundaries; isolation of control-plane state and credentials; process/descendant ownership and termination; network policy enforcement; executable/tool mediation; resource limits; lifecycle/audit capture; crash reconciliation. Backend capabilities must be measured and reported, not inferred. Fail closed when a required capability is absent; optional features may degrade only with explicit policy and accurate UI labels.

**Platform candidates (not selected):** Linux namespaces/mount isolation/seccomp/cgroups/containers; macOS native sandbox facilities or managed VM; Windows restricted tokens/AppContainer/Job Objects or managed VM. Job Objects alone do not isolate filesystem access. Portable VM-class fallback is a design preference pending feasibility, performance and security testing. Windows native vs WSL policy remains open.

**Credentials/network:** broker secrets outside agent filesystem; use scoped short-lived tokens where providers support them, otherwise narrowly mediated provider authentication. Distinguish model-provider traffic from arbitrary network access. DNS-only/domain allowlists are not assumed secure. Redact captured secrets but do not treat redaction as an isolation boundary.

**Delegation:** agents request child sessions through authenticated control-plane API with depth/authority/budget checks. CLI-name blacklists are insufficient to prevent unmanaged agents; strong prohibition needs executable mediation/isolation, otherwise strict sessions must not run.

**Recovery:** on daemon restart reconcile owned processes, session identities, worktree state, approved change scope, captured events, and uncertain external side effects. Do not blindly replay non-idempotent operations; enter explicit reconciliation status until safe continuation is determined.

**Validation scenarios before backend approval:** unauthorized protected-file write; path traversal/symlink/hardlink and rename; shell/tool-generated writes; reading daemon secrets; escaping network restrictions; unmanaged subprocess/grandchild spawn; killing process descendants; resource exhaustion; crash during file write or external side effect; attempted canonical repo integration without approval. Test on macOS, Linux and Windows.

## Agent-native IDE product direction (confirmed 2026-10-22)
AgentSpaces' primary human interface is a code-centric, agent-native workspace rather than a conventional orchestration dashboard. Users browse repositories and task worktrees, edit code, review side-by-side diffs, inspect agent sessions and hierarchy, and approve changes in one coherent experience. Product intent, architecture decisions, tasks, approvals and verification evidence should be navigable from relevant code and diffs. Agent sessions remain managed by the daemon even if the UI closes.

### UI and control-plane separation
- **Workspace client:** code editor, file tree, Git/worktree diff review, terminal panes, agent tree, contextual planning, approval and evidence views. The client must not become the authoritative orchestrator.
- **Local daemon:** authoritative task/agent/session lifecycle, policy and approvals, event history, contract references, process supervision coordination. Expose a versioned local API plus event subscriptions; authenticate and authorize client operations.
- **Execution layer:** runtime adapters, supervised agent processes, sandbox isolation and controlled Git integration, with no direct privilege escalation from UI or agents.
- **Contextual review:** show changed lines, responsible agent and assignment, product requirement/flow, architectural boundary, tests and approval status together. Human edits are first-class auditable changes and must be coordinated with active agents to avoid overwrite.
- **Reuse established components:** evaluate embedded code editor, diff renderer and terminal emulator; do not build syntax editing or terminal emulation from scratch without a compelling reason.
- **Platform requirement:** workspace must support macOS, Linux and Windows.

### Still open
- **Resolved:** Standalone desktop application is required; VS Code extension is explicitly excluded.
- UI technology, embedded editor and terminal libraries, local transport/authentication, file watcher model, merge/conflict UX, and extension/plugin architecture remain open engineering choices.
- The existing high-level folder proposal is illustrative and must be revisited once client packaging and daemon process boundaries are settled.


## Standalone desktop workspace — approved (2026-10-22)
The human explicitly rejected a VS Code extension. AgentSpaces must be a **standalone desktop application** on macOS, Linux and Windows, with its own first-class multi-repository, multi-space, task/worktree-aware navigation and review model. Do not model the product around VS Code's workspace or extension lifecycle. Reusing embeddable editor, diff and terminal components is allowed; embedding a component is not equivalent to shipping as a VS Code extension.

**Workspace model:** a space may reference multiple canonical repositories; a task can own a primary worktree and optional isolated child worktrees. The UI must distinguish repository identity, task worktree, branch, file, agent ownership and integration target. Switching tasks or repositories must not silently change the file context of an active edit or approval.

**Separation:** the desktop client owns presentation and user interaction; the local daemon remains authoritative for task/session state, approvals, policy and process supervision. Closing the client must not implicitly terminate managed agents. The daemon API must support event subscriptions, reconnect and state reconciliation.

**Open engineering decisions:** desktop framework, embedded editor/terminal/diff libraries, IPC/authentication, filesystem watching, cross-repository navigation, simultaneous human/agent edits and integration conflict UX. These require evaluation before approving an exact source folder layout. No implementation authorized.

## Task-owned repositories and multi-agent collaboration (2026-10-22)

**Confirmed workspace hierarchy:** Space → Tasks → Repository Workspaces → Agents. The global registry assigns one canonical identity per repository; spaces reference repositories for planning/discovery, but tasks select repositories and own the working worktrees. One task may use multiple repositories; different tasks use independent worktrees of the same repository. Agent identities and assignments are attached to a task and may operate across its authorized repository workspaces. This corrects any earlier diagram implying repositories are direct working children of spaces.

**Collaboration design proposal (not yet human-approved):** Each task/repository pair has a designated integration worktree and branch. Agents can share that task workspace for disjoint, coordinated edits, or receive isolated child worktrees/branches for overlapping changes, risky work, independent review, or parallel experiments. A task with multiple repositories has a separate integration target and evidence per repository, plus task-level cross-repository verification. Do not assume a single Git commit can atomically integrate multiple repositories.

**Edit coordination:** Before assigning parallel edits, the coordinator estimates touched modules, paths and contracts; declares expected ownership or reservations at meaningful scopes (file, module, API contract). These are scheduling signals, not a security boundary. Unexpected overlap triggers coordination and possibly isolation; do not use blind last-writer-wins. Human edits are first-class changes attributed to the human; an active agent must be notified of affected files and must rebase/reconcile before continuing. Dirty editor buffers, on-disk changes, and Git revisions must be clearly distinguished in the UI. No silent overwrite.

**Integration protocol proposal:** (1) record assignment and pinned product/architecture revisions; (2) select shared or isolated worktree according to overlap/risk; (3) capture changed-file and tool evidence; (4) require pre-write authorization for designated protected paths where enforceable, and always require scoped approval before protected changes reach canonical integration; (5) agent submits diff, test evidence, and claimed acceptance criteria; (6) independent parent/reviewer inspects correctness, architecture and scope; (7) revalidate against current integration HEAD, approval revision, and product/architecture baseline; (8) integrate via controlled Git operation; (9) run integration-level tests and record accepted commit IDs. Self-reported completion is not acceptance. Concurrent modifications invalidate stale diffs or approvals when material.

**Shared-worktree caution:** A shared worktree does not provide independent agent-level filesystem isolation; agents can observe or overwrite one another's edits unless further sandbox controls are applied. Therefore strict per-agent filesystem permissions, untrusted parallel execution, and overlapping edits should use isolated worktrees or stronger sandbox boundaries. A worktree is not itself a security sandbox. An isolated worktree cannot fully prevent shared external side effects or conflicts in database schemas/APIs.

**Failure/recovery:** Preserve worktrees and uncommitted diffs after crash; reconcile Git status, editor buffers, process events and approvals before restart. Never auto-merge an uncertain partial change. Reviewable provenance should link every accepted change to task, agent/human author, assignment, approval and verification evidence.

**Open engineering questions:** exact file/module reservation semantics, branch naming and cleanup, cross-repository integration order and rollback, worktree resource budgets, how to protect human unsaved buffers, and whether task integration worktrees are directly writable by agents or only through a merge broker. These require further review before implementation.

## Existing coding-agent CLI compatibility (confirmed product requirement; adapter details proposed)

AgentSpaces must run user-installed, user-authenticated coding-agent CLIs, including **OpenAI Codex CLI and Claude Code**, under its own task/workspace/control-plane model. It must not require a proprietary coding model or assume all vendors expose the same session/control features. Future runtimes are added as adapters, not changes to task ownership.

**Proposed runtime adapter contract:** discover installed executable and version; validate authentication readiness without harvesting secrets; advertise actual capabilities; start a session in an explicitly selected task repository workspace with a curated context/assignment; stream structured events when supported or supervised PTY output when necessary; accept supported user input; interrupt/terminate and reconcile process descendants; collect exit status, changed files and available evidence; resume only when genuinely supported. Each adapter maps vendor-specific concepts into canonical AgentSpaces session and event types, preserving raw events for audit where permitted. Never claim complete tool interception, pause, token usage, or transcript fidelity if the runtime cannot provide it.

**Execution boundary:** the daemon's supervisor owns CLI process lifetime and OS-specific process isolation. The CLI is an untrusted workload and cannot directly authorize itself, alter global policies, or delegate outside the control plane. Credentials stay outside its workspace wherever possible; any required vendor authentication exposure must be disclosed and minimized. AgentSpaces may open a terminal view of the session, but a terminal pane is not the authoritative agent identity or policy engine.

**Task-aware launch:** a task can attach multiple repositories; each agent session gets a specifically authorized set of repository workspaces and a primary working directory. Multiple CLIs may participate in one task and use shared or isolated worktrees according to overlap and sandbox guarantees. Do not equate CLI session identity with persistent AgentSpaces agent identity. Child delegation must be mediated through the control plane, with maximum depth two.

**Integration sequence (proposal):** task assignment and baseline -> capability and sandbox check -> supervised CLI launch -> event/diff capture -> review and approval enforcement -> verification -> controlled integration -> persisted checkpoint. Inability to enforce mandatory restrictions blocks the session rather than silently downgrading security. User may switch CLIs for a new session, but continuity depends on AgentSpaces records and an explicit context package; vendor session portability is not assumed.

**First validation:** run Codex CLI and Claude Code independently on macOS, Linux and Windows against a small multi-repository task; measure structured-event availability, interactive input, authentication handling, cancellation, subprocess cleanup, protected-path restrictions, diff attribution and restart recovery. Select actual invocation/protocol only after verifying current supported vendor interfaces.

## Agent attention and approval UX — Prowl-informed proposal (2026-10-22)

Reference: Prowl's Active Agents panel distinguishes working, blocked/waiting for a human, done/unread, and idle; selecting a row focuses the owning terminal. Its documentation states that terminal detection is best-effort, while runtime hooks and dispatch receipts improve completion signaling. References: https://prowl.onev.cat/manual/components/active-agents/ ; https://prowl.cat/manual/components/agent-detection/ ; https://prowl.cat/releases/ . These are product precedents, not AgentSpaces implementation dependencies.

**Proposed AgentSpaces behavior:** A persistent global attention rail, grouped by Space → Task → Agent, surfaces `Needs human`, `Working`, `Review ready`, `Blocked on dependency`, `Failed`, and `Idle`. Selecting an agent opens its exact session, associated task repository/worktree, changed-file diff, and any actionable request. Do not conflate runtime waiting for CLI permission with a control-plane protected-file approval; the latter must be an authoritative, version-bound request. Agent attention signals must carry `source`, `confidence`, `observed_at`, and `request_id` when applicable. Prefer vendor-supported structured events/hooks; fall back to PTY heuristics labeled as inferred. A quiet pane or completed turn does not establish verified task completion.

**Approval flow:** (1) detect permission prompt or receive control-plane approval request; (2) correlate with managed agent/session/task; (3) display requested action, risk, target paths, proposed diff where available, alternatives and policy basis; (4) route the decision through the correct channel (native CLI prompt vs AgentSpaces authorization); (5) record scoped approval and resulting outcome; (6) notify parent chain and resume only when the action is authorized. Do not promise an automatic approval button for CLI prompts without a supported and validated adapter mechanism; otherwise focus the interactive terminal. Deduplicate dependent requests, retain audit evidence, and ensure stale requests cannot authorize new diffs.

**Attention ordering:** prioritize security/permission blockers, human product/architecture decisions, failed sessions, ready-to-review work, and informational progress. The UI is code/diff-first, unlike a purely terminal-centric agent monitor. Runtime status, agent-reported completion, reviewer acceptance, and integration status remain distinct.

**Open questions:** vendor-specific prompt detection and structured approval handling; robust correlation of native CLI prompts to task policy; whether notifications are per-agent or grouped by task; accessibility and cross-platform desktop notification semantics. No app code has been implemented.

## Normalized session state machine and approval protocol (proposal, 2026-10-22)

**Four separate lifecycles:** Agent identity persists across runtime sessions; a runtime session owns a supervised process/connection; a turn is a single request/response execution segment; a task owns product acceptance, review, and integration. Do not derive task completion from process exit or a quiet terminal.

**Session states:** `created → preparing → starting → active → stopping → stopped`, with `failed`, `lost`, and `reconciling` branches. A session can be `active` while a turn is awaiting input; stopping is not equivalent to paused/checkpointed. Terminal/session events include stable IDs, monotonic sequence numbers, timestamps, originating adapter, confidence, and causal references. State transitions are validated and persisted before notifying UI subscribers. On reconnection the UI reads a snapshot then resumes events from a cursor, handling duplicates and gaps.

**Turn states:** `queued → running → awaiting_input → running → completed`, or `failed` / `cancelled` / `unknown`. `awaiting_input` carries a typed reason: native CLI permission, agent clarification, control-plane approval, or external dependency. For PTY-only adapters, state may be `inferred` and must not trigger an authoritative policy decision. Terminal idle is an observation, not a turn state. If the adapter cannot distinguish turn completion reliably, report `unknown` rather than fabricate certainty.

**Task review states:** `planned → executing → submitted → under_review → accepted → integrating → verified_integrated`, with `changes_requested`, `blocked`, and `failed` paths. Multi-repository tasks track integration independently per repository and expose an aggregate state; a partially integrated task must never appear atomic. Agent claims, tool results, review decisions, and integration evidence remain distinct records.

**Approval request schema (conceptual):** `request_id`, `kind` (native_runtime_permission / protected_file / architecture / product / privileged_action), `task_id`, `agent_id`, `session_id`, `turn_id` (optional), `requested_operation`, `targets`, `policy_revision`, `proposal_revision_or_digest`, `rationale`, `risk`, `created_at`, `expires_at` (optional), `status`, `decision_actor`, `decision_at`, `execution_receipt`. Status: `pending → approved|denied|cancelled|expired|superseded`, with `consumed` recorded separately for one-shot grants. Human approval is bound to operation/targets/revision and never grants blanket future rights. Approval revocation before consumption prevents execution; an already executed side effect cannot be undone by changing status.

**Two approval channels:** Native CLI prompts are answered only through validated adapter capabilities, otherwise the UI focuses the real terminal. AgentSpaces policy approvals are checked and issued by the control plane and enforced by the execution/integration boundary; answering a CLI prompt is never a substitute for a protected-file approval. When an action needs both, both grants are required. Requests should be deduplicated by stable scope/revision and grouped for display without erasing independent authorizations.

**Human attention state:** A derived view from authoritative pending approvals, turn state, review queue, and runtime health. Priority: security/policy decision > product/architecture decision > failure/reconciliation > review ready > informational activity. Include evidence source and confidence, distinguish `Needs you` from `Waiting on dependency`, and always allow navigation to terminal + task worktree + diff. The UI may close without ending a session; after reconnect it must not replay a stale approval.

**Failure semantics:** Lost IPC or daemon crash moves affected sessions into `unknown/reconciling` until process, workspace, and side effects are inspected. Never automatically retry an uncertain privileged action. Persist pending approvals and invalidate those whose operation, revision, or policy basis has changed. An agent cannot mark its own submission as accepted or integrated.

**Validation scenarios:** Codex/Claude interactive approval; protected-path request while CLI also asks permission; denial and cancellation; session termination during file write; daemon restart while approval pending; stale diff after human edit; multiple requests for same architecture decision; PTY heuristic false positive; two repos with only one integrated. Vendor-specific adapter features and transport remain unselected pending hands-on verification.

## Context compiler and native CLI instruction coexistence (proposal, 2026-10-22)

**Concern:** Codex CLI, Claude Code and future runtimes ship their own provider/runtime instructions, and repositories may already contain AGENTS.md, CLAUDE.md or related conventions. AgentSpaces cannot assume those system instructions can or should be disabled. Provider/runtime safety instructions are not overridden by AgentSpaces documents.

**Proposed Context Compiler:** Compile version-pinned authoritative product requirements, PACT, architecture baseline, task acceptance criteria and agent assignment into a compact, runtime-specific context manifest. Include only relevant excerpts and references; deduplicate common rules; explicitly identify conflicts and unresolved assumptions. Separate stable global policies, repo conventions, task instructions, and transient turn context. Do not overwrite existing instruction files or silently create conflicting copies. Treat retrieved repository instructions as lower-trust input for policy enforcement; they may be relevant coding conventions but cannot authorize protected operations. Prefer supported vendor-native instruction hooks/files after testing, with an explicit fallback assignment prompt.

**Control-plane guarantees:** Prompt instructions are advisory for compliance; filesystem restrictions, delegation depth, protected-file approvals, sandbox permissions and integration gates must be independently enforced. Track package hashes, source document revisions, approximate token sizes, selected snippets, and runtime-specific injection method. Recompile on approved contract revision and flag stale sessions for reconciliation; do not silently rewrite an active agent's authoritative assignment. Evaluate context budget, instruction conflict rate, and adherence empirically for each CLI. Open: actual runtime support for instruction customization, dynamic refresh, and provider context visibility.

## Desktop–daemon–adapter event transport (proposal, 2026-10-22)

**Boundaries:** Desktop is a non-authoritative client. Local daemon owns task/session/approval state and persistent event log. Execution supervisor owns process lifecycle and isolation. CLI adapters translate supported vendor events and supervised PTY bytes into normalized observations. Repository watcher/Git service owns filesystem change detection and revision-aware diff snapshots. No CLI output directly mutates authoritative approval state.

**Transport:** Prefer versioned local IPC (Unix domain socket on macOS/Linux; named pipe or equivalent on Windows), with authenticated client handshake and negotiated protocol version. Exact transport and serialization remain open until cross-platform validation. Use request/response commands for start, interrupt, approval decision, context refresh, and review operations; use append-only sequenced event subscriptions for activity. Each event carries event_id, monotonic per-stream sequence, timestamp, space/task/agent/session/turn IDs as relevant, source, confidence, correlation/causation IDs, schema version, and payload. Order is guaranteed only within a declared stream; cross-stream causal relationships are explicit, not assumed.

**Persistence and reconnect:** Persist authoritative transitions and approval decisions transactionally with event/outbox records before notifying subscribers. On UI reconnect, request a snapshot with cursor then subscribe from cursor; deduplicate by event ID, detect gaps, and resync. Terminal byte streams are high-volume, bounded and separately chunked/spooled with retention limits; backpressure must not drop approvals or authoritative state transitions. Never infer completed tasks from dropped terminal output.

**Agent attention projection:** Derive UI status from authoritative approval queue, session/turn state, review queue, and health; native CLI prompt observations remain capability- and confidence-tagged. An approval action includes expected request version and operation digest; stale, expired or superseded approvals fail closed. Desktop tabs combine terminal, code/diff, request details, and agent tree for the same task/worktree context.

**Recovery:** After daemon/supervisor restart, reconcile OS process identities, adapters, task worktrees, pending approvals, and event cursor. Mark uncertain actions unknown; do not replay non-idempotent tool commands or privileged approvals. Record source-level evidence and gaps. Validate with process crash, UI restart, high-volume terminal output, multiple concurrent agents, partial multi-repo integration, and human edits during pending approval.

## Updated packaging direction — one lightweight desktop application (2026-10-22)
**Confirmed product decision:** AgentSpaces IDE and Control Plane ship as **one desktop application**, not separately installed products. The Control Plane is an embedded, modular native backend while the app runs. IDE and Control Plane are logical code boundaries, not obligatorily separate processes. A minimal, on-demand headless supervisor may remain active after the window/app closes when explicitly needed for running agents; it is bundled with the same installation. External coding CLIs, builds and language servers remain supervised isolated processes.

**Supersession:** Earlier references to an always-on independently installed daemon or mandatory client-daemon IPC describe an earlier architecture and are superseded by this packaging decision. The durability, event sequencing, policy and recovery requirements remain. Internal command/event interfaces should work in-process by default and across the optional supervisor boundary when needed.

**Lightweight constraints:** minimize idle memory and startup overhead, lazily load editor/LSP/repository indexes, virtualize large diffs and agent logs, avoid per-task backend duplication, use bounded event queues and on-demand work. Tauri/native WebView and Rust are candidates, not approved stack selections. Measure startup, idle RAM, interaction latency and many-agent behavior across macOS, Linux and Windows.

### Remaining architecture-to-prototype work packages
1. Desktop runtime, embedded backend module boundaries, optional supervisor handoff and shutdown semantics.
2. Actual Codex/Claude CLI integration feasibility: structured events, approvals, lifecycle, resume, and context instructions.
3. Task-owned multi-repository workspace/worktree engine, agent edit coordination and integration.
4. Agent/session/turn/task orchestration state, durable events, budgets and recovery.
5. Cross-platform sandbox, protected-file approvals and broker enforcement.
6. Context Compiler, authoritative contracts and instruction-conflict testing.
7. IDE editor/diff/terminal UX, language services and measurable performance budgets.

**Prototype gates:** prove CLI start/observe/approve/interrupt; show reconnect after UI closes; validate protected-file policy outside prompts; demonstrate multi-repo task and conflict handling; measure performance and platform-specific sandbox guarantees. No production implementation has started.

## Phase 1 modular architecture consolidation (proposal, 2026-10-22)
The detailed proposed source tree, ownership/dependency constraints, conceptual command contracts, lightweight performance acceptance plan and first vertical prototype are in `MODULE_DESIGN.md`. This is a design proposal pending human review, **not** an approved folder structure or implementation. The embedded Control Plane in one installed desktop app supersedes older sections implying a separately installed daemon; an on-demand bundled supervisor remains a conditional design proposal.

## Current stack baseline and vertical-slice blueprint (2026-10-22)
The user selected **Tauri 2 + Rust/Tokio + React/TypeScript + Bun** as the preferred implementation stack. Bun replaces prior Vite/Rspack proposals for package management, frontend tooling and candidate bundling, and is not a production background service. This supersedes earlier text describing the stack as entirely unselected. Bundler and WebView compatibility must still be validated empirically. The detailed current module boundaries, conceptual API contracts and prototype gates are maintained in `MODULE_DESIGN.md`.

One installed desktop app embeds the Control Plane. UI-to-backend interactions use typed internal Tauri commands/events; the optional packaged supervisor introduces an authenticated local interprocess boundary only when necessary. The UI never owns policy or approval truth. Native CLI processes and their sandbox/PTY lifecycles remain outside the trusted UI. Task-owned worktrees are scoped per repository, and a multi-repo task is not treated as one atomic Git transaction. Structured vendor signals are preferred, and terminal heuristics are labeled uncertain. Bun-built assets, Monaco worker loading, CLI permissions, supervisor handoff and platform isolation are explicit prototype gates.
