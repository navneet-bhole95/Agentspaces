# AgentSpaces terminal product specification

Product baseline · 2026-12-06

AgentSpaces is a local tracker for work done by coding agents. People start and talk to their agents in their chosen coding client, such as Codex CLI, Claude Code, the Codex app, or a VS Code agent extension. **Bernard** is the AgentSpaces tracker. It records who is working on which Task, the parent and child relationships, activity, approval requests, results, and any transcript it can capture. Use the AgentSpaces terminal to inspect that record and act on approvals.

The terminal and workspace structure target Windows, macOS and Linux. Verify MCP registration, native subagent registration and transcript coverage separately for each client surface and OS.

## Product model

| Object | Meaning |
| --- | --- |
| Space | One project, with shared product and engineering context. |
| Task | A ticket in a Space. It holds the objective, criteria, attached repositories, Agents, findings and results. A Discovery Task can have no repository. |
| Agent | A stable AgentSpaces identity registered to one Task. A role such as planner, developer or reviewer adds guidance and useful skills. |
| Subagent | An Agent spawned in the parent’s coding client. It registers under the same Task and supplies the parent’s AgentSpaces ID. |
| Run | The registered execution of an Agent. A client-native session or thread reference can link the record back to its place of work. |
| Check and finding | A Check records verification against a specific revision. A finding records a concern, evidence, any proposed fix and the revisions on which it was verified. |
| Approval | A structured decision request with an identified owner and scope. The Task records the decision separately from the agent’s result and any external action. |

## Start working and register

1. Choose or create the Space and Task. For exploratory work, create a repo-free Discovery Task. Supply a Task reference to the agent in its native client or through an unambiguous workspace mapping.
2. Open the agent in a Space or its registered worktree. Its first action is to read the PACT, WORKFLOW and DOCS, even if the Task is still unknown. When the Task is known, call the AgentSpaces MCP registration tool before Task work with the Space, Task and a short description of the activity. Supply the client session reference if the integration exposes one. If the Task is unclear, read them first and ask which Task to use in the native conversation.
3. Bernard validates the registration, returns the Agent and Run IDs and paths, and creates the Agent folder with **empty** `ASSIGNMENT.md`, `TODO.md` and `MEMORY.md`. A repeated registration for the same Run returns its existing IDs and files. The agent fills them according to DOCS.
4. To delegate, the parent spawns a child using its own client and includes its AgentSpaces Agent ID, Space and Task, and a focused assignment. The child reads the PACT, WORKFLOW and DOCS and calls the same MCP tool with those fields and the parent ID. Bernard checks the parent relationship and Task scope, issues the child’s own IDs, and creates its own three empty files. The parent can report a pending child when the client lacks verified child-side MCP support. Direct registration is the criterion for showing the child as registered.
5. Read back consequential assignments and redirects in the native conversation or the client’s parent-child handoff. Be clear about the outcome, scope, assumptions and verification. Resolve material misunderstandings before the affected work proceeds.

## Work, review and track

Continue human and inter-agent conversation in the coding client. Use AgentSpaces MCP for structured tracker operations: check in, update status, request or check an approval, and submit a result or review. A progress update changes the Task’s activity record. A question requiring a product or scope decision can be an approval request with a named owner. A decision recorded by Bernard remains visible to the agent when it checks that request through MCP.

When a Task is linked to a Jira issue and Jira sync is configured, Bernard applies the agreed ticket updates, such as status and result links. Transcript capture stays in the AgentSpaces workspace.

A submitted result identifies a retrievable commit or immutable patch, its Task criteria, and verification evidence. A reviewer sees the exact target and related open and verified findings. Parent QA, human Task acceptance, and Git integration are separate. Keep older results and reviews linked to their original revisions and surface affected criteria when a decision changes.

The overview shows registered activity across Spaces, with separate **Agent**, **Space**, **Task**, **Status**, and **Last activity** columns. Open a row to inspect its record, then its Task, approvals, results or captured transcript. Show the source and age of the latest recorded signal. **Blocked** requires an explicit reason. **Quiet** reports elapsed time without fresh signals. Process status and controls belong to the client unless a specific integration can observe them.

The Task can show **View submitted diff** for exact evidence and **Open in VS Code** for a selected live worktree. Use the client’s own session reference to open the conversation where supported. Show its origin and session reference when a direct jump is unavailable.

## Agent-authored files

Bernard creates the three files. The runtime [PACT](../instructions/PACT.md) and [DOCS](../instructions/DOCS.md) define their contents and timing.

| File | Required behavior |
| --- | --- |
| `ASSIGNMENT.md` | Before acting, write the agent’s understanding of the outcome, scope, limits, criteria and references. Update it when the assignment changes and flag unresolved questions. |
| `TODO.md` | Before doing the work, list the next concrete steps and verification. Update them when work completes, becomes blocked or changes. |
| `MEMORY.md` | Record verified context needed after a handoff or restart as it arises. Write a brief checkpoint before pausing or finishing when there is context worth carrying forward. It can stay empty otherwise. |

Shared decisions go in the owning Space, Task or repository docs. Agent files link those sources. The PACT and role guidance apply equally to registered children. Reusable skills are loaded when relevant. The installer is expected to make its MCP registration guidance and bundled skills available in supported clients once integration is verified.

## Workspace and ownership

```text
AgentSpaces/
  state.sqlite3
  instructions/
    PACT.md
    ENGINEERING.md
    PLANNER.md
    DEVELOPER.md
    REVIEWER.md
  learnings/
  skills/
  spaces/<project>/
    SPACE.md
    docs/
      product/
        PRODUCT.md
        DECISIONS.md
      engineering/
        ARCHITECTURE.md
    tasks/<task>/
      TASK.md
      docs/
        product/
        engineering/
      repos/<repository>/
        primary/
        <additional-worktree>/
      evidence/
      agents/<agent-id>/
        ASSIGNMENT.md
        TODO.md
        MEMORY.md
        runs/<run-id>/
          transcript.jsonl
        subagents/<child-agent-id>/
          ASSIGNMENT.md
          TODO.md
          MEMORY.md
          runs/<run-id>/
            transcript.jsonl
```

- Space docs own shared decisions and engineering boundaries. Task docs own the flow, design and checks for individual work. Agent-facing briefs link to the authoritative decisions and revisions. Where needed, group docs by subject using lowercase kebab-case. Keep up to five direct files and five direct subfolders in each docs or learnings folder.
- A Task attaches a source repository once and may have multiple sibling worktrees. Create a checkout when needed. Add worktrees for parallel writers, competing changes or revision-specific verification. Opening the live worktree does not change which submitted revision was reviewed.
- Bernard stores registrations, parentage, status, approvals, submissions and evidence references in SQLite. A retrospective agent can propose an entry in `learnings/` after a serious correction or repeated rework when the user wants a review. The user decides whether to retain the lesson.

## Transcript and activity

Bernard keeps a bounded transcript per registered Run when a provider integration supplies usable events. A registration call identifies the Run. Capture requires a separate provider integration, such as a supported transcript hook or session event feed. Preserve the origin, supported parts, and gaps. If capture is unavailable, still show tracker activity and the native session reference. Transcript retention and Task audit evidence have separate lifecycles.

## First acceptance slice

1. Open a real coding agent inside a Space without specifying a Task. Verify the PACT is read first, then identify the Task and verify registration before Task work. A repeat call preserves its IDs and files.
2. Spawn a native subagent with the parent Agent ID and assignment. Verify that the child itself can register, that it gets a distinct ID and three empty files, and that each agent writes the correct content to its own files.
3. Submit a progress update, an approval request and a result from the native client. Verify Task activity, owner decision, and review against the exact candidate in the AgentSpaces terminal.
4. Capture actual provider transcript events, or expose the observed gap. Verify that the user can continue the conversation in the native client and that closing the tracker does not change it.

Evidence for CLI, desktop app, IDE extension and native child support must be recorded separately. See the [implementation plan](CLI_IMPLEMENTATION_PLAN.md) and the [terminal workflows](../design/terminal/WORKFLOWS.md).
