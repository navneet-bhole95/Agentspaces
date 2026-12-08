# Checkpoint

Status: v4 terminal-only static design model is implemented and source-frozen for independent E2E review. It supersedes v3 custom-chat screenshots.

- Source: `design/ide-model/workspace.html`, `workspace.css`, `workspace.js`.
- Screen inventory: `design/ide-model/SCREEN_MAP.md`.
- Confirmed shell: one window per fixed Space; Tasks within it; ten left rail destinations; editor central; right native CLI terminal plus one selector; no chat/composer; no live PTY. Agent Tree selection syncs to the terminal selector. The selector is Task-scoped and remembers the last agent per Task; Tasks without assignments show an explicit empty state.
- Explorer no longer has an always-visible task/agent/worktree inspector column. The editor spans the center between file sidebar and right terminal.
- Current screenshots: `design/ide-model/screenshots/v4/01-explorer.png` through `10-settings.png`, all 1600×1000.
- Gallery and purpose table: `design/ide-model/gallery.html` and `README.md`.
- Local Playwright checks: all ten routes, Agent Tree depth 0–2, collapse/expand, runtime filtering and selection, terminal selector identity, task-switch/empty-state behavior (`review/task_scope_review.json`), no browser exceptions, no global or screen overflow at 1280×820 and 1600×1000.
- Independent E2E review is pending on frozen v4. Package only after it passes; exclude old v3 custom-chat assets from any “current” package.
- Production application remains unchanged; no commit or push.
