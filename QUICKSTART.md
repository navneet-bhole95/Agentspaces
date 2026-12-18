# AgentSpaces 1.0.0-rc.4 for Windows x64

Extract the entire ZIP. Open PowerShell in the extracted folder. You need Git and a signed-in Codex, Claude Code or OpenCode CLI on PATH. The executable is unsigned. Keep your workspace private. Registration retains user and assistant text, including secrets typed into chat.

## Install once

Run this in the extracted folder.

```powershell
.\agentspaces.exe install
```

Open a new terminal and type `agentspaces`. The installer copies the executable to `%LOCALAPPDATA%\Programs\AgentSpaces\bin`, updates your user PATH and prepares `%LOCALAPPDATA%\AgentSpaces`. No administrator rights or Rust installation are required. The extracted folder can be moved or deleted. Keep the guides and templates if you need them.

Already have a workspace? Use `.\agentspaces.exe install --workspace "C:\path\to\workspace"` instead. This remembers the path for future terminals. Close any running installed copies before upgrading. Repeat the install command from the new release folder.

## Start your first Task

Replace the example link with your repository’s HTTPS or SSH clone URL. The human owner creates Spaces and Tasks. Skip Space creation when reusing an existing Space.

```powershell
agentspaces space create helpdesk
agentspaces task create helpdesk filter-tickets --title 'Filter assigned tickets'
agentspaces task attach helpdesk filter-tickets https://github.com/your-org/app.git
notepad "$env:AGENTSPACES_WORKSPACE\spaces\helpdesk\tasks\filter-tickets\TASK.md"
agentspaces task open helpdesk filter-tickets --client codex --connect
```

Describe the objective, what must stay unchanged and how you will verify it. AgentSpaces clones the default branch into this Task and registers the checkout as `app`. The Git remote stays intact. Names are lowercased and punctuation becomes hyphens. Add `--name backend` to override the name. For another repository repeat attach with a different URL and pass `--repo app` when opening a multi-repository Task.

SSH links such as `git@github.com:your-org/app.git` also work. For private repositories configure Git credentials or an SSH key first. Keep tokens out of URLs. If you prefer an existing local checkout use `agentspaces task attach helpdesk filter-tickets app --from C:\src\app` to copy committed HEAD.

Substitute `claude` or `opencode` for another client. Managed launches connect to Bernard automatically. The older `--connect` flag is optional. OpenCode uses a private server. Client trust and tool approvals still apply. Start with this message.

> Register with AgentSpaces for Space helpdesk, Task filter-tickets. Use your actual provider and session ID if available. Never guess an ID. Read the complete current workspace PACT.md first, then the role, workflow, documentation rules, Space and Task briefs, relevant approved Orders and existing notes. Apply the flow, boundary and acceptance check in ASSIGNMENT.md before editing. Choose the flow, write Assignment, TODO and Memory, and show the checks you will use. Report blocked or completed explicitly. Ask before merging.

## Keep an eye on work

In another PowerShell window run `agentspaces` for the dashboard. It opens the five most recently active Spaces. Small branches open automatically. Use ↑ and ↓ to move, then Enter to expand or fold a branch, inspect an agent or follow a page link. Press Esc to leave inspection.

Press **S** for all Spaces, **T** for all Tasks, **G** for all registered agents (including archived identities in visible Tasks), or **R** to return to recent Spaces. Lists load 25 entries at a time. **A** opens approvals and **Q** quits.

For CLI commands, use the first eight characters shown for the agent.

```powershell
agentspaces overview
$id = 'replace-me'
agentspaces capture status $id
agentspaces agent transcript $id
agentspaces agent inspect $id
```

MCP polls every 15 seconds. Verify the last turn before closing. The agent folder contains ASSIGNMENT.md, TODO.md, MEMORY.md and transcript.jsonl. The transcript command reads the current Run. The file retains prior Runs. A working state inferred from transcript text is an observation. Before completion run `agentspaces agent check <id>`. Resolve the reported fields and unfinished steps using the [agent file format](instructions/DOCS.md). If the client could not report completion, independently check its work before using `agent finish <id> --summary "tests verified"`.

Claude gets its ID from hooks. Codex and OpenCode JSON launches supply IDs automatically. Interactive clients may require `agent link <id> <native-id>` once if registration omitted it. Copy the actual ID from your client. Linking checks accessible history and refuses replacement. Use `capture sync <id>` to retry. A separate `capture watch` is optional for sessions outside the launcher.

## Continue or hand off

```powershell
agentspaces agent resume $id --print
agentspaces agent resume $id --connect
# Alternatively, stop the prior writer and explicitly authorize a fresh client.
agentspaces agent takeover $id --client claude --connect
```

Native resume reopens the recorded session. Do not register another identity. A takeover uses a single expiring local grant. Register with the displayed full resume_agent_id, new key and native ID within ten minutes. Use a trusted client and workspace because the launched process inherits the grant. Read the checkpoint and inspect the diff before editing. A normal registration with a fresh key creates another identity. Owner tools assume a trusted local OS account.

## Reuse conventions

[See the three layers in a worked AgentSpaces example.](docs/ORDER.example.md)

The first planner follows the [Order review procedure](instructions/ORDER-LIFECYCLE.md). For example, if the attached checkout is called web and its committed package.json has at least five lines, use these commands from the same workspace.

```powershell
agentspaces task order-scan helpdesk filter-tickets web
agentspaces task order-read helpdesk filter-tickets web package.json:1-5 --agent $id
# Review each remaining group and draft the three layers at the reported order_path.
agentspaces task order-check helpdesk filter-tickets web
# Preview the matching layers for a planned file before owner approval.
agentspaces task order-for helpdesk filter-tickets web src/routes.ts --draft
```

The owner reviews the rule, counterexample and check before approval. Repositories share Order evidence under `orders/<key>/` using the normalized upstream identity when available. Local-only checkouts can use a path-derived identity. Registration withholds unapproved, legacy and stale repository Orders. The owner can still inspect their original files via `task repos`. Rebuild evidence on another machine before relying on copied rules.

## Verify and finish

Quick covers a reversible local change. Bounded adds independent review. Feature includes planning, review and an integration check. Epic adds architecture, rollout and owner acceptance. See instructions/WORKFLOW.md. The coding client selects the flow and starts reviewers. Reviewers register with role reviewer and the parent ID. Review completion does not finish the parent.

For Feature, Epic or explicit QA, give a separate reviewer the [local QA procedure](instructions/QA.md). The parent checks the evidence. If your client supports model choice, use the least expensive capable model with the required browser, terminal and service access. AgentSpaces supplies the instructions. The native client controls model selection and delegation.

> QA this exact build. Read qa_path, bring up the local stack and drive the user's journey through the real interface. Test failure, recovery and regression. Give me steps, expected and observed results, and evidence per criterion. If the app cannot start, return BLOCKED with the setup error. Passing unit or integration tests alone cannot pass QA.

Publish code through normal Git review. `task detach helpdesk filter-tickets app` keeps the checkout. Adding `--delete` moves a clean, published checkout to recovery. Ignored files, stashes and unpublished commits block that move. Force bypasses checks only when keeping the directory. Archive child agents first with `agent archive <id>`. Keep the database, agent folders and recovery directory out of Git.

## Headless verification

These commands use real client accounts and may consume credits. JSON output can include tool arguments. Keep it private.

```powershell
agentspaces task open helpdesk filter-tickets --client codex --connect -- exec --sandbox read-only --json 'Register via AgentSpaces in space helpdesk task filter-tickets provider codex, report completed and stop.'
agentspaces task open helpdesk filter-tickets --client opencode --connect -- run --format json 'Register via AgentSpaces in space helpdesk task filter-tickets provider opencode, report completed and stop.'
agentspaces task open helpdesk filter-tickets --client claude --connect -- -p --allowedTools 'mcp__agentspaces__register_agent,mcp__agentspaces__report_activity' --output-format json 'Register via AgentSpaces in space helpdesk task filter-tickets provider claude-code with hook ID, report completed and stop.'
```

See [the user guide](docs/USING_AGENTSPACES.md) and [capture recovery](docs/CAPTURE.md). To upgrade, close clients and watchers, back up the entire private workspace, then run init on its existing path. Keep the old installation for rollback. Init preserves existing instruction files, so compare them with the packaged instructions.
