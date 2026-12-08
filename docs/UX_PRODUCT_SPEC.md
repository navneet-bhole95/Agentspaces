# AgentSpaces — Product Experience & UI Specification

**Status:** implementation-ready design brief, subject to usability validation. **Priority:** cohesive end-to-end flows and exceptional visual craft, not isolated mockups. **Stack:** Tauri 2, Rust/Tokio, React/TypeScript, Bun, SQLite. No Python backend, Vite, Electron, or VS Code extension.

## Product experience thesis
AgentSpaces is a calm, premium, agent-native IDE and control plane in one lightweight desktop app. The task is the central unit of work. Every visible status must correspond to an actual event or verified artifact. Optimize for scanning, trust, flow continuity, and control over many agents across multiple repos.

## Information architecture
- Global sidebar: Spaces, Tasks, Inbox, Activity, Settings. Space switcher and universal command palette.
- Space: Overview, Product Intent, Architecture, Tasks, Decisions, Activity. Non-owning repository references for discovery.
- Task: Overview, Workspaces (multiple repositories), Agents, Editor, Changes, Reviews, Verification, Activity.
- Task workspace: tree grouped by attached repository; worktree/branch identity explicit; editor tabs and per-repo diffs.
- Agent inspector: identity, runtime, session/turn, task, delegated children, assigned repos, terminal, transcript, TODO, memory, artifacts, pending approvals.
- Global inbox: native CLI prompts (when safely available), protected file requests, architecture changes, review decisions, verification failures; filters and grouping.

## Visual design direction
- Editorial, architectural, and exceptionally restrained: deep graphite and warm off-white surfaces; one muted accent (indigo/cobalt) for primary focus; amber only for pending attention; red only for danger; green only for verified outcomes.
- Crisp typography, 4/8px spacing rhythm, subtle separators, deliberate whitespace, very limited shadow; no gratuitous gradients, glowing cards, glassmorphism, or decorative status badges.
- Dense professional mode for IDE, more breathable overview mode for planning. Consistent 3-level hierarchy and accessible contrast.
- Default layout: 240px collapsible navigation; flexible main pane; optional 320px context inspector; bottom terminal drawer. All panels resizable, keyboard-accessible, and persist layout per task.
- Distinguish status through label + icon + accessible semantics, not color alone. Use skeletons and meaningful empty states. Honor reduced motion.
- Loading budget: defer Monaco, terminal, diff and LSP until needed; virtualize agent lists, file trees, logs, diffs; cap terminal history memory; no global polling loops.

## Core flows and their complete states
| Flow | Happy path | Required alternate / failure paths |
|---|---|---|
| First launch | Welcome → choose workspace/data directory → detect Git/CLIs → create Space | No Git; CLI absent; auth missing; permissions denied; offline; migration failed; recovery |
| Create space | Name, intent, initial constraints → review → create | Duplicate name; invalid path; cancel; incomplete intent; reopen draft |
| Register repository | Select local Git repo → canonicalize → inspect → register | Not a repo; bare repo; duplicate; moved/deleted path; permissions; dirty working tree |
| Create task | Space → goal/acceptance → attach 1+ repos → create worktrees → task overview | Repo busy; branch collision; insufficient disk; worktree creation partially fails; rollback/retry |
| Plan work | Future-state flows → architecture baseline → task assignments | Open assumptions; architecture change proposal; human rejection; scope revision |
| Start agent | Select runtime → check readiness/capabilities → compile context → preview permissions → launch | CLI missing; auth expired; unsupported adapter; sandbox unavailable; startup timeout |
| Monitor agents | Live agent tree → selected agent terminal and events → attention inbox | Output truncated; disconnected session; unknown status; crash; stale heartbeat; restart |
| Agent asks permission | Notification → inspect exact operation/revision/diff → approve/deny → resume | Expired proposal; changed revision; conflicting approvals; unsafe operation; cancel |
| Human intervention | Ask/guide/redirect/interrupt/terminate → audit → agent resumes/reconciles | Runtime does not support pause; child cascade; pending tool operation; restart |
| Edit code | Open task repo → file tree → edit → save → see changes | External file changes; concurrent agent edits; conflicts; file moved; binary file |
| Review changes | Per-repo diff → provenance → verification → accept/reject → integration | Stale base; test failures; conflict; protected file; multi-repo partial integration |
| Verify task | Run scoped checks → capture evidence → independent review → mark verified | Missing tests; flaky tests; partial success; tool failure; unverifiable claim |
| Close/reopen app | Persist state → handoff supervisor when required → reopen/reconcile | Failed handoff; orphan process; duplicate session; data corruption; safe recovery |
| Manage settings | Global/space/task override → preview effective config → save | Invalid schema; policy escalation; requires restart; revert; migration |
| Search and navigate | Cmd/Ctrl+K → find task, file, agent, approval → jump | No results; archived entity; permission-restricted result |

## Primary screens
1. **Space overview:** product goal, active tasks, progress grounded in verification, agent attention, recent decisions, repository health, next human actions. Never fake percent complete.
2. **Task cockpit:** task header with objective and acceptance criteria, repo switcher, agent status rail, center editor or task details, right inspector, bottom terminal; one-click focus on blocked agent.
3. **Agent command center:** hierarchical tree depth 0–2; runtime, current turn, worktree, heartbeat confidence, attention, ownership; inspector with terminal, event provenance, assignment and artifacts.
4. **Approval inbox:** prioritized requests; exact action and affected resources, risk, policy basis, revision fingerprint, evidence, impact, approve/deny; avoid blind approval of a generic terminal line.
5. **Review workspace:** per-repo changed files, staged/unstaged/agent-submitted changes, side-by-side diff, architecture impact, tests and reviewers; integration explicit and audited.
6. **Product & architecture:** versioned contract, future-state walkthroughs, user journeys, requirements-to-tests traceability, ADRs, protected boundaries and pending proposals.
7. **Settings & diagnostics:** CLI detection and capabilities, resource limits, sandbox status, effective policy, DB health, event export, privacy and retention.

## Interaction and accessibility requirements
- Command palette and keyboard navigation across spaces/tasks/agents/files; common actions exposed in context menus; predictable shortcuts.
- Context-preserving navigation: clicking a global approval opens task + relevant agent + exact diff/command, with back navigation restoring pane state.
- No destructive action without explicit confirmation when irreversible; reversible actions use undo where safe.
- Screen-reader labels for tree structure, state changes, approvals; WCAG AA contrast target; keyboard focus visible; no motion-only feedback.
- Responsive desktop layouts from compact laptop to ultrawide; multiwindow deferred until core flow proven.

## Evidence-backed state model
Keep separate `Task`, `Agent`, `RuntimeSession`, `Turn`, `ApprovalRequest`, `VerificationRun`, `IntegrationAttempt`. UI shows `unknown` when adapter evidence is insufficient. An agent's response ending never marks task complete. Approval is revision-bound and enforced by the control plane, not by presentation alone.

## Design system deliverables for Codex
Tokens (spacing, typography, colors, radius, elevation), component library (navigation, split panes, command palette, status, trees, inspector, diff, terminal, dialog, toasts, approval decision), loading/empty/error variants, accessible interaction specs, keyboard map, and screenshots of each core state. Implement real states before polishing microanimations.

## Performance and quality gates
Track cold start, idle memory, task switching, diff rendering, terminal backpressure, and 50+ agents/10+ repos scenarios. Exact thresholds to be set after baseline measurements on macOS, Linux, Windows. Never make native/security claims based on browser-only tests.

## Prototype delivery slices
A. App shell + onboarding + spaces/tasks + repo registry/worktrees, persisted.
B. Task cockpit + actual Codex and Claude adapters + live session/turn/attention, no fabricated data.
C. Real approval lifecycle + per-repo diffs + tests/verification + controlled integration.
D. Recovery/background supervisor + security backend validation + accessibility/performance polish.

## Definition of done
A user can install/run the desktop app, create a space, attach two real repos to a task, launch a real supported CLI, understand and respond to actual attention/approval, inspect edits and test evidence, verify and integrate changes, restart without losing authoritative state. Error and empty states above must be demonstrable, not only described.
