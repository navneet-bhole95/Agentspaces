# Revised layout and agent-interaction proposal

**Status:** current design direction after user confirmation. It supersedes the v3 custom chat mock. The right-side native CLI terminal model and v4 screenshots are ready for independent review; screenshots are explicitly illustrative, not PTY evidence.

## Confirmed workspace model

- One application window is bound to one Space. Multiple windows can represent different Spaces.
- Tasks are selected and managed inside that Space window. The current Task scopes repository worktrees, assignments, approvals and verification.
- Keep the editor central. The ten left-rail destinations remain the current navigation proposal, scoped to the active Space; do not add a second Space selector that implies Spaces are nested inside a Task.
- The selected agent/runtime session is chosen from the terminal surface. Selecting focuses an existing session; it does not launch, authorize, or change its runtime capabilities.
- AgentTree remains the dedicated hierarchy/supervision destination. It should select an agent and focus that agent's native CLI terminal, with assignment/status/context details available as ordinary inspection data.

## Terminal interaction

There is no custom Codex or Claude chat UI. The user interacts through the selected runtime's native CLI/PTy terminal. Keep the agent selector and session identity visible beside the terminal. The terminal is one process I/O surface, separate from Agent Tree attention, approvals, task state and verification. The user confirmed the terminal belongs on the right. The right dock contains only the agent/session selector and the selected runtime’s terminal surface. It does not contain custom messages, assistant wrappers, or a composer. Agent Tree hierarchy and task/approval details remain in their own destinations.

The existing prototype's CLI invocation is noninteractive and is **not** proof of a real PTY. The v4 pane is a terminal-shaped design sample with local-only mock typing; it never sends commands and must not be described as live Codex/Claude runtime evidence.

## How agents can communicate

[`ARCHITECTURE.md`](../../docs/ARCHITECTURE.md) defines logical parent-child delegation mediated by the Control Plane, selective versioned context inheritance, independent assignment/memory/TODO/transcript/checkpoint records, and parent verification. It does not establish arbitrary peer-to-peer live chat. [`MODULE_DESIGN.md`](../../docs/MODULE_DESIGN.md) separates high-volume PTY output from typed control/events and describes adapter capabilities as explicit. Therefore, a visual model should not show one agent typing into another agent's terminal or invent an always-live chat channel.

See [`AGENT_COLLABORATION.md`](AGENT_COLLABORATION.md) for the concrete typed task-message proposal. In the proposed first version, messages are durable Control Plane records and are delivered only through a new supported CLI invocation. If the recipient is busy, the message remains queued until a safe launch boundary; automatic scheduling is allowed only for an already-authorized assignment after process, context, policy, workspace and budget checks. No keystroke injection, PTY scraping or custom chat surface. This remains a proposal, not a claim that delivery or scheduling exists today.

## Current model choices

- Right dock: native CLI terminal plus one agent selector. Runtime and session identity derive from the selected agent so they cannot drift apart.
- The Agent Tree rail destination shows the depth-0–2 hierarchy in the center; selecting a row updates the right terminal selector. Details and context stay in the Agent Tree inspection surface.
- Optional bottom drawer is limited to Problems/Output/Debug output; it never duplicates an agent terminal.
- The window represents the fixed Northstar Space. The Tasks destination selects a task within that window. Opening a different Space requires another window.
- The ten left-rail destinations are Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity and Settings.

The v3 screenshots remain an archived design iteration whose custom chat pane is superseded. The current terminal-only screenshot set is in `screenshots/v4/`.
