# AgentSpaces — Decision Register

Last updated: 2026-10-22

## Locked / agreed
| ID | Decision | Rationale |
|---|---|---|
| D-001 | Local-first central control-plane daemon | Durable orchestration, supervision and recovery |
| D-002 | Long-lived spaces; globally registered repositories reusable across spaces | Separate initiatives from canonical repository identity |
| D-003 | Hybrid Git worktree isolation; no user-facing symlink workspace | Real code isolation with flexible delegation |
| D-004 | Fully managed agent execution via adapters, Codex first | Lifecycle control, audit, intervention and policy enforcement |
| D-005 | Hard maximum delegation depth of 2 | Bound delegation and oversight complexity |
| D-006 | Independent per-agent assignment, memory, TODO, transcript, checkpoint | Continuity and inspectability |
| D-007 | Selective context plus direct authoritative product/architecture baseline to all depths | Prevent parent-summary intent drift |
| D-008 | Parent verifies child; root verifies integrated work | Self-report is insufficient |
| D-009 | PACT global template, physical per-space copy and overrides | Consistent obligations with controlled specialization |
| D-010 | Global Strict/Balanced/Autonomous approval preference with narrower overrides | Configurable interruption, mandatory safeguards remain |
| D-011 | VS Code-style settings.json with global/space/task scope | Discoverable, declarative configuration |
| D-012 | Product-first layered planning and Future-State Walkthrough | Discover missing flows before implementation |
| D-013 | Versioned requirements with provenance and traceability to evidence | Preserve human intent across delegation |
| D-014 | Opinionated engineering integrity rules independent of legacy code quality | Avoid compounding technical debt |
| D-015 | Human approves initial folder structure and architectural boundaries | Prevent accidental foundational design |
| D-016 | Protected sensitive/top-level files and architectural changes require scoped human authorization | Preserve deliberate design and operational safety |
| D-017 | Architecture baseline belongs to space/repository as appropriate, not transient agent memory | Cross-task consistency |
| D-018 | Human can inspect/intervene in every agent, including depth 2 | No hidden delegation |
| D-019 | Product-first dashboard, agent tree, review queue, design view, event timeline | Usable observability without constant interruptions |
| D-020 | Revision-bound approvals and combined integration review | Prevent stale approvals and conflicting parallel work |
| D-021 | Durable canonical documentation, not document-per-thought sprawl | Sustainable knowledge management |
| D-022 | Planning only until explicitly authorized to implement | Avoid premature coding |
| D-023 | macOS, Linux, and Windows are first-class supported host targets | Cross-platform requirement confirmed by human |
| D-024 | Never claim sandbox enforcement when host/runtime cannot actually provide it | Honest capability and security guarantees |
| D-025 | Standalone AgentSpaces desktop application; VS Code extension explicitly rejected | Native multi-repository, multi-task, multi-worktree workspace and control UX |

## Open design questions
| ID | Question |
|---|---|
| O-001 | Precise control-plane database schema, Git-backed document lifecycle, synchronization and conflict handling |
| O-002 | Sandbox backend and threat model; OS isolation vs containers; prevention of unmanaged spawning |
| O-003 | Runtime adapter API, supported capture modes, and honest capability reporting |
| O-004 | Full settings.json schema, precedence edge cases, and settings migration |
| O-005 | Enforcement of protected edits across shells, generators, Git, and file tools |
| O-006 | Repository-level ownership and cross-space approval authority |
| O-007 | Architecture/design review UI specifics and change-proposal workflow |
| O-008 | Retention/redaction policies for transcripts, events, and secrets |
| O-009 | Crash/restart and stale-contract reconciliation state machines |
| O-010 | Documentation index, retrieval ranking, promotion and stale-knowledge detection |

## Decision discipline
- Never mark a proposal as locked without human confirmation.
- Changes to locked decisions must record the replacement, rationale, affected artifacts and approval.
- Distinguish architecture constraints from illustrative examples (e.g. example Go folder layouts and sample settings keys are not final schemas).

## Under review — not locked (2026-10-22)
| ID | Proposal | Approval status |
|---|---|---|
| P-001 | Separate Git code authority, control-plane orchestration authority, canonical product/architecture contracts, and agent operational records | Awaiting human review |
| P-002 | Pin task and agent contract revisions; reconcile impacted work when contracts change | Awaiting human review |
| P-003 | Promote reviewed agent findings into existing durable knowledge with provenance | Awaiting human review |
| P-004 | Use shared repository-wide architecture revisions across all referencing spaces | Awaiting human review |
| P-005 | On recovery, reconcile actual processes/worktrees/evidence rather than trusting checkpoint claims | Awaiting human review |
| P-006 | AgentSpaces itself should begin as a modular monolith with domain modules, thin entrypoints, explicit infrastructure adapters and controlled APIs; illustrative folder layout in ARCHITECTURE.md | Awaiting human review of proposed shape and exact layout |
| P-007 | Enforce module ownership, dependency direction, no god files/catch-all utilities, and approval for structural changes in AgentSpaces itself | Awaiting human review of detailed boundaries |
| P-008 | Managed runtime engineering: daemon + process supervisor + vendor adapters + separate isolation backend; prefer structured protocol, PTY fallback only | Awaiting human review |
| P-009 | Capability-aware session lifecycle, event capture, graceful-to-forced termination and crash reconciliation | Awaiting human review |
| P-010 | Protected-file and side-effect guarantees enforced outside prompts; no claim of security from terminal interception alone | Awaiting human review |

## Cross-platform engineering questions (2026-10-22)
- O-011: Cross-platform minimum enforceable isolation contract and fallback/blocking behavior.
- O-012: Host-specific process supervision, filesystem protection, and terminal transport mechanisms.
- O-013: Windows native vs WSL/container support policy; platform CI and escape/termination tests.

## Sandbox proposals awaiting human review (2026-10-22)
- P-011: Defense-in-depth execution broker, OS isolation, draft worktree and approval-bound integration; protected pre-write denial for designated high-sensitivity files.
- P-012: Capability-checked sandbox contract with fail-closed behavior for mandatory requirements; no false cross-platform equivalence.
- P-013: Provider credential brokering and separately governed network egress.
- P-014: Delegation containment requires more than command-name filtering; strict execution only on capable backends.
- P-015: Crash reconciliation must account for uncertain side effects and avoid blind replay.
- O-014: Portable VM-class fallback feasibility and resource cost on macOS/Linux/Windows.
- O-015: Exact host threat boundary, supported privilege requirements, and per-platform security test suite.

## Product workspace direction (2026-10-22)
- **Confirmed:** AgentSpaces should be a code-centric, agent-native IDE experience with integrated file explorer, editor, diffs, terminal/agent sessions, task context, protected-change approvals and evidence. The UI is a client of the separately managed local control plane, not the source of lifecycle or policy authority. macOS/Linux/Windows remain mandatory.
- **Resolved O-016:** Standalone desktop application explicitly selected; VS Code extension ruled out.
- **Open O-017:** Embedded editor/diff/terminal components, UI framework, client-daemon IPC/authentication and live file synchronization.
- **Open O-018:** Human/agent concurrent editing, worktree switching, conflict prevention, and review UX.

## Task repository ownership and collaboration (2026-10-22)
- **D-026 (locked):** Canonical working hierarchy is Space → Tasks → Repository Workspaces → Agents. Repositories are globally registered once; each task chooses needed repositories and owns its worktrees. Tasks may include multiple repositories, and the same repository may be used by multiple tasks through separate worktrees. This clarifies earlier space-level repository diagrams.
- **P-016 (proposed):** Task/repository integration worktree plus optional isolated child-agent worktrees; shared workspace only for safely coordinated edits.
- **P-017 (proposed):** Scope-aware edit reservations, conflict alerts and human-edit reconciliation; no last-writer-wins.
- **P-018 (proposed):** Evidence-backed, approval-aware per-repository integration with task-level cross-repository verification; no false atomicity across repositories.
- **O-019:** Whether integration worktrees can be written directly by agents or only through a controlled integration broker.
- **O-020:** Conflict/reservation granularity, human unsaved-buffer handling, and cross-repository integration rollback.

## Coding-agent CLI interoperability (2026-10-22)
- **D-027 (confirmed):** AgentSpaces must support existing coding-agent CLIs, explicitly including Codex CLI and Claude Code, within its standalone, task-aware IDE and fully managed execution architecture. Additional CLIs should be supportable through modular adapters.
- **P-019 (proposed):** Capability-negotiated vendor runtime adapters with structured events preferred and supervised PTY fallback; vendor-specific behavior does not leak into domain logic.
- **P-020 (proposed):** Stable AgentSpaces agent identity independent of individual vendor CLI sessions; CLI switching/resumption uses explicit AgentSpaces checkpoints and context, not assumed cross-vendor session compatibility.
- **O-021:** Verify current supported integration modes, auth handling, cancellation and resume semantics for each CLI and OS before finalizing adapter contracts.
- **O-022:** Determine policy for installed CLI discovery, supported versions, upgrades, and unsupported/unsafe capabilities.

## Prowl-inspired attention and approval experience (2026-10-22)
- **Confirmed product direction:** Existing CLI sessions must be visible as actionable agents, with prominent waiting-for-human/approval status and one-click navigation to their work and terminal. Prowl is a reference for this experience, not a dependency or a substitute for the AgentSpaces task model.
- **P-021 (proposed):** Global attention rail grouped by Space → Task → Agent; code/diff and approval context alongside the live session; explicit distinction between CLI-native prompts and AgentSpaces policy approvals.
- **P-022 (proposed):** Capability-aware status acquisition, structured events/hooks first and labeled best-effort PTY detection second; source/confidence and separate verified completion state.
- **O-023:** Validate each CLI's prompt/approval APIs and safe human response path across macOS, Linux, Windows.

## Session state and approval protocol (2026-10-22)
- **P-023 (proposed):** Model agent, runtime session, turn, and task as independent identities and state machines; distinguish turn completion from verified task completion.
- **P-024 (proposed):** Normalized, sequenced, reconnectable event stream with source/confidence metadata; never elevate PTY heuristics into authoritative policy decisions.
- **P-025 (proposed):** Typed, version-bound, one-shot approval requests with separate native-CLI and AgentSpaces policy authorization channels.
- **P-026 (proposed):** Derived global attention state from pending decisions, review evidence and runtime health; recovery states remain explicit.
- **O-024:** Verify CLI-specific turn completion, permission response, hooks, event ordering, and resume semantics before locking adapters.
- **O-025:** Decide transport and persistence guarantees for event ordering, retention and cross-process reconciliation.

## CLI instruction layering and event transport (2026-10-22)
- **O-026 (user-raised, nonblocking):** Native CLI/provider system prompts and existing repository instruction files may duplicate or conflict with AgentSpaces documents. Do not assume vendor system prompts are disableable; verify each runtime's supported customization surface.
- **P-027 (proposed):** Introduce a version-pinned Context Compiler that selects, deduplicates and packages relevant authoritative documents per agent/runtime; never blindly inject the full document set or overwrite repo instruction files.
- **P-028 (proposed):** Keep security, protected-file approvals, delegation limits and integration constraints enforceable outside model prompts.
- **P-029 (proposed):** Use local versioned IPC and durable sequenced daemon event streams, with explicit source/confidence, reconnect snapshot/cursor, and separate bounded terminal streaming.
- **P-030 (proposed):** Persist state transitions and event-outbox atomically, reject stale approvals by request version/digest, and reconcile unknown effects after crashes.
- **O-027:** Validate vendor-specific context customization, prompt hierarchy behavior, context-size overhead and instruction conflict rates.
- **O-028:** Select IPC technology, storage/retention and adapter protocol after platform and CLI compatibility tests.

## Updated desktop packaging and performance (2026-10-22)
- **D-028 (confirmed):** AgentSpaces IDE and Control Plane are one installed lightweight desktop application; Control Plane is an embedded native module by default. Distinct logical boundaries remain, but an independent daemon is not required for ordinary use. This supersedes the separately installed/always-on daemon aspect of D-001 and D-025, not their orchestration and recovery goals.
- **D-029 (confirmed):** App lightweightness is an explicit architectural requirement; expensive editor, Git, LSP, terminal and indexing work is lazy, bounded and measured.
- **P-031 (proposed):** Bundled on-demand minimal headless supervisor to preserve agent execution after UI/app exit, with explicit ownership handoff and recovery.
- **P-032 (proposed):** Tauri/native WebView and Rust native backend as leading candidates; final stack selection requires cross-platform performance and feature prototypes.
- **O-029:** Define lifecycle semantics for window close versus full quit, supervisor handoff, crash behavior and upgrade safety.
- **O-030:** Set and measure concrete cold-start, idle-memory, interaction and high-agent-count budgets.
- **O-031:** Confirm feasibility of native WebView editor, PTY, diff and accessibility on all target OSes.

## Phase 1 module design (2026-10-22)
- **P-033 (proposed):** Adopt `MODULE_DESIGN.md` as the initial logical module-boundary blueprint: single desktop distribution, embedded native Control Plane, strict domain/runtime/workspace/integration/context/events boundaries, and optional bundled supervisor.
- **P-034 (proposed):** Use a capability-negotiated Codex/Claude vertical prototype with multi-repo task, approval, crash/reconnect and lightweightness benchmarks as the stack-selection gate.
- **O-032:** Human review of exact source layout and protected boundaries before implementation; choose Cargo/TypeScript package granularity pragmatically.
- **O-033:** Establish numeric performance targets from measured baseline rather than inventing unsupported guarantees.

## Stack and prototype direction (2026-10-22)
- **D-030 (user-selected baseline):** Tauri 2 desktop shell, Rust/Tokio embedded Control Plane, React/TypeScript IDE, Bun for frontend package management/build/test. Do not use Vite or Rspack as default. Bundler integration still requires proof in the prototype.
- **D-031 (confirmed constraint):** Bun is development/build tooling, not an always-on runtime or additional production service. One installed desktop app remains the product.
- **P-035 (engineering proposal):** Use the `MODULE_DESIGN.md` composition/dependency direction and typed command/event APIs for the first vertical slice; final crate boundaries and OS-specific mechanics are subject to measured validation.
- **O-034:** Verify Bun.build with Monaco web workers, CSS and Tauri packaging on all three OSes; select a fallback only if evidence warrants.
- **O-035:** Validate Codex and Claude Code supported CLI event/approval/session interfaces and context-instruction overhead before claiming full capability parity.
