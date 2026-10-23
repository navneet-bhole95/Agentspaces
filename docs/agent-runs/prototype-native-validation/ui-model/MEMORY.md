# Memory

- Product direction: dense, code-first task IDE; Prowl-inspired attention; graphite and indigo with restrained amber; visible keyboard focus.
- Approved destinations: Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity, Settings.
- Shell preserves selected task/editor/terminal context while destinations change. Agent Tree shows depth 0–2 with selected assignment, context provenance, operational docs and typed intervention states. Approval decisions and native CLI permission prompts remain distinct.
- Model contents are deliberately illustrative. The banner, screen copy, gallery and README state that they are not runtime evidence.
- Evidence boundary: prototype has tested basic close/reopen view-state persistence and revision-bound human decision records; execution-time policy enforcement, native CLI mediation, process/worktree reconciliation and background handoff remain unproven.
- Rendering uses local headless Chromium via Playwright `set_content`; no runtime container or test driver is used.
