# UI model handoff

Status: the responsive static design prototype is implemented, captured, visually inspected, and passed E2E read-only review. The artifacts are ready for user design feedback.

## Ownership and boundaries

- Owner: `/root/luna_ui_model` (GPT-6 Luna).
- Files: `/workspace/agentspaces-dev/design/ide-model/` and these `ui-model` operational notes.
- User authorized the ten-screen design prototype. This does not authorize production app/backend integration, runtime claims, publishing or commits.
- All mock data and backend-dependent actions are labeled illustrative/unavailable. The prototype is not evidence of runtime enforcement.

## Review artifacts

- Gallery: `design/ide-model/gallery.html`.
- Standalone navigable model: `design/ide-model/workspace.html`.
- Exact screenshot index: `design/ide-model/README.md`.
- Navigation/scope inventory: `design/ide-model/SCREEN_MAP.md`.
- Ten 1600×1000 captures: `design/ide-model/screenshots/v2/`.
- Portable package: `design/ide-model/ide-model-review.zip`.

## Checks and next step

All ten destinations rendered without browser exceptions at 1600×1000. The shell was checked at 1280×820 with every rail destination present and no global horizontal overflow. Agent Tree collapse/expand, runtime filter and agent selection were exercised. E2E Luna independently verified all routes/assets, Agent Tree selection/filter/collapse, screenshots and compact viewport; no material defects were found. Review evidence is under `design/ide-model/review/`. Wait for user design review before integrating any screen into the runtime app.

The screen map distinguishes tested revision-bound human decision records and basic close/reopen persistence from unproven execution policy enforcement, native CLI permission mediation, process/worktree reconciliation and background handoff.
