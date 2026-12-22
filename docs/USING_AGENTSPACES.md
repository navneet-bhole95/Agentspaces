# Using AgentSpaces from your first Task to tomorrow's session

**Create a Task in AgentSpaces first. Then open your usual coding client in the checkout where you want the changes.** Talk to the agent in that client. Use AgentSpaces to see who is working, inspect their notes and record decisions.

This guide covers the V1 development build with `task attach`. Examples use Windows PowerShell. [First time here? Set up the workspace and one client](#one-time-setup). To upgrade a prior workspace, back it up, close old clients, upgrade all binaries together and run `init` with its existing path. Version 5 adds per-Run Git baselines for scope checks. Agents maintain notes using AGENTS.md and CLAUDE.md. Bernard checks required fields at completion without tracking edit history. Re-register active Runs after upgrading. Keep the backup for use with the older binary.

## A normal workday

Suppose the Helpdesk team picks up ticket HD-42. Agents should be able to filter tickets assigned to them without changing what everyone sees by default. The Space is `helpdesk`. Give this piece of work its own Task, `hd-42`. A second chat about this ticket usually belongs in the same Task.

### 1. Create the Task before starting a chat

In PowerShell, set the three paths for your machine. Repeat these variables in each new terminal or keep them in a local script. The example assumes the binary is on PATH.

```powershell
$exe = (Get-Command agentspaces.exe -ErrorAction Stop).Source
$ws = Join-Path $HOME 'AgentSpaces'
$repo = 'C:\src\helpdesk'
& $exe --workspace $ws task create helpdesk hd-42 --title 'Filter my assigned tickets'
$task = Join-Path $ws 'spaces\helpdesk\tasks\hd-42'
notepad (Join-Path $task 'TASK.md')
```

The generated folder contains `TASK.md`, `docs/` and `agents/`. An empty agent list is expected until a client registers. For a planning-only Task, pass `--discovery` when creating it.

Fill in enough of the brief to recognize success. Here is how HD-42 could look.

| Section | Example |
|---|---|
| Objective | Let a signed-in agent see only their assigned tickets. |
| Scope | Add a “Mine” filter. Keep assignment and permissions unchanged. |
| Acceptance T1 | With two agents and one unassigned ticket, “Mine” shows only the current agent's ticket. |
| Acceptance T2 | Clearing the filter restores the original list. Reloading with no filter works as before. |
| Repositories and guide | Helpdesk app at `C:\src\helpdesk`. Link the existing contribution guide or Order if available. |
| Open decision | Should the filter survive a page reload? |

Keep the brief short. Let the agent fill in its plan and verification details. Record decisions that later agents must inherit in the shared brief or linked Task docs.

### 2. Open the checkout and hand the Task to your client

Creating a Task prepares its brief. Supply an HTTPS or SSH clone link to clone and register the repository. Replace the example link with yours. The final component supplies the checkout name. Add `--name app` to choose a different name. For private repositories use Git credentials or SSH keys without embedding secrets in links.

```powershell
& $exe --workspace $ws task attach helpdesk hd-42 https://github.com/your-org/app.git
& $exe --workspace $ws task repos helpdesk hd-42
$checkout = & $exe --workspace $ws task open helpdesk hd-42 --repo app
if ($LASTEXITCODE -ne 0) { throw 'Check the Task attachment' }
Set-Location $checkout
git status --short --branch
Join-Path $task 'TASK.md'
Join-Path $ws 'instructions\PACT.md'
```

To clone committed HEAD from a local checkout use `agentspaces task attach helpdesk hd-42 app --from $repo`. Already have a checkout at `$task\repos\app`? Omit `--from $repo` to register it in place. Repeat with another name for a second repo. Use `--repo` when opening or resuming in a multi-repo Task. A local clone has the local source as its origin. Inspect remotes before pushing. Update the brief with the actual checkout path.

**Managed start** — Run `& $exe --workspace $ws task open helpdesk hd-42 --repo app --client codex`. Substitute `claude` or `opencode` as needed. AgentSpaces supplies the checkout, Task identity and Bernard connection for this process. The agent still has to call `register_agent`. On exit, AgentSpaces checks for a registration tied to this launch. A missing check-in fails the command even if a previous session registered successfully. This check cannot prevent edits through the native client or undo them.

**Direct start** — Opening the checkout in an existing editor or running a client yourself skips the launcher. Configure persistent MCP access first and confirm the workspace path. Some clients only read files inside the Git root. Give them the Task's AGENTS.md path explicitly. Verify the agent appears in `overview` before letting it edit. If the tool is unavailable, reopen with a managed start.

> Register through AgentSpaces MCP for Space `helpdesk`, Task `hd-42` first. Use your real provider and native session ID if available. Stop on failure or ask me which identity to resume if prompted. Read the full workspace PACT, applicable instructions and Task brief. Follow the prompts in the raw Markdown at the returned paths. Confirm the checkout, branch, scope and acceptance checks. Follow the returned Order action before editing.

Follow the [development flow](../instructions/WORKFLOW.md) for every change. Resolve Order readiness after registration or repository attachment, before dependent design or code. Check approved rules against both planned paths and the final diff. Repo-free discovery skips this step until attachment.

Open another terminal with the same `$exe` and `$ws`. Check the handoff.

```powershell
& $exe --workspace $ws overview
```

Look for the right Space and Task. Use the short ID shown for the agent in **your** output. Replace the sample below.

```powershell
$id = 'a1b2c3d4'
& $exe --workspace $ws agent inspect $id
```

Check the provider and native session reference. Confirm that the client has the right checkout and understands the task. For example, reply “Keep the filter for this page only. Record that in the brief, implement T1 and T2 and run the relevant checks.”

### 3. Follow the work

Run `& $exe --workspace $ws` in an interactive terminal for the dashboard. Use arrows and Enter to inspect an agent. A quiet agent has not reported activity recently. Check the client before assuming it stopped.

| Where to look | What you should find |
|---|---|
| `TASK.md` and `docs/` | Shared scope, decisions and criteria |
| `agents/<full-id>/ASSIGNMENT.md` | What this agent believes it owns |
| `TODO.md` in the same folder | Next steps and checks |
| `MEMORY.md` | Verified progress and what a future session needs |
| `transcript.jsonl` | Generated conversation snapshot after successful sync, when available |

Use the folder returned by registration for children. The client creates children. Each child registers under the same Task with its parent's full agent ID. Give concurrent writers separate checkouts or non-overlapping responsibilities.

For tracked decisions, have the agent call `request_approval`. Press **A** in the dashboard, open the request and review its scope. Approve or reject and confirm. Have the agent call `check_approval`. A Bernard decision does not grant a native client's permission prompt.

### 4. Pause or finish

Before closing the client, ask it to update memory with the branch, files changed, test commands and results, unresolved decisions and next step. Ask it to update TODO and report its actual status. Check the diff and acceptance criteria yourself. A completed status alone is not independent verification.

If you want conversation capture, verify it while the original client is open.

When an agent is finished or its session is gone for good, archive it: `& $exe --workspace $ws agent archive <id>` (add `--force` while it is still active: registered, working or blocked). It leaves the overview; notes and transcript stay on disk.

```powershell
& $exe --workspace $ws capture sync $id
& $exe --workspace $ws capture status $id
& $exe --workspace $ws agent transcript $id --after 0 --limit 20
Get-Content (Join-Path $task "agents\$id*\transcript.jsonl") -Tail 3
```

The transcript command starts at the beginning of the current Run. The file includes all retained Runs for that agent. Compare the last entry with the native conversation. Check `last_source_id` and `last_message_at` separately from `checked_at`, which is just the last poll. If capture is partial, read the reported reason and [recovery steps](CAPTURE.md#integrity-and-recovery) before closing the original session. Keep important decisions in the shared brief and memory. Treat transcripts and the database as private and outside source control.

### 5. Come back tomorrow

Use the same workspace, checkout and agent ID. Preview the command before opening the session.

```powershell
& $exe --workspace $ws agent resume $id --repo app --print
& $exe --workspace $ws agent resume $id --repo app
```

This launches the native client from the attached checkout. For older Tasks with no attachments, start in the original folder and omit `--repo`. A native resume does not create a new authenticated Bernard Run.

**Moving to another client or lost the session?** Stop the old writer. Run `& $exe --workspace $ws agent takeover $id --client claude --connect`. Register with the displayed full resume_agent_id, a fresh key and the new native session within ten minutes. Compare Assignment, TODO and Memory with the checkout before editing. The same identity gets a fresh Run. Never paste credentials into chat or notes.

## One-time setup

1. Use an existing AgentSpaces binary or build from the repository root with `cargo build --locked`. Set `$exe` to the absolute executable path, such as `(Resolve-Path .\target\debug\agentspaces.exe).Path`. If the binary isn't on PATH, keep this value instead of using Get-Command above.
2. Choose a private workspace. Create a Space once per project. Reuse that Space for later Tasks.

```powershell
$ws = Join-Path $HOME 'AgentSpaces'
& $exe --workspace $ws init
& $exe --workspace $ws space create helpdesk --title 'Helpdesk'
```

3. AgentSpaces supplies a session-only connection automatically for `task open --client <client>`, `agent resume` or `agent takeover`. This supplies MCP settings and Claude hooks for that process. See [the quick start](../QUICKSTART.md). Skip persistent setup if using session-only configuration.

For a persistent connection, connect one client. MCP is the local connection that lets the agent register with Bernard. Run the relevant setup from the repository. If a server named agentspaces already exists, check its paths before adding another.

| Client | Setup |
|---|---|
| [Codex CLI](https://developers.openai.com/codex/mcp/) | `codex mcp add agentspaces -- $exe --workspace $ws mcp` |
| [Claude Code](https://code.claude.com/docs/en/mcp) | In PowerShell run `cmd /c "claude mcp add agentspaces -- ""$exe"" --workspace ""$ws"" mcp"` — PowerShell consumes the bare `--` separator, so the one-line form fails with `unknown option '--workspace'`. |
| OpenCode | Merge the [tested local MCP example](../README.md#connect-opencode) into the project configuration, substituting the absolute executable and workspace paths. |

A non-interactive (print mode) Claude session also needs the registration
tool allowed before the first run, or the permission prompt stops it with
nothing registered: pass `--allowedTools
"mcp__agentspaces__register_agent,mcp__agentspaces__report_activity"`
or add the rules to project settings. Interactive sessions approve the
prompt directly and need nothing extra.

4. Add the [startup rule](../README.md#add-the-agentspaces-startup-rule) to the instructions used by your client. Keep machine-specific paths local. Start a fresh conversation after configuration. If the repo already has a rule pinned to a different Task, correct the mapping before continuing.
5. Capture starts on MCP registration and refreshes on client exit through AgentSpaces. It requires a provider, matching native session and accessible history. Claude also needs [hook setup](CAPTURE.md#native-sources). For clients without a live MCP connection, run `& $exe --workspace $ws capture watch --interval 15` in a separate terminal only if a watcher is not already running. Stop a foreground watcher with Ctrl+C. Rex is optional.

[Create your first Task](#1-create-the-task-before-starting-a-chat).

## If something looks wrong

| Symptom | First check |
|---|---|
| Task exists but no agent appears | The overview lists registered agents. Confirm the client can see `register_agent` and used the same workspace, Space and Task. |
| Another Task's agent appears | Check the client startup rule and the workspace path in its MCP command. Stop edits until registration is correct. |
| Capture is unavailable | Inspect the native session reference and provider. Verify the client can read that session. See [capture details](CAPTURE.md). |
| Short ID is ambiguous | Use the full ID from `overview --json`. |
| Wrong or silent default workspace | `overview` prints `Workspace: <root>` on stderr; compare it with the wrapper's `--workspace` path before trusting what you see. |
| Resume opens the wrong folder | Start from the original checkout. Check the branch with Git and preview the native session with `--print`. |
| A new Task has no repository or Order | Attach it and check `task repos`. Registration supplies each approved repository Order and revision. |
