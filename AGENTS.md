# AgentSpaces repository instructions

Use GPT-6.1 Terra or GPT-6 Luna for subagents on this repository. Use a different model only when the user specifically asks for it. Give each subagent its assignment, workspace context, file ownership and verification criteria.

Follow the [Engineering PACT](instructions/ENGINEERING.md) when designing, implementing, or reviewing changes.

For terminal UI changes, compare the running app with the agreed design in `design/terminal/`. Capture the updated app at relevant terminal widths and verify the interaction through the actual executable. Use an independent reviewer when the user requests one.
