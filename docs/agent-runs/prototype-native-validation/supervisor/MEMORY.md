# Supervisor — operational memory

- User wants the app actually running, tested, screenshotted, and isolated on a prototype branch.
- Accepted live Codex-only testing. Claude has real setup-required state; no alternative local backend needed.
- User explicitly requested Luna implementation/testing subagents and AgentSpaces-like operational records; root now supervises only.
- Canonical source docs are pinned in ../context-manifest.json and remain unchanged. Historical proposals are not silently approved.
- Verified personally: private repository access; baseline handoff import; prototype branch exists remotely; actual task screenshot; focused revision-bound approval transaction and lifecycle-race fixes in diff. Original injected Codex auth failed on host and container; separate user device login succeeded. The tester now reports genuine no-tool inference success but a namespace block on reading files.
- Do not accept a blocked file-read as a successful end-to-end agent session. Configure the nested runtime to support the requested native read-only sandbox and test actual file access plus denied writes.
