# UI model handoff

Status: screen inventory ready for supervisor review; implementation remains blocked on explicit user design approval.

## Ownership and scope

- Owner: `/root/luna_ui_model` (GPT-6 Luna).
- Owns only `/workspace/agentspaces-dev/design/ide-model/` and these `ui-model` operational records.
- User steering: code-first IDE modeled on Prowl's agent attention; expose screens through togglable VS Code-style left navigation; include a dedicated Agent Tree page; keep editor central by default; use GPT-6 Luna for implementation. The existing model screenshots are illustrative, not accepted design or runtime evidence.
- No production UI edits, screenshot changes, integration, publishing or commit are authorized in this assignment.

## Source of truth

Read the current `UX_PRODUCT_SPEC.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `MODULE_DESIGN.md`, `PACT.md` and prototype `HANDOFF.md` directly. User steering takes priority. `SCREEN_MAP.md` is a reviewable navigation recommendation, not a new architecture baseline. `MODULE_DESIGN.md` remains proposed.

## Deliverables

- `design/ide-model/SCREEN_MAP.md`: complete navigation and screen inventory, Agent Tree specification, journeys, context preservation, empty/loading/error coverage and implementation truth boundary.
- `design/ide-model/README.md`: design-model scope and links.
- Recommended 10-item rail: Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity, Settings. Explorer prioritizes the selected task's multi-repo file tree; Tasks owns task routes; Source Control owns Changes/Reviews/Integration.
- Existing screenshot/static model remains unchanged.
- This folder holds `ASSIGNMENT.md`, `MEMORY.md`, `TODO.md`, `TRANSCRIPT.md`, `CHECKPOINT.md` and this handoff.

Supervisor and read-only E2E review are incorporated. The map distinguishes tested revision-bound human decision records and basic close/reopen view persistence from unproven execution-time enforcement, native CLI prompt mediation, process/worktree reconciliation and background handoff.

## Review route and stop condition

Send the supervisor a concise proposed sidebar map for user review. Await user approval or corrections before any production UI work. Keep any later visual changes within the explicitly approved model/scope, and continue screenshot review before integrating.
