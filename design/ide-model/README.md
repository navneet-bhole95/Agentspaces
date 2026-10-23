# AgentSpaces IDE design model

**Current design:** ten navigable, illustrative screens in a Prowl-inspired code-first IDE shell. One app window represents one fixed Space; Tasks are selected inside that window. The left activity rail contains ten destinations. The editor is central by default. The right dock is a native CLI terminal surface with a single agent selector, not a custom chat UI. It is explicitly marked as a static sample with no PTY connection; local typing is not sent anywhere.

The Agent Tree rail destination presents the depth-0–2 supervision hierarchy in the center and synchronizes selection to the right terminal. Task details and agent context remain in Tasks and Agent Tree screens. The optional bottom drawer is for Problems/Output only. See [SCREEN_MAP.md](SCREEN_MAP.md), [REVISED_LAYOUT_PROPOSAL.md](REVISED_LAYOUT_PROPOSAL.md), and [AGENT_COLLABORATION.md](AGENT_COLLABORATION.md) for the navigation and proposed task-scoped agent-message design. All backend/runtime behavior remains unimplemented by this visual model.

[Open the screenshot gallery](gallery.html), [open the navigable design model](workspace.html), or download [the current-only v4 review package](ide-model-review-v4.zip). The v3 screenshots are archived and superseded because they showed a custom chat dock. The current v4 screenshots are listed below.

## Ten left-rail destinations

| # | Destination | Purpose | Screenshot | Model view |
|---|---|---|---|---|
| 1 | **Explorer** | Browse the selected Task’s multi-repository files with the editor as the central work surface. | [screenshots/v4/01-explorer.png](screenshots/v4/01-explorer.png) | [Open Explorer](workspace.html?view=explorer) |
| 2 | **Search** | Find files, tasks, agents, approvals and activity in the current Space. | [screenshots/v4/02-search.png](screenshots/v4/02-search.png) | [Open Search](workspace.html?view=search) |
| 3 | **Source Control** | Select the active Task, then inspect its per-repository Changes, Reviews and Integration; branch and repo count follow the selected Task. | [screenshots/v4/03-source-control.png](screenshots/v4/03-source-control.png) | [Open Source Control](workspace.html?view=source) |
| 4 | **Tasks** | Review objectives, acceptance criteria, repository worktrees and assignments. | [screenshots/v4/04-tasks.png](screenshots/v4/04-tasks.png) | [Open Tasks](workspace.html?view=tasks) |
| 5 | **Agent Tree** | Supervise the depth-0–2 Space → Task → Agent hierarchy; selection focuses that agent’s right-side CLI terminal. | [screenshots/v4/05-agent-tree.png](screenshots/v4/05-agent-tree.png) | [Open Agent Tree](workspace.html?view=agents) |
| 6 | **Inbox** | Handle exact-scope approvals, clarifications, review decisions and health alerts. | [screenshots/v4/06-inbox.png](screenshots/v4/06-inbox.png) | [Open Inbox](workspace.html?view=inbox) |
| 7 | **Verification** | Inspect per-repository runs, results, logs and evidence. | [screenshots/v4/07-verification.png](screenshots/v4/07-verification.png) | [Open Verification](workspace.html?view=verification) |
| 8 | **Product & Architecture** | Read versioned product intent, architecture boundaries and decisions. | [screenshots/v4/08-product-architecture.png](screenshots/v4/08-product-architecture.png) | [Open Product & Architecture](workspace.html?view=product) |
| 9 | **Activity** | Follow a filtered timeline of task and agent events. | [screenshots/v4/09-activity.png](screenshots/v4/09-activity.png) | [Open Activity](workspace.html?view=activity) |
| 10 | **Settings** | Inspect scoped runtime, policy, appearance and diagnostics settings. | [screenshots/v4/10-settings.png](screenshots/v4/10-settings.png) | [Open Settings](workspace.html?view=settings) |

## Validation boundary

Screenshots were rendered from the local static model at 1600×1000. The shell was checked at 1280×820 and 1600×1000 for all ten destinations. Selector changes and Agent Tree selection synchronize the selected agent/runtime/session identity. Browser testing confirms Agent Tree depth, collapse/expand, runtime filter and selection behavior, plus Task-scoped selector choices and per-Task selection persistence. The bounded Source Control review passed all three Tasks across Changes, Reviews and Integration, including task-derived branch/repository count and file-to-diff selection. No actual CLI process, PTY, message delivery, approval enforcement or backend is connected; the terminal remains an illustrative static design surface. The independent UI E2E review passed all ten routes, 20/20 viewport-route checks, 7/7 interaction groups and 10/10 gallery images. The agent-collaboration proposal is separately frozen by its architecture owner. See `review/visual_review.json`, `review/task_scope_review.json` and `review/source_control_review.json` for local browser checks.
