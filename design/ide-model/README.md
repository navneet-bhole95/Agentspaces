# AgentSpaces IDE design model

This folder contains a static, interactive visual prototype of the approved 10-destination screen map. It is separate from the native application; all runtime, agent, policy, repository and verification records are illustrative and are not backend evidence.

Open [gallery.html](gallery.html) for all ten labeled screenshots and direct links into the model. Start the standalone model at [workspace.html](workspace.html), or read the full navigation and journey inventory in [SCREEN_MAP.md](SCREEN_MAP.md).

The responsive shell uses a VS Code-style activity rail, a togglable secondary sidebar, a persistent task/editor context, an Agent Tree with a selected-agent inspector, and a separate Codex/Claude terminal drawer. The model supports navigation, Agent Tree expand/collapse and filtering, result/task selection, inspector tabs, and sample state changes. Backend actions are labeled as illustrative or unavailable.

## Review screenshots

All final review captures are 1600×1000 PNGs under `screenshots/v2/`:

1. [Explorer](screenshots/v2/01-explorer.png)
2. [Search](screenshots/v2/02-search.png)
3. [Source Control](screenshots/v2/03-source-control.png)
4. [Tasks](screenshots/v2/04-tasks.png)
5. [Agent Tree](screenshots/v2/05-agent-tree.png)
6. [Inbox](screenshots/v2/06-inbox.png)
7. [Verification](screenshots/v2/07-verification.png)
8. [Product & Architecture](screenshots/v2/08-product-architecture.png)
9. [Activity](screenshots/v2/09-activity.png)
10. [Settings](screenshots/v2/10-settings.png)

Earlier visual references remain in `screenshots/` as `coding-cockpit.png` and `approval-review.png`. An initial Agent Tree capture is retained as `screenshots/v2/agent-tree.png`; the final Agent Tree screenshot is `05-agent-tree.png`.

The proposed screen map distinguishes tested revision-bound human decision records and basic close/reopen view persistence from unproven policy enforcement, native CLI permission mediation, process/worktree reconciliation and background handoff. This model does not claim those capabilities.
