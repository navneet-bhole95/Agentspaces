# AgentSpaces

AgentSpaces tracks Tasks, approvals and agent activity across coding clients. The current application is the Rust terminal CLI at the repository root.

## Start here

Attach a repository to an existing Task with `agentspaces task attach helpdesk hd-42 https://github.com/your-org/app.git`. Git clones the repository and Bernard registers it automatically.

On Windows x64, extract the release ZIP and run `.\agentspaces.exe install` in PowerShell. Open a new terminal and run `agentspaces`.

[Windows release candidate quick start](QUICKSTART.md) includes temporary client configuration and recovery.

**[Create your first Task and open your coding client](docs/USING_AGENTSPACES.md)**. Follow one ticket through setup, registration, review and resuming tomorrow.

[Target V1 developer workflow](docs/DEVELOPER_FLOW.md) · [Capture validation](docs/CAPTURE_VALIDATION.md)

Read [the documentation index](docs/README.md) for the handoff reading order, project constraints, validation evidence, and prototype entry points.

- Canonical product and engineering documents are in [docs/](docs/).
- Historical Tauri desktop implementation files were removed from this application tree. See [the validation record](docs/VALIDATION.md) for the earlier experiment's bounded evidence.

## Run the terminal application

The V1 development branch uses workspace schema 4. Before upgrading an existing workspace, back it up and stop earlier clients. Upgrade the CLI, MCP and watcher together and run `agentspaces --workspace <path> init`. Older binaries cannot open the upgraded database.

Build with `cargo build --locked`. Put the resulting `agentspaces` binary on your PATH, or run it from `target/debug/`. On Windows the executable is `agentspaces.exe`.

```text
agentspaces init
agentspaces space create helpdesk --title Helpdesk
agentspaces task create helpdesk visibility --title "Ticket visibility"
agentspaces
```

These commands use the default local data directory. To use a different directory, pass `--workspace <path>` consistently in the terminal and MCP configuration. Run `agentspaces overview --json` for the tracker records or `agentspaces agent inspect <agent-id>` for details.

Configure your coding client's stdio MCP server to run `agentspaces mcp`, using the absolute executable path if needed. For Codex, the equivalent setup command is `codex mcp add agentspaces -- <path-to-agentspaces> mcp`. Then add the startup rule below to the repository and give the agent the `helpdesk` Space and `visibility` Task in its native conversation.

Use the arrow keys and Enter to inspect an Agent. **Quiet** marks a working Agent whose last reported activity is at least five minutes old. **Blocked** means the Agent reported a reason. Use the native coding client to send a message, delegate, or stop a session.

### Record an approval

Discuss the proposed action in the native chat. When the decision needs to be tracked, ask the Agent to submit `request_approval` with the scope and rationale and share the approval ID in chat. Bernard records the request as pending.

1. Open the tracker and press **A** for Approvals.
2. Select a pending request and press **Enter** to read its Task, scope and rationale.
3. Press **A** to approve or **R** to reject, then **Y** to confirm. Press **Esc** at the confirmation to leave it pending.

The decision is stored in the workspace. The originating Run retrieves it through `check_approval` using the same approval ID. It can check again at the next safe point in its native conversation. A chat reply alone does not update the stored request.

```text
agentspaces approval list
agentspaces approval decide <approval-id> approve --reason "Scope confirmed"
```

If you built the registration-only version, run `agentspaces init` with the same workspace path to install the approval migration.

### Connect OpenCode

For OpenCode v2, add this entry to the project’s `opencode.json`. Replace the executable and workspace paths with the ones used by your tracker. Then add the startup rule below to the project’s `AGENTS.md`.

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "agentspaces": {
        "type": "local",
        "command": ["C:/path/to/agentspaces.exe", "--workspace", "C:/path/to/workspace", "mcp"],
        "codemode": false
      }
    }
  }
}
```

On the tested Windows OpenCode v2.4.5, live sessions and native children could call the configured tools even though `opencode mcp list --standalone` returned an empty list. Verify setup by opening a session in the project and checking that AgentSpaces receives the registration. [OpenCode MCP configuration](https://opencode.ai/docs/mcp-servers/)

## Add the AgentSpaces startup rule

In the repository where the agents will work, append the same block to the root instruction file used by each client.

| Client | File at the repository root |
| --- | --- |
| Codex | `AGENTS.md`. If the repository uses a root `AGENTS.override.md`, add it there. |
| Claude Code | `CLAUDE.md` |
| OpenCode | `AGENTS.md` |

Replace the placeholder with the path to the workspace's `instructions/PACT.md`. Use a path the coding client can read from its Task worktree. The registration step below requires the AgentSpaces MCP server to be configured in that client.

```markdown
## AgentSpaces Tasks

If this session opens inside an AgentSpaces Space or one of its registered worktrees, follow these steps from startup. Apply the same rules if you are a subagent given that Space by your parent.

1. As your first action, open `<AgentSpaces workspace>/instructions/PACT.md` and read it in full. Do this even if no Task has been named yet.
2. If the current Task is clear from the Space, worktree, or handoff, call the AgentSpaces MCP tool `register_agent` with the Space, Task, a short description of your work, and a fresh random registration key for this Run. Reuse the same key on retry. Include your parent's AgentSpaces Agent ID if you are a subagent. If the Task is unclear, ask in the coding client after reading the PACT, then register before beginning Task work. Report any PACT access or registration failure in the coding client.
3. Use the three file paths Bernard returns. Write your understanding of the assignment and your initial TODO before dependent work. Follow the PACT for updating those files and adding verified information to MEMORY.md.
4. When you delegate through the coding client, give the child this startup rule, your AgentSpaces Agent ID, the Space and Task, and its own assignment. The child reads the PACT and registers itself.
```

To verify setup, open a fresh session inside the Space and leave the Task unspecified at first. Check for the PACT read in the client trace where available. Then identify the Task and check Bernard for registration under it. [Codex project instructions](https://learn.chatgpt.com/docs/agent-configuration/agents-md) · [Claude Code project instructions](https://code.claude.com/docs/en/memory)

The [Engineering PACT](instructions/ENGINEERING.md) covers design handoffs, code reuse and verification. A current build installs it during workspace initialization. For an existing workspace, run `agentspaces init` to add the new file, then merge the link and role changes from the current instruction templates into your local copies. Initialization preserves existing instruction edits. [Instruction templates](instructions/)

## Workspace instructions

Run `agentspaces init` once on an existing workspace with this build to add missing
`AGENTS.md` and `CLAUDE.md` entry files. Existing files are preserved. If yours are
custom, merge the [startup checklist](templates/workspace-agents.md) yourself.
Claude Code imports the workspace AGENTS.md from the default CLAUDE.md.
A nested Git root can hide the workspace rules from a client. Use
`agentspaces --connect task open <space> <task> --client codex` (or your configured
AgentSpaces MCP) for server guidance and Task-specific paths on registration.
The checklist prompts the agent to maintain its documents. It does not block
completion or verify their contents.

## Status

Conversation capture supports Codex history, OpenCode exports and Claude hook transcripts. Rex integration is optional. See [capture commands and verification](docs/CAPTURE.md).

For automatic checkout indexing, see [Repository graph and benchmark](docs/REPOSITORY_GRAPH.md). Search with `agentspaces task graph <space> <task> <repo> --search <symbol>`.

Run `agentspaces task graph-handoff path/to/product-graph.json` to inspect how a
Task graph change affects its handoff. The file contains `previous` and `current`
node arrays. Each node has an `id`, a `rule` (text or null), and a `needs` array of
dependency IDs. The command prints JSON with each current node's revision and
status (`recheck`, `unchanged`, or `blocked`).

The terminal app supports Task repository attachment, native client launch and resume, Agent registration, parent links, activity reports, capture and local approvals. Use the native client for conversation, delegation and stopping a session. Structured result submission and parent QA remain pending.
