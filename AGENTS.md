# AgentSpaces repository instructions

Use GPT-6.1 Terra or GPT-6 Luna for subagents on this repository. Use a different model only when the user specifically asks for it. Give each subagent its assignment, workspace context, file ownership and verification criteria.

Follow the [Engineering PACT](instructions/ENGINEERING.md) when designing, implementing, or reviewing changes.

For terminal UI changes, compare the running app with the agreed design in `design/terminal/`. Capture the updated app at relevant terminal widths and verify the interaction through the actual executable. Use an independent reviewer when the user requests one.

## Local AgentSpaces development

For an AgentSpaces-managed checkout, derive the Space and Task from the
`<workspace>/spaces/<space>/tasks/<task>/repos/<repo>` path. Confirm they match
the active client context and read the Task brief two levels above the checkout.
If outside such a checkout, do not infer an AgentSpaces registration from this file.
Read the workspace's `instructions/PACT.md` and linked workflow before Task work.
Use the configured AgentSpaces MCP server to register with the selected Space and Task.
Generate a fresh random registration key and keep it out of files, transcripts and messages.
Follow the returned briefing on start, resume and after compaction. Read SPACE.md,
TASK.md, approved Orders, your role and workflow rules, and existing notes before editing.
Use the paths returned by Bernard. Update ASSIGNMENT.md when scope changes, TODO.md
as each step changes and MEMORY.md with decisions, verification and next actions.
Check all three before pausing, delegating or reporting completion.
Pass the Space, Task and your Agent ID to native children so they can register themselves.
Report meaningful phase boundaries and blockers. A completed Run still needs verification of its work.
Read `docs/USING_AGENTSPACES.md` for the current workflow. Graph and learning features are deferred for V1.
