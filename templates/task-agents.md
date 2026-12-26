# AgentSpaces Task · {space} / {task}

First action in this Task, before any shell, read, search or environment lookup, is one registration call. In OpenCode use `agentspaces_register_agent` with `space="{space}"`, `task="{task}"`, a short activity and your private registration_key. On a new Run choose a fresh high-entropy key of 16–512 characters without whitespace. Never search for it in files or environment variables. For an authorized takeover also supply resume_agent_id. Do not run another tool in parallel. If registration fails, stop and report why.

These instructions cover this Task and every checkout inside it. Confirm the selected Space is `{space}` and Task is `{task}`. Resolve a conflicting launcher or checkout before proceeding. The governing document is [the workspace PACT](../../../../instructions/PACT.md).

If disconnected, stop and reconnect using `agentspaces --connect task open {space} {task} --client <client>`.
