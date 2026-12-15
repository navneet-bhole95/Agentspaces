# AgentSpaces · {space}

Before any source inspection, edit, command or delegation, identify your Task under this Space. If the Task is unclear ask the owner. Do not select one by recency.
Read its AGENTS.md. Every agent, including a child or a resumed client, must call register_agent for that Task before working. Children supply parent_agent_id. Verify the returned Space, Task, Run and checkout, read the briefing, and maintain ASSIGNMENT.md, TODO.md and MEMORY.md.
On resume_choice ask which identity to continue or whether to start separately. Never invent a credential to resume. If MCP is unavailable stop and reopen with agentspaces task open {space} <task> --client <client>.
