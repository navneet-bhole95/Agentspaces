# AgentSpaces repository instructions

Use GPT-6.1 Terra or GPT-6 Luna for subagents on this repository. Use a different model only when the user specifically asks for it. Give each subagent its assignment, workspace context, file ownership and verification criteria.

Follow the [Engineering PACT](instructions/ENGINEERING.md) when designing, implementing, or reviewing changes.

For terminal UI changes, compare the running app with the agreed design in `design/terminal/`. Capture the updated app at relevant terminal widths and verify the interaction through the actual executable. Use an independent reviewer when the user requests one.

## Local AgentSpaces development

For an AgentSpaces-managed checkout, derive the Space and Task from the
`<workspace>/spaces/<space>/tasks/<task>/repos/<repo>` path. Confirm they match
the active client context. Outside an AgentSpaces Task, skip this section.
For managed work, follow the Task's `../../AGENTS.md` from this checkout.
Confirm the Task, then call Bernard's MCP `register_agent` before Task work.
Read the entire workspace PACT.md at `pact_path` and the returned workflow,
role, documentation rules, Space and Task briefs and your three existing notes.
Apply the relevant boundary, flow and check in ASSIGNMENT.md before editing.
Repeat on resume or compaction, reusing your Run key privately.
Keep TODO.md and MEMORY.md current. Check all three files before pausing,
delegating or reporting completion. Give children the Space, Task and parent
Agent ID. Keep credentials out of files and messages. Report meaningful blockers
and outcomes to Bernard. A completed Run still needs verification.
Read `docs/USING_AGENTSPACES.md` for the current workflow.
