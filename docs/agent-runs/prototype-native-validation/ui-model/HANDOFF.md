# UI model handoff

Status: the static v4 model is implemented, captured and locally checked. Independent E2E review of the frozen terminal-only model is pending before packaging.

## Ownership and boundaries

- Owner: `/root/luna_ui_model` (GPT-6 Luna).
- Scope: `/workspace/agentspaces-dev/design/ide-model/` and these operational notes.
- User authorized the ten-screen design prototype. This does not authorize production integration or runtime claims.
- All data and backend-dependent controls are illustrative. The right pane is a terminal-shaped sample; no PTY is connected and mock typing is not sent.

## Confirmed shell

The left activity rail has Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity and Settings. One app window is bound to one Space; tasks are selected inside it. The Explorer editor uses the full center region. A right-side native CLI terminal pane has one agent selector; selected agent determines runtime/session, and Agent Tree selection syncs to it. There is no chat pane, assistant wrapper, composer, or bottom copy of the agent terminal. The optional bottom drawer is Problems/Output only.

Agent-to-agent communication is documented as a proposal in `design/ide-model/AGENT_COLLABORATION.md`; no broker or delivery backend is claimed.

## Review artifacts

- Gallery: `design/ide-model/gallery.html`.
- Navigable model: `design/ide-model/workspace.html`.
- Screenshot index and purpose table: `design/ide-model/README.md`.
- Navigation/scope inventory: `design/ide-model/SCREEN_MAP.md`.
- Current 1600×1000 captures: `design/ide-model/screenshots/v4/`.
- v3 chat-pane assets are superseded and must not be treated as current.

## Checks and next step

Local Playwright validated all ten routes, Agent Tree collapse/expand/filter/selection, right selector synchronization, and both 1280×820 and 1600×1000 without global/screen overflow or browser exceptions. E2E is reviewing the frozen v4 model and gallery. Package only after that review. Wait for user visual review before any production app integration.

The screen map distinguishes tested revision-bound human decision records and basic close/reopen persistence from unproven execution-time policy enforcement, native CLI permission mediation, process/worktree reconciliation and background handoff.
