# AgentSpaces screen map and navigation proposal

**Status:** reviewed navigation proposal; v4 screenshots and model are ready for independent E2E review. It records product requirements and user steering without claiming implementation. The right-side native CLI terminal placement is confirmed. The visual model is illustrative and does not demonstrate a connected PTY.

## Design inputs and decisions

This map was derived from [`UX_PRODUCT_SPEC.md`](../../docs/UX_PRODUCT_SPEC.md), [`ARCHITECTURE.md`](../../docs/ARCHITECTURE.md) (workspace, agent-attention, approval, session-state and desktop-boundary sections), [`DECISIONS.md`](../../docs/DECISIONS.md) (especially D-019 and D-025–D-031), [`MODULE_DESIGN.md`](../../docs/MODULE_DESIGN.md), [`PACT.md`](../../docs/PACT.md), and the prototype validation [`HANDOFF.md`](../../docs/agent-runs/prototype-native-validation/HANDOFF.md).

Confirmed product direction includes a standalone code-centric AgentSpaces desktop IDE; the task as the central unit of work; global repositories reused by task-owned worktrees; and the hierarchy **Space → Task → Repository Workspace → Agent** (D-026). Runtime session, turn, task review, approval, verification, and integration are separate lifecycles. The UI consumes authoritative state and must not claim enforcement itself.

The latest user correction supersedes the prior custom chat-pane direction: there is no custom UI on top of Codex or Claude. One app window is bound to one Space, with Tasks inside it. The confirmed native CLI terminal is on the right with one agent selector; it has no custom chat or composer. The ten-item left rail remains the Space-scoped navigation proposal. Agent Tree is the full center hierarchy/supervision page and synchronizes its selected agent to the right terminal. See `REVISED_LAYOUT_PROPOSAL.md` and `AGENT_COLLABORATION.md` for the terminal boundary and proposed agent messaging model.

## Recommended shell and navigation

Use the proposed **10-item activity rail** to switch the contents of a **secondary left sidebar**. Clicking the active rail icon again collapses or restores that sidebar. A window is bound to one Space; task selection and all ten destinations stay inside that Space window. Keep the editor central. The selected agent/runtime session is operated in the right-side native CLI terminal. Do not design a custom chat pane. The Agent Tree is a left-rail destination for hierarchy and supervision.

| Activity rail item | Secondary sidebar contents | Main center destination / behavior |
|---|---|---|
| **Explorer** (default) | Fixed Space identity above the panel. Prioritize the selected Task's file tree, grouped by task-bound repositories/worktrees; keep files and folders immediately visible. Provide repository picker and quick links to current task context. | Editor is the default center view. Opening a source file selects/opens an editor document tab. Space and repository management are routes/dialogs, not extra rail icons. |
| **Search** | Search field, filters and grouped results for spaces, tasks, files, agents, approvals and events | Results open the exact destination while preserving the current task and pane context for Back. |
| **Source Control** | Start with the active Task, then inspect its per-repository Changes, Reviews and Integration. Status, branch and repo count follow the selected Task. | Task selector stays first; repositories and their changed files are grouped below it. Keep branch/worktree evidence available only as secondary repository detail. |
| **Tasks** | Task list and task-local routes: Overview, Workspaces, Agents, Editor, Decisions and Activity | Opens the selected task route. Task selection establishes context without hiding repo/agent state. |
| **Agent Tree** | Filters for Space, Task, runtime, attention and status; grouped tree with parent/child expanders and counts | Opens the full Agent Tree hierarchy in the center. Selecting an agent focuses its native CLI terminal session and exposes assignment, context provenance and operational records in an inspection view. This is the dedicated supervision destination; it does not replace the terminal as the agent interaction surface. |
| **Inbox** | Prioritized filters and groups for policy approvals, native runtime prompts when safely supported, product/architecture decisions, review decisions and failures | Opens request or decision detail with exact task, agent, repo, operation, revision and evidence context. |
| **Verification** | Task and repository selector; configured checks, runs, outcomes and evidence filters | Opens verification detail with evidence provenance and partial per-repo outcomes. |
| **Product & Architecture** | Space selector and sections for Overview, Product Intent, Architecture, Decisions and Space Activity | Opens a versioned knowledge/planning view with source revision and proposal/review status. |
| **Activity** | Scope and event filters for Space, Task, Agent, repo and event type | Opens a provenance-aware timeline. Selecting an event deep-links to its owning task, agent/session, repo, diff or approval. |
| **Settings** (bottom/pinned) | Global, Space and Task scopes; Runtimes, Policies, Appearance/Keybindings, Data & Diagnostics | Opens scoped settings and previews effective values before save. Invalid values and precedence are explicit. |

Recommended 10 rail destinations from supervisor review: Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity and Settings. Keep the rail icon-led with visible tooltips/accessible names and badges only for actionable attention. Use a resizable secondary sidebar of roughly 240px by default; clicking the selected item toggles it without changing the center route. The right-side native CLI terminal is the agent interaction surface and contains the selected runtime session input/output; do not add an assistant-style conversation pane or fake PTY. Preserve the fixed window Space, selected Task, agent/session and editor context across rail navigation. Open another window for a different Space; manage the global repository registry through Explorer/task setup, not a Space switcher.

### Sidebar hierarchy

The Explorer panel presents the canonical working hierarchy:

```text
Window Space identity (fixed)
├── Space → Overview / Product Intent / Architecture / Decisions / Activity
├── Tasks → Task → Overview / Workspaces / Agents / Editor / Decisions / Activity
│                     └── Repository Workspace (task-owned worktree + branch)
│                          └── Files and folders (Explorer, grouped by repo)
└── Repository Registry → canonical global repos (discovery/attach; non-owning)
```

The agent hierarchy is shown on the Agent Tree page and in task context, not nested under a repository in a way that implies repository ownership:

```text
Space → Task → Agent (depth 0)
                    └── delegated Agent (depth 1)
                          └── delegated Agent (depth 2 maximum)
```

Each repository appears in a Task only as a task-owned Repository Workspace/worktree binding. A global repository registry may be linked for discovery, but it does not own the task's code. Multi-repository task state and integration results remain independently visible per repository.

## Screen inventory

### Launch, setup and recovery

- **Welcome / first launch:** choose data/workspace directory, inspect Git and CLI availability, then create or open a Space. Cover no Git, missing CLI, unauthenticated runtime, offline, permission denial, migration failure and recovery. Do not imply a runtime is ready from installation alone.
- **Create Space flow:** enter name, intent and initial constraints; review before creating. Preserve/cancel drafts. Handle duplicate name, invalid or denied path, incomplete intent and reopen-draft states.
- **Global Repository Registry:** select local path → canonicalize → inspect Git identity, branch and dirty state → register. Repositories are reusable references, not Space-owned copies. Handle not-a-repo, bare repo, duplicate identity, moved/deleted path, permissions and dirty working tree. Attach registered repos to a Task and create task-owned worktrees through the Task flow.
- **Register/attach repository dialogs:** show canonical identity and selected scope; distinguish global registration from attaching to a task. Never silently turn a dirty existing checkout into a task worktree.
- **Window close, app quit and recovery:** distinguish closing a window, explicitly quitting the app and a crash/restart. Before full quit with live sessions, show actual handoff capability and affected agents; offer only a supported handoff, stop sessions, or cancel quit. Do not promise background survival without validated handoff. After crash/failed handoff, surface orphan-process, duplicate-session, worktree and data-corruption/migration reconciliation choices; do not replay uncertain privileged actions.
- **Reopen / reconciliation:** restore the fixed window Space, selected Task, repo, editor tabs, rail/sidebar/terminal visibility and pending attention. Reconcile session/worktree/process evidence before showing confident status; uncertain state is `Unknown` or `Reconciling` with an explanation.

### Space screens

- **Space Overview:** intent, active tasks, verified progress/evidence, agent attention, recent decisions, repository health and next human actions. Never invent completion percentages.
- **Product Intent:** versioned product contract, goals, constraints, assumptions and requirements traceability.
- **Architecture:** baseline, boundaries, dependencies, protected areas, proposals and review status.
- **Space Tasks:** filterable task list with objective, acceptance, state and attention; create/open task. The dedicated Tasks rail panel is the primary task browser and task-route navigator.
- **Space Decisions:** decisions and proposals, provenance, scope, revision and human outcome.
- **Space Activity:** scoped event timeline.
- **Space settings:** overrides and effective configuration, inherited global defaults visible.

### Task screens

- **Task Overview:** objective, acceptance criteria, selected repos/worktrees, assignments, attention, review/verification state and next human actions. No inferred completion from a finished CLI turn.
- **Task Workspaces:** one row per attached repository with canonical name, task worktree path/branch, base revision, dirty/change state and integration state. Support repository switching without replacing task identity.
- **Editor / Task Cockpit (default):** file tree grouped by repository; editor/document tabs; code-first central surface; optional right inspector; right native CLI terminal with one agent selector; optional bottom Problems/Output drawer; explicit repo/worktree and branch identity.
- **Task Agents:** task-scoped agent list and assignment summaries. Opens the Agent Tree pre-filtered to this task.
- **Task Changes:** per-repo diff and provenance for human edits, agent edits, staged/unstaged and submitted changes. Preserve the baseline and show stale snapshots.
- **Task Reviews:** change set, reviewers, architecture impact, acceptance criteria, comments/decision and review status. Review acceptance remains distinct from integration.
- **Task Verification (also a dedicated rail destination):** scoped commands/runs, result, timestamp, repo/base revision, logs/evidence, reviewer and failure/flaky/missing-check states. Only mark verified on evidence. A global route prompts for or preserves task/repo scope.
- **Task Decisions:** task-scoped product, architecture, permission and review decisions.
- **Task Activity:** sequenced task timeline, including agent/session/turn transitions, approvals, repo changes, verification and integration.
- **Task settings:** scoped configuration and effective global/Space/Task values.

The **Tasks rail** is the primary task browser. The **Explorer rail** stays focused on the selected task's multi-repository file tree so admin routes do not push files below a long list of task links.

### Agent Tree page

Provide a dedicated, full center-page view reachable from the Agent Tree rail icon. It has filters and a **depth-0–2 hierarchy** grouped by Space → Task → Agent. Each row exposes, with label plus icon/semantics:

- stable Agent identity and parent/delegated-child relationship;
- runtime/CLI and capability/readiness state;
- session and current turn, kept distinct;
- task, assigned repository workspaces, worktree/branch and scope;
- current attention state: `Needs human`, `Working`, `Review ready`, `Blocked on dependency`, `Failed`, `Idle`, or `Unknown / Reconciling`;
- source, confidence and observed time when status is inferred or stale;
- pending request count, changed files and last meaningful event.

Select a row to open the inspector for identity, assignment, runtime capabilities, session/turn evidence, delegated children, assigned repos, terminal, transcript, TODO, memory, artifacts, approvals and history. **Inspect** navigates to the exact task/worktree/file/diff and focuses the matching terminal session without losing current context. **Intervene** offers only capability-supported ask/guide/redirect/interrupt/terminate actions, shows impact on children, and audits the result. Unsupported actions are disabled with an explanation; a CLI prompt is never conflated with a control-plane protected-file approval.

For `awaiting_input`, show the typed reason and its matching action: native CLI permission (answer only via a validated adapter, otherwise focus terminal), control-plane policy approval (open the revision-bound Inbox request), agent clarification (show the question and let the human answer/guide), or external dependency (show owner/detail and let the human resolve or keep explicitly blocked). These states never collapse into one generic “waiting” badge. PTY-inferred signals remain labeled as inferred.

### Inbox and approval/review screens

- **Global Inbox:** prioritize policy/security approvals, product/architecture decisions, failure/reconciliation, ready-to-review changes, then informational events. Filter/group without erasing independent requests.
- **Approval detail:** exact operation, targets/paths, agent/runtime/task/session/turn, rationale, risk, policy basis/revision, proposal digest/revision, evidence, expiry/staleness and resulting decision receipt. Show proposed diff/command when available. Approve/deny only the displayed version-bound scope; disable decisions for expired, changed or superseded proposals. Native CLI permission prompts route through a validated adapter or focus the real terminal; they are not equivalent to AgentSpaces authorization.
- **Dual-gate request:** when an operation requires both a native CLI permission response and a separate AgentSpaces policy grant, display both independently with source and status. Keep the operation waiting until both required grants are obtained; satisfying one must never imply or grant the other.
- **Review workspace:** per-repo changed files and side-by-side/unified diff; provenance; base and proposal revisions; architecture impact; test evidence; reviewer decision. Integrate is a separate, explicit, audited step and shows partial multi-repo outcomes.

### Task and context setup dialogs

- **Create Task:** goal/acceptance, one or more registered repositories, per-repository worktree plan, branch/base, assignment plan and review-before-create. Cover repo busy, branch collision, disk shortage, partial worktree failure/rollback/retry and cancel/reopen draft.
- **Launch Agent / Context Preview:** choose supported runtime; check actual installation, authentication and adapter capabilities; choose task/repo/path scope; show compiled context package before launch. The preview/receipt identifies pinned Product Intent/contract revision, PACT, Space/repo architecture, Task acceptance, applicable repository instructions, selected snippets and conflicts, package digest/revision, and actual runtime-specific injection method. Do not override vendor instructions or repo instructions. After launch, make the receipt inspectable; if source contracts change, flag stale context and require explicit reconciliation rather than silently rewriting an active assignment.
- **Human intervention:** ask, guide, redirect, interrupt or terminate only when adapter/runtime capability supports it. Show effects on child agents, pending operations and task state; require confirmation for irreversible termination; record the action and outcome.
- **Command palette and confirmations:** `Cmd/Ctrl+K` opens searchable navigation/actions; Escape returns without losing context. Use dialogs for create/register/launch and irreversible confirmation; do not turn contextual terminal, inspector, editor tabs or approval detail into separate navigation destinations.

### Other shared screens

- **Search:** query Spaces, Tasks, files, agents, approvals and activity; keyboard navigation; grouped and permission-aware results. Empty, no-match, stale and restricted-result states.
- **Activity:** global timeline with source/confidence and causal links. Terminal output is not treated as authoritative control state.
- **Settings & Diagnostics:** runtime discovery/auth readiness and capabilities; effective policy; resource limits; sandbox capability/status; database/health; privacy/retention; data/event export. Never claim a protection the host/runtime cannot provide.

## Navigation and context preservation

- Selecting a task establishes a task context. Selecting a repository changes only the active task repository/worktree; it does not silently switch tasks.
- Opening a source file creates/selects a document tab. Tabs are documents, not global destinations; tabs can be grouped per repo while retaining repo identity.
- The right terminal dock is a persistent panel with one agent selector; runtime and session are derived from the selected agent. Selecting an agent focuses that session; it does not start, stop or authorize it. Preserve scrollback/selection where supported and label the task/worktree. The optional bottom drawer contains Problems/Output only, never a duplicate CLI session.
- The CLI terminal is the only interactive agent surface. It shows the selected agent, runtime, session and task; focusing a session does not launch or authorize it. Agent Tree and Inbox expose structured status, assignments, approvals and message/request records, not a live chat. Proposed agent-to-agent communication uses typed task-scoped Control Plane message/request/reply records delivered only through a supported new CLI invocation at a safe turn boundary; see `AGENT_COLLABORATION.md`. Do not scrape terminal output or inject commands to simulate peer messaging.
- Inbox, Search and Activity deep links open the owning Task → Repository Workspace → file/diff/terminal or request, and establish a Back target that restores prior route, selected tree row, tabs, panel widths and terminal session.
- The global command palette (`Cmd/Ctrl+K`) searches/navigates to Space, Task, repo/file, Agent, approval and command. Escape closes an overlay without discarding the current work context.
- Persist the fixed Space identity per window, selected Task/repo/file, left sidebar destination/collapse state, right terminal visibility, selected agent/runtime/session and document tabs per task. On restart, reconcile authoritative backend state before restoring actionable controls.

## Journeys the screen map must support

1. **First run and setup:** welcome → choose data location → detect Git/runtimes/capabilities → create Space (name/intent/constraints/review) → register or reuse repositories → Space Overview.
2. **Create task:** Tasks rail → define goal and acceptance → select registered repos → inspect task worktree plan → create → Task Overview → Editor.
3. **Code with agents:** Task Editor → launch flow checks CLI/auth/capabilities → inspect compiled context preview/receipt and scope → launch → Agent Tree shows session/turn evidence → select agent to focus its task worktree and terminal → edit/inspect code.
4. **Handle attention:** Agent Tree or Inbox → select actionable item → navigate to exact Task/Agent/session/repo/diff → inspect evidence → take supported intervention or typed awaiting-input action → record result and return to prior view.
5. **Protected change approval:** Inbox notification → Approval detail → inspect exact operation, revision, target and diff → separately satisfy every required native CLI and policy gate → stale/changed request fails closed → observe decision receipt.
6. **Review and verify:** Source Control → Changes/Reviews → inspect each repository independently → request changes/accept review → Verification with scoped evidence → explicit per-repo integration → task-level aggregate verification; preserve partial failure.
7. **Search and return:** `Cmd/Ctrl+K` → find entity → open in task context → Back restores prior route and pane state.
8. **Close/reopen/crash:** distinguish window close from full quit; show supported handoff/stop/cancel choice → on restart reconcile sessions, worktrees, event cursor and approvals; show orphan/unknown states rather than replaying stale decisions.

## Empty, loading, and error states

All views need keyboard-focus visibility, screen-reader labels, reduced-motion behavior, explicit unknown status, and no color-only state. Loading should be local and bounded; use skeletons for data panels, defer editor/diff/terminal/LSP initialization until selected, and virtualize large trees, agent lists, logs and diffs.

| Surface | Empty / first-use | Loading | Error / degraded |
|---|---|---|---|
| Welcome / Spaces | No Space yet; create/open affordance | Directory scan and migration progress | No Git, path denied, offline, duplicate/migration issue; preserve draft and recovery steps |
| Create Space / Repository Registry | No draft or no registered repos; explain create/register | Validate and canonicalize path, inspect repo and save draft | Duplicate/incomplete Space, not-a-repo/bare/duplicate repo, moved/deleted path, permissions or dirty checkout; keep draft and report exact path/state |
| Tasks / Workspaces | No tasks; no repos attached | Task and worktree resolution | Repo moved/deleted/permission denied; dirty/busy repo, branch collision, insufficient disk, partial worktree creation |
| Agent launch / Context Preview | No compatible runtime or no assignment context yet | Check capabilities and compile pinned context with receipt | Missing/unauthenticated CLI, unavailable source contract, context conflict/stale package or unsupported injection; block or require explicit reconciliation |
| Editor / files | Empty repo/task explanation; binary/unsupported file message | Lazy editor, file read and index activity | External file change, moved file, encoding/binary, concurrent edit/conflict; protect unsaved human buffer |
| Agent Tree / Agents | No agents; explain launch path | Snapshot then event subscription/cursor reconciliation | CLI missing/auth expired, startup timeout, crash/lost session, stale heartbeat, truncated output; distinguish CLI permission, policy approval, agent clarification and external dependency; mark unknown/reconciling with source |
| Terminal | No session selected; choose existing session or launch | Connecting/replaying bounded output | Disconnected, unsupported input/intervention, truncated scrollback; keep control events visible |
| Inbox / approval | Inbox clear; no approvals | Fetch request and proposal snapshot | Expired/stale/superseded revision, evidence unavailable, conflict, unsafe/unsupported decision route, one of two required grants missing; disable action and explain |
| Changes / Reviews | No changes yet; no submitted review | Resolve base/diff and provenance | Stale base, conflict, unavailable repo, protected path, failed test/review, partial multi-repo result |
| Verification | No checks configured or no evidence | Running/queued/cancelled checks | Missing/flaky check, command failure, partial success, unavailable evidence; do not mark verified |
| Activity / Search | No events or no matching results | Cursor-based events/indexing | Gaps, stale index, restricted or archived result; disclose limitation and allow refresh/reconcile |
| Settings / Diagnostics / Recovery | Defaults with effective scope shown; no diagnostic issues | Capability/health and process/worktree reconciliation | Invalid schema, precedence conflict, policy escalation, unsupported host isolation, failed handoff, orphan/duplicate session or data corruption; retain last valid setting and require explicit recovery choice |

## Scope boundary and implementation truth

This is a screen/navigation recommendation, not approval of a new architecture or implementation. Product and architecture specifications describe required behavior, while [`MODULE_DESIGN.md`](../../docs/MODULE_DESIGN.md) remains a proposal. Per the current prototype validation handoff, basic close/reopen view-state persistence and revision-bound human decision records have been exercised, alongside core UI/worktree/approval/diff flows. That evidence does **not** establish policy enforcement at execution time or native CLI permission mediation. Full process/worktree reconciliation, orphan recovery, background supervisor handoff, and crash recovery remain unproven. The screenshots in this folder do not demonstrate the full screen map, real editor semantics, operational capability, sandbox guarantees, or live attention accuracy. Agent Tree hierarchy/intervention, full Verification/Integration flows, context package preview/receipt and settings precedence remain unimplemented in the current prototype unless separately evidenced. Keep every claim scoped to tested evidence and source-of-truth records.

## Current design review

The one-window-per-Space hierarchy and right-side terminal-only interaction are confirmed. `screenshots/v3/` shows a superseded custom chat pane; current illustrative captures are in `screenshots/v4/`. The right terminal is a static design sample and is not a connected PTY or runtime evidence. Task selection scopes the terminal agent selector; the model remembers the last selected agent per Task and shows an explicit empty state where no agent is assigned.
