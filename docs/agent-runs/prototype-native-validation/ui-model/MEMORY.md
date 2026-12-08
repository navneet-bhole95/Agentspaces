# Memory

- Product direction: dense, code-first IDE; graphite and restrained indigo; clear keyboard focus; central code editor.
- Ten left destinations: Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity and Settings.
- One app window equals one fixed Space. Task selection and all destinations stay inside that window; another Space opens in another window.
- Right dock is a native CLI terminal surface and one agent selector. Selected agent determines runtime/session; Agent Tree selection synchronizes to it. No custom chat, assistant wrappers or composer. No connected PTY; local mock typing is never sent. Bottom drawer may show Problems/Output only.
- Agent-to-agent communication is proposed as durable task-scoped Control Plane records delivered only through a supported new CLI invocation at a safe boundary; see `design/ide-model/AGENT_COLLABORATION.md`. This does not claim backend implementation.
- Model content is illustrative. No production app code changed.
- Evidence boundary: prototype has tested basic close/reopen view-state persistence and revision-bound human decision records; execution-time policy enforcement, native CLI permission mediation, process/worktree reconciliation and background handoff remain unproven.
- Local headless Chromium/Playwright renders static HTML; no runtime container or test driver is used.
