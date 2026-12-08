# AgentSpaces terminal workflows

Design for review · 2026-12-06

AgentSpaces is the Task tracker for work happening in a native coding client. Use the terminal overview to inspect agents and Tasks, resolve approvals, and review evidence. Continue conversations in the original client.

## Start work in your coding client

```text
Open Codex, Claude Code or the IDE agent inside a Space
  → The agent reads PACT, WORKFLOW and DOCS as its first action
  → Resolve the Task if needed and register through MCP
  → Bernard returns Agent ID, Run ID and three empty file paths
  → The agent writes its brief and TODO, then begins Task work
```

Show the Task reference on the Task view so the user can copy it into the client. If the agent cannot resolve the Task or register, it reports the issue in that client. A newly registered agent is visible in the overview. Before it reports activity, show **Registered**.

The parent delegates inside its coding client and hands the child its AgentSpaces ID, Task reference and assignment. The child follows the same registration flow with the parent ID. Indent registered children under their parent and let each row open its own record.

## Overview and inspection

```text
AgentSpaces / All Spaces                       2 checked in · 1 approval due

  Agent    Space       Task          Status       Last activity
> ag-014   Helpdesk    Visibility    Approval     Requested scope decision · 2m
    ag-015 Helpdesk    Visibility    Quiet        Started tests · 6m

  ag-014 · Claude Code · Waiting for decision on supervisor access

Enter Inspect   A Approvals   B Spaces   Q Close
```

Open an explicitly focused row. **Inspect** shows the recorded assignment and status, client and native session reference, approvals, results and capture status. **Open session** uses a verified client link when available. Otherwise show the coding client and session reference so the user can find it there. Esc returns to the previous selection. On narrow terminals, use a two-line row with Space and Task labeled.

Label statuses from their evidence. Working and Blocked are observed reports, and Blocked names its reason. Quiet means no fresh activity. Display capture gaps and skip activity guesses when the client gives little telemetry. Closing the tracker leaves the client session as it was.

From a Space, choose a Task explicitly. A Task shows the brief, attached repositories and worktrees, agents, findings and submitted results. An empty overview offers Create Space and Browse Spaces.

## Approvals and review

The agent requests a decision through MCP with a reason, scope and named owner. **Approvals** opens that record so the owner can decide. The agent retrieves the outcome through MCP and continues the discussion in the native client. Use a read-back for a consequential change.

From the Task, select a submission and choose **View submitted diff**. Show repository, base, exact submitted revision and review evidence. **Open in VS Code** opens the selected live worktree, with repo and branch choices when there is more than one. The retained submission preserves its review target as the worktree changes.

```text
Helpdesk / Visibility / Submission r17
frontend   base 81c5a47   submitted 94e18db   Review pending

src/tickets.ts
  if (ticket.ownerId === viewer.id) return true
- return ticket.teamId === viewer.teamId
+ return viewer.isSupervisor && ticket.teamId === viewer.teamId

V Open live worktree in VS Code              Esc Back
```

## Flow and review states

The Task view names the flow and the current stage, so the user can see what the process expects next. The flow is chosen at intake and moves up when a trigger appears.

```text
Helpdesk / Visibility                                  Feature · Review
Submission r17 · developer-2 · reviewer-1 (clean context)
Checks 14/14 · p95 42ms · no new polling
Findings 1 blocking, 2 fixed · Next fix → re-review → integrate
```

Show the evidence and the findings, not just a status word. A submitted result names its exact revision; a review names the revision it examined. If the revision moves, mark the review **out of date** and ask for a recheck of the affected scope. Acceptance and integration remain separate actions.

## Transcript

Show **Available**, **Partial**, or **Unavailable** with the provider source and the latest captured event. Bernard keeps the available transcript via a verified provider integration. If there is only an MCP registration or status update, show that activity in the tracker. The original conversation remains in its native client.

The PNGs in this directory are historical concepts from the prior supervisor design. In particular, their Message and Stop actions predate the tracker model.

