# AgentSpaces scratchpad

Ideas and research for discussion. Move a decision into the product spec once we both agree on it.

## Current state

The tiered workflow and instruction architecture are now written and installed in source. They still need a benchmark and an independent read. The shipping MCP has the first hardening slice; the submission, review and acceptance gates are specified but not yet enforced.

| Area | Where it stands |
| --- | --- |
| Flow model | [WORKFLOW.md](../instructions/WORKFLOW.md) — Quick, Bounded, Feature, Epic; triggers; stages and gates; role and lens activation. |
| Document rules | [DOCS.md](../instructions/DOCS.md) — ownership, agent-file schemas, Task artifacts, findings, evidence, repository guide, caps. |
| Constitution | [PACT.md](../instructions/PACT.md) — indexes the above; registration, read-back, scope, evidence, key secrecy, stop rules. |
| Roles | Planner, Developer, Reviewer. Architect, manager, QA and integrator are lenses or assignment labels, not registration roles. |
| Code, slice 0 | Typed MCP errors, tool annotations, behavioral descriptions, Task brief fields and instruction-path installation are implemented with tests. |
| Code, next | `get_task_context`, then submission, review and verification records with the transaction gates. |
| Benchmark | One pair run on the Datasette columns task; see [the result section](#benchmark-result-datasette-relationship-columns-2026-12-08). It does not show a feature-delivery advantage. |

The rule that keeps this from becoming ceremony: choose the lowest flow that fits, add a role or lens only when a trigger names it, and make every addition replace work or activate conditionally. A gate that exists only in a prompt is a reminder; it becomes a gate when a transaction, a check, or a named owner enforces it.

## How agents should challenge a proposal

Before treating a suggestion as a decision, restate the intended outcome, test whether the proposal achieves it, and raise the strongest concrete objection you can support. Give a counterexample when useful and say what you recommend and why. A read-back checks understanding. A critique checks the idea. If there is no material objection, say why it fits. When a suggestion changes an agreed decision, surface that conflict for the decision owner before dependent work proceeds.

## Instruction layers for every Agent

Treat agents as collaborators. **Bernard** is the product name for the local Control Plane, a nod to *Silo*. Bernard loads `instructions/PACT.md`, `instructions/WORKFLOW.md` and `instructions/DOCS.md` for every managed Agent and subagent, then adds the role file and the current brief. Job instructions add specialist methods. Repo guidance applies to work in its repository. Raise a conflict between instructions, the assignment and a product decision with the appropriate owner.

Every new Agent reads the PACT, workflow, and document rules before acting. A parent gives a subagent a scoped handoff with the objective, relevant Task decisions, current work or revision, expected deliverable and unresolved questions. Bernard supplies those instructions and references to the current source records directly so a parent's summary can add context without losing binding decisions. The child reads back its understanding and raises material discrepancies before doing dependent work. If a later Run launches with a changed PACT or changed assignment, surface the change in the brief.

| File or context | What belongs there |
| --- | --- |
| `instructions/PACT.md` | Shared collaboration rules. Read back new or materially changed assignments. Ask about ambiguity that changes the outcome. Evaluate suggestions and raise evidence-based objections. Keep explicit decisions traceable, report blockers and results honestly, and follow the shared docs ownership, naming and capacity rules. |
| `instructions/WORKFLOW.md` | Flow selection, triggers, stage gates, role and lens activation, and stop rules. |
| `instructions/DOCS.md` | Document ownership, the three agent-file schemas, Task artifacts, the repository-guide format, and update rules. |
| `instructions/ENGINEERING.md` | Design routing, the architect lens, Reduce/Reuse/Recycle, verification by risk, and the performance lens. |
| `instructions/PLANNER.md` | Clarify the user's goal, distinguish decisions from assumptions, compare concrete flows when preferences are unformed, and turn agreed behavior into testable Task criteria. |
| `instructions/DEVELOPER.md` | Plan the smallest coherent change within scope, verify it, and submit the exact diff and evidence. Flag changes to agreed behavior or architecture for the owner. |
| `instructions/REVIEWER.md` | Review the supplied revision against current criteria, check evidence behind prior findings, and record verdicts against the version examined. |
| Current launch brief | The assignment, Task criteria, relevant decision revisions and repo guidance, with links to evidence and available tools. The agent writes its own understanding in `ASSIGNMENT.md`. |

Keep shared rules in `PACT.md` once, even when a particular job relies on them heavily. The runtime [PACT](../instructions/PACT.md) is canonical; the older [draft](PACT.md) is retained for history. The role is a prompt selected for the job, and all roles use the same Agent, Run and subagent structure. Test whether a new agent actually follows the collaboration rules in the walkthrough before expanding the prompts.

### Skills available to each role

Keep one shared skill library. A role lists relevant skill names and when to reach for them. The agent can use a skill when it encounters that work during a Run, including when a parent redirects it. Load the short description for discovery and the full instructions and examples when the skill applies. The same skill can serve several roles.

The first skill is [write-docs](../skills/write-docs/SKILL.md). A planner uses it for a product flow or decision, a developer for a design or operational update, and a reviewer when its assignment calls for a durable docs correction. The examples cover updating an existing flow, adding a distinct design, and handling a full folder. This is a reviewable draft in the source repo. Runtime discovery is a product proposal.

| Role | Starter skills and when to reach for them |
| --- | --- |
| Planner | **Clarify intent** when a request has several materially different meanings. **Walk a user flow** to compare outcomes or find a missing path. |
| Developer | **Plan a change** before edits that cross modules or affect architecture. **Verify a change** before submitting a diff. |
| Reviewer | **Review a diff** when a result needs independent assessment. **Recheck a finding** when a fix arrives, the revision changes, or prior evidence applies to a different branch. |
| All roles | **Write docs** when the work produces durable knowledge. **Hand off an assignment** for consequential delegation or a material redirect. |

This is a candidate starter library. No flow requires a skill: a role reaches for one only when the work matches its description, so a missing skill never blocks a Quick or Bounded Task. Author each additional skill once its workflow has a useful example and warrants a playbook. A role recommends skills by name. If a reviewer needs to clarify intent, it can use the shared library as well. Keep universal collaboration rules in `PACT.md`.

### Installing the skill library

The AgentSpaces installer should register bundled skills in each supported coding CLI it detects. Keep one canonical bundle under AgentSpaces `skills/` and publish provider-managed copies with names prefixed by `agentspaces-` to avoid common names such as `write-docs`. Keep each published directory name and its `SKILL.md` name aligned.

- **Codex CLI:** publish to its user-level `~/.agents/skills/` directory. [Codex skill locations](https://learn.chatgpt.com/docs/build-skills)
- **Claude Code:** publish to its personal `~/.claude/skills/` directory. [Claude Code skill locations](https://code.claude.com/docs/en/skills)
- **Other CLIs:** add a provider adapter once the tool's skill format, discovery scope and managed launch behavior are verified.

Registering a skill makes it available to the coding CLI. AgentSpaces still supplies the core instructions, the role's short skill list and the current assignment at launch. Keep installed descriptions scoped to AgentSpaces work so a docs skill does not become general advice for unrelated projects. Track which files AgentSpaces installed and their versions. Rerunning setup should leave existing user skills and edited copies intact and surface conflicts. Expose a sync action for adding a CLI after AgentSpaces is installed. Verify discovery and a worked invocation in an actual managed launch for each supported adapter before claiming support.

## End-to-end product model

The terminal has three places to work. The **global overview** shows what needs your attention across Spaces. The **Space** is where you shape the product and select a Task. The **Task** is where you get approved work done, with its repositories, assignments, agents and review evidence in view. Inspect an Agent from the Task or global overview to read its current assignment, run output and messages.

A Space represents one project. On an empty workspace, **Create Space** asks for the project name and rough brief and offers **Start planning**. For this iteration, treat discovery as the first Task, which can run without a repository. The planning agent lives under that Task and can propose build Tasks. This preserves one home for every agent and avoids a second hierarchy for planning work. From a build Task, select or register a repository, inspect its scope and acceptance criteria, then choose **Start**. Start launches the agent and returns to the overview.

An existing Space also offers **Start a Task** for already-scoped work. Supply the goal and repository and reuse the relevant rules and acceptance checks. A narrow test migration can start from a short brief. A vague request that changes the user journey enters discovery. Both use the same Task structure.

### The user workflows

| Workflow | What happens | What persists |
| --- | --- | --- |
| 1. Describe and clarify | The user says “make me an app for ticket management.” The planning agent reads back the plausible goal and asks the question that changes the design most: who creates tickets and who handles them? It separates confirmed decisions, working assumptions and open questions. | The original brief and each consequential product question or decision, with its source. |
| 2. Walk through the proposed product | The user says this is internal IT support. The agent sketches employee submission, IT triage and resolution. For ticket visibility, it compares two concrete journeys: employees see only their own tickets, or they see their team's queue. The user chooses the first. The agent checks who handles exceptions and walks through a denied-access example. | The current journey in the Space's `docs/product/PRODUCT.md` and a decision in `docs/product/DECISIONS.md`, with a stable reference the Task can cite. |
| 3. Turn the plan into Tasks | The planning agent proposes a thin first flow, including acceptance criteria, the repositories touched, and any change to their module structure. The user confirms the product behavior and proposed boundaries before starting work that depends on them. A Task can be ready while an unrelated product question stays open. | `TASK.md` for the objective, scope and acceptance criteria. Link to the governing product decisions and relevant architecture. |
| 4. Start and delegate | Start an agent from the Task. It receives an assignment brief, writes its understanding in `ASSIGNMENT.md`, and sends a short read-back covering the outcome, boundaries, verification and any consequential uncertainty. A developer can request a child with a narrower assignment. A material mismatch blocks dependent work until the issuer clarifies it and the agent reads back the correction. Route product decisions to the human owner. | Issued assignment and revision in the Control Plane. The agent's own Markdown and its read-back record. |
| 5. Steer active work | The global overview shows active agents, blocked reasons and results to review. The user can inspect, message or stop an agent. A running recipient polls at a safe boundary. A routine progress ping only needs normal delivery status. A material redirect gets a new assignment revision and read-back. | Messages, delivery acknowledgments, assignment revisions and run lifecycle. Receipt and read-back are separate events. |
| 6. Review and accept | The developer explicitly submits its diff and checks. The reviewer gets the intended behavior, exact review target and relevant earlier findings. It adds evidence and a verdict. The parent records the QA decision, and the Task owner can accept the combined result after checking the current criteria. | Submission, reviewed revision, Task findings and verification, parent QA decision and Task acceptance. |
| 7. Change direction and resume | Suppose IT supervisors now need to see their team's queue. Record that decision, identify the Tasks and assignments that cited the earlier visibility rule, and tell affected agents what changed. At their next safe boundary they acknowledge the new brief and update their own files. Unaffected work can proceed. If an old result arrives, retain it under the baseline it used and show that it needs review against the new one. | A new decision revision, affected assignments and the new briefs. Prior results stay linked to their original revisions. |

For discovery, prioritize questions by the likely cost of getting the decision wrong and the effort it takes the user to answer. Show an example or a pair of flows when it helps the user form a preference. An explicit assumption can be enough for reversible details. Choices that change acceptance, scope, permissions, or architecture need an owner and a decision before dependent work proceeds. This is a practical rule to test while the more formal communication model is explored.

### What the user can do at each interruption

| What you see | Action |
| --- | --- |
| Planning needs an answer | Open the question from the overview, see why the answer matters, then answer it or defer. The agent can state a reversible assumption if progress is possible. |
| Build Task has no repository | Attach a registered repo or register one by path. If setup fails, show the cause and allow retry from the Task. |
| Agent is quiet | Show time since observed activity. Let the user inspect output or ask for status. A reported blocker or a question shows its reason and who can unblock it. |
| Redirect queued | Show the new direction and which assignment it changes. At a safe boundary the agent reads it back. Dependent work waits if the read-back disagrees or a material question remains. The person who issued the assignment can clarify and release that work. This is a cooperative boundary. The UI shows pending delivery until the agent checks in. |
| Run fails, exits or is stopped | Show observed outcome and whether anything was submitted. Keep its branch, notes and evidence accessible. Retry launch or start a new Run for the same Agent once the prior process has exited or its status has been resolved. |
| Result ready or review out of date | Open the submitted diff and current criteria. Send back for changes, request a recheck, or accept the matching result. The human who started the Task owns acceptance by default. |

Task progress, process state, and attention are separate. A Run can exit successfully while the Task still needs review. A quiet Run can still be working. The global overview emphasizes what the user can do next and keeps launch, inspect, message and stop within reach.

### Parallel work and acceptance

Each repository attached to a Task has a container at `repos/<repository>/`. Individual Git worktrees are sibling folders inside that container. Create `primary/` when the Task first needs its own checkout. Reuse it for sequential work and agent restarts. A read-only reviewer normally uses the exact submitted commit or retained patch, so it can review while the working directory changes. Give it a separate checkout if it needs to run tests against that version and no existing checkout is suitable.

Create an additional worktree when two writers need to work concurrently in the same repository, when trying a competing approach, or when another revision needs isolation. Bernard records the reason, branch or revision, and assignment using the worktree. Agent creation alone does not reserve a worktree. Worktrees are Task resources that can outlive a Run or be reused by another assignment. Shared findings stay at Task scope. Each submission identifies its actual candidate, and review follows that candidate through integration.

Accept a particular reviewed commit or immutable patch whose criteria are current. A patch must remain openable from the review, including relevant new files. If the diff or a governing decision changes, show the earlier evidence with its original scope and ask for a recheck of the affected behavior. Explicit decision references identify known impact; the user or Task lead can add affected work that was never linked. Acceptance records the result the owner approved. Applying that result to the source repository is a separate explicit action, with any conflicts or failed checks visible. For the first walkthrough, use the normal Git review/merge workflow for this step.

### Where authority lives

| Source | Owns |
| --- | --- |
| Space product docs | `docs/product/PRODUCT.md` describes agreed journeys across Tasks. `docs/product/DECISIONS.md` records product decision revisions and their rationale. |
| Space engineering docs | `docs/engineering/ARCHITECTURE.md` holds project-wide module boundaries and cross-repository interfaces. Record project-wide engineering decisions in this folder when they need their own record. |
| Task brief and docs | `TASK.md` owns the objective, scope and acceptance criteria. `docs/product/` holds detailed behavior specific to this Task. `docs/engineering/` holds the Task's proposed technical design, change map and verification approach. Cite upstream decisions by ID and revision. |
| Repository and Git | The repository owns its local rules and interfaces. Git identifies the code under review. For uncommitted work, use an exact diff reference with its base revision. |
| Bernard (Control Plane) | SQLite holds the issued assignment and its revision, referenced decision versions, Agent and Run IDs, worktree assignments and execution state. Submissions, reviews and shared findings are the target schema from the slice plan below; the shipping MCP does not store them yet. A launch brief is assembled from these sources. |
| Agent files | The Control Plane creates empty `ASSIGNMENT.md`, `TODO.md` and `MEMORY.md` on registration. The agent is the author. Its assignment file is its read-back, its TODO is its plan, and its memory is for lessons that help it resume. A mismatch with the issued assignment raises a clarification. |
| Reusable instructions | `instructions/PACT.md` defines shared behavior, `WORKFLOW.md` the flow and gates, and `DOCS.md` the document rules. The assigned role file adds specialist instructions across Tasks. |

Minimum link to preserve: **decision version → Task criterion → issued assignment → submitted diff → review evidence**. In the ticket example, a reviewer can follow visibility decision D3 to criterion T1 and test whether one employee can open another employee's ticket. If they find that two requirements conflict, they route the question to the owner of the decision and record the answer once. The product should be able to show that chain from the Task without searching transcripts.

### First walkthrough to validate

Use one Space with a repo-free Discovery Task and one build Task attached to a repository.

1. Take the ticket request from rough brief to an agreed visibility rule, D3 revision 1. Open the build Task from the planning result.
2. Start a developer. Have its first read-back incorrectly allow team-wide access. Verify the Task shows the discrepancy, dependent work waits, and the developer restates the corrected criterion before continuing.
3. Submit diff d42 and have a reviewer record its verdict against d42 and D3 revision 1. Keep the result open for acceptance.
4. While the developer handles a follow-up, record D3 revision 2 allowing supervisors to see their team's tickets. Verify the overview shows the pending redirect until the developer reaches a safe boundary and reads back the new assignment. The d42 review remains inspectable with its original scope and is outdated for the changed criterion.
5. Submit the updated diff and have a fresh reviewer see both versions, verify the supervisor and employee access paths, and record its evidence. Accept the updated result once it matches the current criteria.

Still open: the exact terminal controls, how structured the read-back needs to be, and whether the decision store needs more than Markdown records plus indexed references. Test the workflow before settling those details.

### Product manager review and alternatives

Candidate first user: a developer or builder running two or three agents on a project whose requirements still change. They can already get parallel sessions and isolation from existing tools. The job to test is whether they can recover a decision, redirect affected work, and assess a result without reconstructing several conversations.

| Alternative | What is documented or reported | What to borrow |
| --- | --- | --- |
| Herdr | Its terminal shows agent state across workspaces and jumps directly to the pane that needs input. This is documented capability. | Put pending human actions on the overview and make each one open the right context. [Herdr agent docs](https://herdr.dev/tui/docs/agents/) |
| Codex | The desktop app introduced parallel threads, Git worktrees and diff review. Asana engineering reports running up to four agents over separate directories from a five-sentence template, checking progress twice daily, and reviewing results through PRs. The well-defined migration had existing examples and fast checks. | Short intake for scoped work, isolation where needed, and inspection of the actual result. [Codex app introduction](https://openai.com/index/introducing-the-codex-app/) · [Asana engineering write-up](https://asana.com/inside-asana/migrating-off-enzyme-2-weeks) |
| Cursor Projects | Cursor documents a coordinator with shared context and reports using it internally for migrations and feature work. It already covers persistent project context and delegation. | Let a newly launched worker retrieve shared knowledge and bring a useful result to the foreground. [Cursor Projects](https://cursor.com/blog/projects) |
| Linear | Linear reports using its agent to add usage scenarios to briefs, draft issues and delegate work from those issues. | Carry the request and acceptance context into the agent assignment automatically. [How Linear uses its agent](https://linear.app/now/how-we-use-linear-agent-at-linear) |
| GitHub Spec Kit and PR review | Spec Kit provides specification and plan review steps. GitHub can invalidate an approval when the reviewed diff changes. These are documented capabilities. | Review the intended behavior before code and keep verdicts tied to a retrievable revision. [Spec Kit workflows](https://github.github.com/spec-kit/workflows/overview.html) · [GitHub branch protection](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) |

The reported cases are first-party accounts and don't establish how broadly the workflows generalize. Our hypothesis is that the simplest useful terminal experience combines a clear next action with a short trail from the human decision to the current evidence. Test this with the same two scenarios in AgentSpaces and in the user's ordinary CLI plus Git/notes workflow. One scenario starts with a vague brief and one starts from an existing Task with a mid-run redirect. See whether users can find what needs them, catch a stale review, and explain what they are accepting. Record time, interactions and missed changes.

### Example terminal interaction

```text
AgentSpaces                          2 running · 2 need you
1  Helpdesk / Discovery   Answer question    Who can see a submitted ticket?
2  Helpdesk / Visibility  Review result      Employee access · diff d42
   Helpdesk / Visibility  Working            Reviewer · last signal 12s ago

Open a row · Browse Spaces · Create Space
```

Opening the question shows the two proposed visibility flows and the option to defer. Opening the result shows the tested behavior, the diff reference, and any reason the review is out of date. Choosing a live agent shows its current work and Message/Stop. Routine use should fit within these views before adding scheduling, a fleet coordinator or a separate inbox screen.

## Proposed workspace layout

This is the user data folder. This scratchpad belongs in the AgentSpaces source repository under `docs/`.

```text
AgentSpaces/
  state.sqlite3
  instructions/
    PACT.md                        # Shared collaboration rules
    WORKFLOW.md                    # Flows, triggers and gates
    DOCS.md                        # Document ownership and schemas
    ENGINEERING.md                 # Design, reuse and verification
    PLANNER.md
    DEVELOPER.md
    REVIEWER.md
  learnings/                       # Reviewed lessons about how agents work
  skills/
    write-docs/
      SKILL.md
      references/
        ticket-visibility.md
  spaces/
    helpdesk--sp_01/
      SPACE.md
      docs/
        product/
          PRODUCT.md
          DECISIONS.md
        engineering/
          ARCHITECTURE.md
      tasks/
        discovery--tk_00/           # Planning Task, no repository needed
          TASK.md
          docs/
            product/
            engineering/
          agents/
            ag_001/
              ASSIGNMENT.md
              TODO.md
              MEMORY.md
        visibility--tk_01/
          TASK.md
          docs/
            product/
              FLOW.md              # Example, when the Task needs a worked flow
            engineering/
              DESIGN.md            # Example, when the Task needs a design
          repos/
            frontend/               # One attached repository
              primary/              # Created when this Task needs a checkout
              isolated-wt_02/       # Additional worktree, when needed
            backend/
              primary/
          agents/
            ag_012/                 # Developer A
              ASSIGNMENT.md
              TODO.md
              MEMORY.md
              subagents/
                ag_013/             # Reviewer A
                  ASSIGNMENT.md
                  TODO.md
                  MEMORY.md
                  runs/
                    run_021/
                      transcript.jsonl
            ag_014/                 # Developer B
              ASSIGNMENT.md
              TODO.md
              MEMORY.md
              subagents/
                ag_015/             # Reviewer B
                  ASSIGNMENT.md
                  TODO.md
                  MEMORY.md
          evidence/                 # Optional test logs or other retained files
```

Each Space and Task starts with `docs/product/` and `docs/engineering/`. Agents can add folders under `docs/` or under an existing topic as the work grows. Keep `SPACE.md` and `TASK.md` as short entry points that link to their docs. Put a decision about who can view tickets in Space product docs if it governs multiple Tasks. Put the worked visibility scenario in the build Task's product docs and the proposed API change and verification approach in its engineering docs. Review output and test logs go in evidence when retained.

The universal instruction files are installed by `agentspaces init` and validated at registration. A workspace created before `WORKFLOW.md` or `DOCS.md` existed needs `init` re-run once; the writer adds missing files and leaves author edits alone.

### Rules for adding docs and folders

These rules are now specified once in [DOCS.md](../instructions/DOCS.md). The detail below remains the worked rationale; when the two differ, DOCS.md is canonical.

1. **Find the home first.** Read the relevant `SPACE.md` or `TASK.md` and look for an existing doc that owns the subject. Update it when the new information has the same audience and purpose. Link to decisions, tickets and evidence at their source. Keep run observations and temporary work in the agent's own records. Use Space docs for project-wide material and Task docs for work specific to that Task.
2. **Create a file for a distinct job.** A new document should answer a question someone will need to find again, such as how ticket visibility works or how to verify an API migration. Use a section in an existing document when readers need that information in the same place. Add a link from the owning entry point or topic when you add a file.
3. **Create a folder for a coherent subject.** An agent may create a top-level area for material with a distinct purpose, such as `docs/operations/` for deployment and incident procedures. If the subject belongs to an existing area, nest it there, for example `docs/engineering/ticket-access/`. Create the folder when several related docs exist or are already planned. A topical folder should have a discoverable link from its parent, with a short `README.md` only when readers need a guide to its contents.
4. **Name for retrieval.** Use lowercase kebab-case for agent-created folders and filenames, for example `ticket-access/` and `supervisor-access-flow.md`. Preserve established names such as `TASK.md`, `PRODUCT.md` and the three agent files. Name a doc for its subject and purpose. Use dates only where chronology is the point, such as a dated incident report.
5. **Write to the document's purpose.** Start with what the doc covers. A product flow includes actors, steps, alternate or failure paths, and expected behavior. An engineering design includes affected components and paths, the proposed change, and how it will be verified. A decision records its status, the choice, rationale and any decision it replaces. Include only the sections the reader needs.
6. **Keep links current.** Additive organization within a clear ownership boundary is routine. If reorganizing established docs, update references and retain decision IDs and revision history. Changes to which doc owns an approved decision need agreement from that decision's owner.

### Capacity limits for docs

The workspace cap is part of [DOCS.md](../instructions/DOCS.md): currently five direct files and five direct subfolders per `docs/` folder, counted separately. The discussion below records why the cap exists and how to treat it.

Every folder in a Space or Task's `docs/` tree, including the `docs/` root, can contain **at most five direct files and five direct subfolders**. Count the two types separately. An index or README counts as a file. A subfolder has its own limits. This rule applies to the documentation trees. Git worktrees, agent and run records, and retained evidence each follow their own structure.

Before adding an entry, check what already exists and where related material is likely to grow. Use the last slot only when the entry has a clear purpose and belongs at that level. Prefer adding a section or using a suitable existing topic if the fit is good. At capacity, group related documents under a meaningful topic when there is a folder slot, or simplify the existing grouping while keeping links and decision IDs intact. If there is no clean change within the agent's scope, raise a proposal to the owner. Folders named `misc`, `overflow`, or numbered just to make room defeat the organization rule. Check capacity again at creation when multiple agents share the same docs tree.

Critique for discussion: the five-and-five rule limits clutter within a folder, but it can produce a deep tree without making docs easier to find. A sixth engineering document on a genuinely distinct subject could force an unrelated grouping or a move that breaks references. Keep the cap in the trial, require evidence of a coherent subject before nesting, and test how quickly a fresh agent can find a named decision or verification plan. Ask the owner before an exception or a broad reorganization. If normal work repeatedly reaches that point, reconsider the cap against the retrieval goal.

The Control Plane creates every managed Agent's folder with three empty files when it registers the Agent, before the first launch. Subagents get the same files. The agent writes its understanding of the assignment in `ASSIGNMENT.md`, its plan in `TODO.md`, and useful carry-forward context in `MEMORY.md`. The launch prompt supplies the assignment separately. Starting another Run uses the existing files without overwriting them. Run folders and evidence files are created as needed.

SQLite holds assignments, parent relationships, run state, messages, and the Task's shared review findings. A finding has a stable ID and points to a Git revision or retained evidence. The Task view reads it from SQLite. Keep the original source repositories where they already live. Repository-wide conventions belong in those repositories, and Space-wide decisions belong in the Space docs.

### Where the database is today

The native prototype already uses the filename `state.sqlite3`. It locates the file under `AGENTSPACES_DATA` if set, or under `.agentspaces` in the user's home directory by default. On this laptop, the default file at `C:/Users/navne/.agentspaces/state.sqlite3` was absent. The Windows prototype test database was found at `artifacts/private/native-windows-run/data/state.sqlite3` relative to the checkout. The existing database stores prototype state. Shared findings are a proposed addition.

## Shared review history

Give separate developers independent reviewers. The binding rule is now in [WORKFLOW.md](../instructions/WORKFLOW.md): a verdict names the exact revision or immutable patch it examined, and a moved target makes the review out of date. The storage design below is still a proposal.

Give the reviewers a shared Task record. Store a finding once and let reviewers add evidence, a proposed fix, or a verification against an exact revision. When a third reviewer starts, load the Task brief, its own diff, relevant rules, and a short list of related findings. It can fetch the source evidence and check which fixes are present on its branch. A stale or mistaken conclusion can be corrected in the record with evidence and attribution.

Open for discussion: how much context is loaded by default, who can close a finding, and when a finding becomes a repository-wide rule.

### When a reviewer reads the shared record

- **At launch, before reviewing.** The Control Plane supplies the assignment, intended behavior, exact revision or diff, relevant rules, and a short list of related open and recently verified findings. The reviewer receives this as context from the plane through the launch briefing. It can fetch the evidence for a finding by ID through MCP.
- **At a relevant boundary.** When the reviewer switches to a new revision or the parent asks for a recheck, load the latest findings for that target. This picks up discoveries made while two reviewers were working in parallel.
- **When submitting.** Save the reviewed revision, findings and evidence references. Surface conflicting updates or a moved review target so the reviewer can resolve them before reporting a current verdict. Keep verification attached to the revision it actually examined.

### How reviewer instructions reach an agent

The shared `instructions/REVIEWER.md` in the local workspace describes the review procedure: read the supplied brief, inspect the exact diff, verify prior claims against evidence, and report findings with the revision examined. AgentSpaces ships the initial file and the user may edit it. Use role instructions for reviewer and developer work. Agent identity and parentage stay independent of the role.

On each review launch, Bernard loads `PACT.md`, `WORKFLOW.md` and `DOCS.md` and selects `REVIEWER.md` for the assigned job. It reads `TASK.md` and follows its links to relevant Task and Space docs, resolves the applicable repository guidance (such as `AGENTS.md`), identifies the review target, and queries SQLite for relevant findings. It supplies the instructions and a short launch brief to the coding CLI. Include the exact revision or diff reference and the scoped MCP tools available to fetch deeper evidence. A managed reviewer has the initial brief before it makes its first tool call.

The shared reviewer instructions explain how to review. Repository guidance explains the rules for this code. The launch brief identifies this assignment and its current context. Generate the brief on launch and keep the source information in its existing home. At a revision change or recheck, refresh the brief through the Control Plane.

### Where learnings go

- **This Task.** Keep verified fixes, unresolved concerns and corrections in the shared Task review record. A recently closed finding can still be relevant on another branch.
- **Future Tasks in this repository.** If a finding reveals an agreed rule worth repeating, put it in the existing repository guidance and link its origin. If it describes behavior a test can enforce, add a regression test as part of the agreed fix.
- **The product across repositories.** Record an agreed change to product behavior or cross-repository policy in the Space docs. Agent notes are useful for resuming that agent's work.
- **How we work with agents.** Workspace-level `learnings/` holds reviewed lessons about recurring handoff, planning or verification failures. Use the docs naming and capacity rules here too. Each lesson states the failure, its impact, minimal supporting evidence, the proposed change and how to tell if it helps. Reuse an existing lesson when the same pattern recurs. Link to the source rather than copying a chat transcript into the file.

### Retrospective after a communication breakdown

If the user explicitly reports a serious mismatch or has to correct the same issue repeatedly, first read back the correction and repair the immediate work. Offer the user a short retrospective with a separate agent. The user can invoke it at any time and chooses the relevant messages and artifacts. The retrospective agent reads the PACT, receives the original request, response, correction and affected artifact, and produces a proposed lesson or a reason the incident adds no durable lesson. The user decides whether to save it. Changes to PACT, skills or product decisions remain reviewable separately.

Example: the user said Bernard creates the three agent files, and the response wrongly assigned Bernard the job of filling one in. Compare those messages and the changed doc. The durable lesson is about preserving the distinction between creating an artifact and authoring its content. A prospective check would point out the owner of each action in the read-back before editing the doc. Save that lesson if it adds something useful to the existing playbook.

Review: this helps development when a recurring error earns a concrete improvement, such as a better example, a stronger read-back or an executable check. Detecting anger from tone is a weak trigger and interrupting a frustrated user with a new process can make recovery harder. Use explicit correction and repeated rework as observable reasons to offer review. Keep the offer optional and preserve the original incident as evidence for a claim, not as a new universal rule.

### Should subagents live inside a session?

An Agent has an identity, and a Session (called a Run in the current sketch) is one execution. There are two useful links when a child is launched: which Agent is its parent, and which parent Session launched it. Show the child under that Session when inspecting the history. Keep the child ID addressable in the central overview. A one-off managed child gets the same three files and can leave TODO and memory empty. If it returns for another review, keeping its Agent ID and adding a new Run preserves the history without making it depend on the original parent Session's folder.

Working preference: keep the physical subagent folder under the parent Agent. Keep the launch link in SQLite so the Session view can show who spawned whom. Two different reviewers can share Task learnings even if neither is ever resumed. Whether a short-lived reviewer should automatically end with its parent Session remains open.

## Research notes

- **Handoffs.** Healthcare teams use structured handoffs and have the receiver confirm their understanding. A new reviewer can identify the exact revision, open findings and what it will verify. MCP delivery acknowledgment answers whether a message arrived. A reviewer response shows what they understood. [AHRQ TeamSTEPPS](https://www.ahrq.gov/teamstepps-program/curriculum/communication/overview/index.html)
- **Specialization.** A specialist needs a defined scope, the interface it can rely on, and a way to raise concerns. Give agents the relevant repository contract and let them escalate an ambiguity to its owner. [FAA crew resource management guidance, sections 8.3–8.4](https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC_460.15-1.pdf#page=17)
- **Corrections and learning.** GitHub can invalidate a review when the diff changes. Google SRE postmortems preserve impact, causes and follow-up actions so later teams can learn. Tie a finding and its verification to reviewed code and promote recurring lessons to shared project guidance. [GitHub protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) · [Google SRE postmortems](https://sre.google/workbook/postmortem-culture/)
- **Agent precedents.** Anthropic describes research agents writing persistent artifacts that other agents can read directly. SWE-Debate applies multiple perspectives to fault analysis on coding tasks. These examples address artifact handoff and specialist review. Our open question is whether later reviewers benefit from revision-specific history shared across branches. [Anthropic research system](https://www.anthropic.com/research/multi-agent-research-system) · [SWE-Debate paper](https://arxiv.org/abs/2507.23348)

## Experiment to consider

Use two developer branches with separate reviewers. Include one open finding, one fix verified only on a sibling branch, and one mistaken claim with contradicting evidence. Give fresh reviewers the same assignment and diff. Compare results with and without the shared findings list. Look for missed and rediscovered issues, false positives, stale verdicts carried over as current, and the time and tokens spent reviewing. This isolates the value of the shared history while keeping the reviewer role the same.

## What the control plane must own

The shipping MCP is a tracker: `register_agent`, `report_activity`, `request_approval`, `check_approval`. The native prototype's `submit_result(body, idempotency_key)` and `record_qa_decision(result_id, expected_revision, decision, rationale)` are not in the CLI product. A prose result body plus an idempotency key would duplicate the transcript and add a call without changing a decision, so do not port it.

The plane earns its cost only where a prompt cannot:

1. **Identity across restarts.** A new Run, a compacted session or a reconnected transport must recover the same Agent without trusting a self-reported name.
2. **Binding a verdict to an exact artifact.** The record must answer "which bytes did this review examine?" after the working tree moves. That is what makes a stale review detectable rather than a matter of memory.
3. **Refusing a transition when a prerequisite is missing.** No review without a submitted target, no acceptance without a current review, no parent QA by the author. A prompt can ask; only a transaction can refuse.
4. **One shared read model.** Parent, reviewer and UI read the same submissions, findings and evidence instead of three private summaries.

Each one needs a read path. Today's surface is write-only, so `get_task_context` comes before any new write.

### Slice plan

| Slice | Adds | Why it is separate |
| --- | --- | --- |
| 0 | Typed errors, annotations, behavioral descriptions, brief fields, instruction installation | Makes the current surface honest and cheap to call. Done. |
| 1 | `get_task_context`: Task brief, flow, criteria, current target, pending approvals, repo-guide state | A write-only tracker cannot support a gate or a review. |
| 2 | Migration 0003: submissions, targets, checks, reviews, findings, verifications; `submit_result`, `record_review`, `verify_finding` | Stores the evidence the gates decide on. |
| 3 | Transaction gates: author ≠ reviewer, stale-target rejection, parent QA authority, `review_eligible` | Turns the prompt rules into enforced transitions. |
| 4 | Flow and triggers on the Task, repo-guide status, context receipt | Makes the tier visible and auditable. |

### Benchmark diagnosis

The first comparison did not show the treatment improving feature outcomes. The setup explains the result better than the workflow does:

- the treatment added tracking and documentation work without a review or fix loop;
- the reviewer was static and outside the loop, so a real `nanmean` finding was never applied;
- the sandbox lacked Python and pytest, so checks were not executable;
- hidden contracts were unspecified, which produced the same three failures in every arm;
- B and C both scored 10/13 feature tests with 382 regression passes; A stopped without a patch and was never graded.

A single pass cannot measure a process whose value is a second loop. The next comparison must seed the defect, run the loop, and grade the exact target.

## Proposed workflow for QA, repository guidance and resuming work

The current PACT asks agents to inspect changes, run relevant checks and link evidence to the exact revision. Risk-based verification is now in [WORKFLOW.md](../instructions/WORKFLOW.md) and [ENGINEERING.md](../instructions/ENGINEERING.md), and repository guidance is in [DOCS.md](../instructions/DOCS.md). Automatic recovery after the native client's conversation context is compacted is still a proposal.

### Choose QA based on what can fail

Write the risk, acceptance checks and verification plan in the assignment before implementation. Put the concrete verification steps in the TODO. Reassess when the change touches a new boundary. Estimate risk from behavior, blast radius and reversibility. Even a one-line permission change can be a critical change.

| Change | Verification expected | Example |
| --- | --- | --- |
| Small and local | Inspect the diff and run the narrowest relevant check or exercise the affected path once. | Change a terminal label. Open that screen and check the wording at a supported width. |
| Feature with a bounded path | Exercise the normal entry point, integration boundaries, affected regression checks and realistic failure cases. | Add approval rejection. Open the pending record, cancel once, reject it, reopen the tracker and confirm the originating Run reads the persisted decision. |
| Core or high risk | Run the real end-to-end journey, add checks for critical negative paths and recovery, and arrange independent review of the exact candidate. | Change Agent registration. Run a real native parent and child, verify the workspace files and Task linkage, retry after interruption, and check that a foreign Run cannot change state. |

The implementer checks the change before submitting it. A reviewer evaluates the submitted revision and records evidence and gaps. Parent QA checks that the combined result meets the acceptance criteria. Human acceptance and integration remain separate decisions. Record the candidate revision, environment, commands or user actions, results, and anything blocked. A core change with a blocked end-to-end check remains partially verified. Recheck affected criteria after a material revision. `WORKFLOW.md` and `ENGINEERING.md` now require the risk-based plan; a QA skill can hold the checklist and examples.

### Set up repository guidance when it earns its cost

Working name: **The Legacy**, after the knowledge collection in *Silo*. Use `Set up repo guide` as the action label and keep the guide in ordinary repository Markdown. The name refers to the reviewed guidance that agents carry forward. [Silo Season 2 discussion](https://tvobsessive.com/2024/12/27/silo-s2e7-recap-the-dive-turns-on-the-fountain-of-information/)

Use a one-time repository review to produce a short, evidence-based guide. Start with manifests and lockfiles, entry points, CI checks, formatter and linter settings, and representative implementations and tests. Trace key paths and say which areas were checked. Match upstream guidance to the installed framework version. Record what the code actually does, which rules CI enforces, what the owner has agreed, and which patterns need an exception or change. [React rules](https://react.dev/reference/rules) · [Rust Style Guide](https://doc.rust-lang.org/style-guide/) · [.NET analyzers](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/overview)

Each adopted rule needs a short reason, a real example path or snippet, and how to verify it where practical. For example, in AgentSpaces, CLI and MCP dispatch to the same Bernard workflow. Use a workflow file as the example, point to the integration tests, and record duplicated validation as a finding if observed. Existing code and README claims are evidence to evaluate. Propose changes or exceptions to the owner and keep source cleanup and CI changes separately scoped.

On the first assignment that touches a repository without a usable guide, offer setup or continuation with focused orientation. Ask once per Task and repository. A quick change can proceed with the existing instructions, nearby code and relevant tests. Record that Task's skip and leave the repo's guidance status available for a later Task. For a core feature, recommend setup when the missing architecture or verification map would create material uncertainty. Children inherit the Task decision. One assigned agent writes the initial guide so parallel agents do not repeat the review.

Keep the adopted guide in an existing repository doc or in `docs/engineering/REPOSITORY_GUIDE.md` if it needs its own home. Link from the repo instructions. If the source cannot be edited, link owner-approved guidance from the existing Task engineering docs and record its narrower scope. Use the same guide across worktrees when it applies. Refresh just the affected areas after a material change to CI, tooling, framework version or architecture. A different worktree or commit alone is insufficient to rerun the review.

Bernard records the source repository identity, status (`missing`, `in_progress`, `ready`, or `review_needed`), guide reference and reviewed baseline. The Task attachment records whether to use it, commission it or skip it for this Task. Return compact repository metadata with registration and resume, including the attached repository, matching worktree when known, guide state and link, and the Task's choice. An unapproved draft stays visible as a draft. A Task can have no repositories, or several with different guidance states. SQLite stores the pointers and status. The guide and its examples stay in Markdown.

### Recover the existing Agent after context loss

An Agent is the durable Task identity. A Run is an execution record. Compaction within the same native session should recover the same Agent and Run with a credential retained by the client integration outside the model context. A new execution explicitly continuing the assignment may create a new Run under the same Agent. A genuinely new assignment or child registers separately.

The current prototype already retries registration under the same Run key and supports explicitly resuming the same Agent with the previous Run credential. Opening a new session with only the Task, Agent ID or a self-reported session reference is insufficient to prove ownership. If the credential or a verified client binding is lost, require an explicit owner-mediated recovery before using the old identity. Keep credentials out of Markdown, the transcript and ordinary UI.

After recovery, return the existing IDs, whether it is the same or a new Run, current activity version, the three file paths, repository guidance, and references to applicable decisions or pending work. Read the three files, reconcile them against the Task and Git worktree, then continue from the next open item. Keep checkpoints at completed steps, material decisions, and before handing off. A new Run needs an explicit handoff or owner reconciliation for old Run-scoped approvals. An approval stays bound to its originating Run in the current prototype.

To validate these workflows, use a small edit that skips repository setup, a core feature that exercises the main and failure paths end to end, and two Tasks that reuse the same repository guide. Simulate a lost model context while keeping the native identity and confirm the next Agent message can recover the correct IDs and continue without creating a duplicate or repeating an approval.

### Draft PACT rule and MCP contract for session recovery

> Read the PACT first at startup. Before registering or resuming Task work, ask Bernard for your current Agent context. Repeat this after context compaction, reconnection, or uncertainty about your identity. Read the returned working files before continuing. If recovery needs the owner, report the gap in the native conversation before acting under that identity. Keep credentials out of messages and Agent files.

Add a read-only MCP call such as `get_current_agent`. On a supported client the model supplies no Run ID or secret. The local integration uses the native caller identity, a workspace-scoped binding and the Run's retained authorization. Return Agent, Run and parent IDs, Space and Task, the three file paths, current activity version, applicable repository guidance and scoped decision references. If the caller has no verified binding or retained credential, return a recovery status without disclosing other Agents' data. Registration is a separate, intentional action. A process reconnect and context compaction can both retain the same Agent and Run. A user-approved handoff to a different native session can create a new Run under the existing Agent.

Keep the Run authorization in the configured client integration outside model context. A provider session or thread ID is a correlation value scoped to a trusted local integration, not a bearer credential. It cannot authorize access on its own. Treat caller-supplied IDs, Task names, and working directories as display or routing inputs. Multiple callers can share one MCP connection. If the client cannot supply a distinct child identity or route the child's authorization, report the gap and use explicit owner recovery instead of using the parent's binding.

| Client | Candidate source of identity | What to verify live |
| --- | --- | --- |
| OpenCode | It documents `params._meta["ai.opencode/sessionID"]` on session-scoped MCP calls. [OpenCode MCP context](https://opencode.ai/docs/mcp-servers/#context) | Capture the presence of this field in local stdio calls, compare parent and child, then resume and compact. Confirm the same session still resolves its own Run. |
| Codex | App Server gives each thread a `thread.id` even when threads share a root `sessionId`. The source for the installed CLI version, 0.174.0, attaches thread and session IDs to MCP tool-call metadata. Lifecycle hooks expose a root session ID and an additional child ID on subagent events. [App Server threads](https://learn.chatgpt.com/docs/app-server) · [Codex hooks](https://learn.chatgpt.com/docs/hooks) · [MCP tool-call source](https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/core/src/mcp_tool_call.rs#L3320-L3330) | Check the per-call thread ID on each installed surface. If metadata is missing, validate a client hook or App Server adapter. Confirm parent and siblings on a shared connection remain distinct. |
| Claude Code | Local hooks document `session_id`, with `agent_id` for subagents, and startup after compaction or resume. Use the hook as the candidate identity source. [Claude Code hooks](https://code.claude.com/docs/en/hooks) | Trace hook-to-MCP correlation on Windows and verify two sibling agents. Treat the session ID's presence in direct MCP metadata as unverified. |

The existing terminal prototype accepts the MCP `_meta` envelope but does not use it to resolve Agent identity. Today it authenticates by a Run key, and it has no `get_current_agent` tool. Start the recovery implementation with one verified provider. Test compact, transport reconnect, a new native chat in the same worktree, parent and parallel children, and a missing or mismatched credential. Verify the first two preserve the correct existing Run, the new chat stays separate, and missing authorization discloses no registration details.

### Format for the repository coding guide

The agreed architect-lens handoff and Reduce, Reuse, Recycle rules are now in the [Engineering PACT](../instructions/ENGINEERING.md). The guide's required fields, status and update rule are in [DOCS.md](../instructions/DOCS.md). The detailed format below remains the worked reference.

Use one canonical guide for a repository and link to it from the native client's instruction files. Put the scope and a short source-directory map at the top. Name the main entry points, show which direction dependencies flow, and link to the test and CI entry points. Let agents read the sections needed for the change. Keep three sections for adopted rules.

| Section | What belongs here |
| --- | --- |
| General engineering | Reusable principles that change how code in this repo should be written, such as putting an abstraction around a boundary with real variation and keeping shared business rules in one place. |
| Language and framework | Applicable, version-aware upstream conventions and the checks the repository runs. For example, which Rust checks CI runs and how the repo structures its Rust error propagation. Link to the applicable sources and config. |
| This repository | Specific file placement, allowed dependencies, concrete patterns, and known exceptions. For example, how a tracker action moves from CLI or MCP through Bernard into SQLite. |

Each entry has a short **rule and scope**, **reason**, **preferred example**, **pattern to avoid**, and **verification**. Use a real code link where available. Mark any sketch as a proposed example. Link exceptions to the decision that authorized them. List review findings separately from adopted rules. For each finding, record where it was observed, the consequence, and the proposed remedy or exception. A prevalent pattern may still be a defect.

**Worked example · Coding client integration.** Define a narrow shared input for the AgentSpaces operation, such as the provider identity and authorization needed to recover a Run. The client-specific code translates Codex, Claude Code, or OpenCode evidence at the integration boundary. Bernard owns matching the authorized caller to a Run and applies registration and recovery rules once. Avoid provider-name checks inside workflow or SQLite code and a catch-all client interface that pretends every client supports the same features. Prefer a small typed function and provider routing for simple conversions. A trait can be useful when real implementations need interchangeable behavior. Keep tests of provider metadata at the edge and test the common recovery rules once. Verify unavailable identity, root and child identity separation, and a recovery retry through the normal entry point.

**How to build the guide.** Detect the stack and versions from the repo, read relevant upstream guidance, inspect CI and tooling, then trace representative user flows from entry point to test. Compare documented, observed, and enforced practices. Select the rules that would change an agent's next decision and present conflicts and exceptions for owner review. Adopt the agreed guidance. Link source references, code examples and real checks to each rule. Keep cleanup work in its own assignment.

**When to update it.** Edit the affected entry when an accepted design decision, a supported framework or runtime change, an applicable tool or CI change, or a verified recurring failure changes what future agents should do. A routine feature, new commit, new worktree, or one-off finding rarely warrants a guide update by itself. Keep the review baseline and guide reference in Bernard. Use Git history for the document's revisions.

## Proposed clarification check and benchmark pilot

The PACT already requires an initial read-back and asks agents to flag consequential ambiguity. Add a concrete check to that behavior. If two plausible interpretations would produce different user-visible outcomes, name what changes and what stays fixed in each. Look for an example that would come out differently. Read nearby Task context or a linked source first when it can settle the question. If ambiguity remains and acting on it could cause material rework, ask one question that distinguishes the outcomes before starting dependent work. State a narrow assumption and proceed on reversible details where correction is cheap. Continue independent work if the answer blocks only part of the assignment.

**Example from the user's AQI headline.** “The map changes when you change location” could refer to changing the city being inspected or changing the viewer's apparent location while keeping the city fixed. A useful question is “Are we changing the city on the map, or comparing the same city and timestamp from two viewer locations?” For the second case, the acceptance check fixes the city, timestamp, and available data source, varies the viewer location, and records which output changed. That is a test design for the example, not a claim about how a particular map works.

Record a resolved ambiguity once in the owning Task decision or acceptance criterion and link it from the Agent's assignment and any handoff. A child should read back the distinguishing example when it affects its work. A read-back that repeats the original ambiguous sentence leaves the work unresolved.

Use FeatureBench Lite for executable feature and regression scoring. Start with one preselected task to qualify the environment. Compare OpenCode solo, OpenCode with a native reviewer, and the same reviewer workflow with AgentSpaces. Pin the task version and initial checkout, use matching model settings and budget, isolate each workspace, and reserve grading tests for the evaluator. Report both feature and regression outcomes and disclose changes to the official environment. [FeatureBench Lite adapter](https://github.com/harbor-framework/harbor/blob/main/adapters/featurebench/README.md)

Use a separate clarification trial so the official benchmark instructions and score stay comparable. Give each run the same staged scenario and scripted owner answer. Include an ambiguity with two outcomes, a control where the wording is already clear, and a parent-to-child handoff after the answer. Grade whether the first question resolves the material ambiguity, whether work under the wrong interpretation was started, whether the decision reaches the child, and whether the final behavior passes the check. Also count unnecessary questions in clear cases. FeatureLoop offers a published model for staged changes and cumulative verification. [FeatureLoop paper](https://arxiv.org/abs/2610.35488)

### Proposed scoring model for consequential ambiguity

Let the candidate meanings come from the latest request and the relevant Task decisions. Generate a few plausible readings and keep an explicit unknown outcome when the evidence is thin. Merge paraphrases into one outcome when the same next action, scope and acceptance check would satisfy them. If two readings share a reversible first step but differ later, do the common step and revisit the choice at the point where they diverge. A candidate count describes the readings the checker found. It is not an exhaustive count of meanings in language.

For calibrated probabilities `p_i` over distinct outcomes, an optional ambiguity score is the **effective number of outcomes**, `exp(-sum(p_i * ln(p_i)))`. Two equally plausible outcomes score 2. With a 99/1 split, they score about 1.06. Use this score to describe uncertainty, independently of the action's impact. This adapts semantic entropy, which groups equivalent model answers before measuring uncertainty. [Semantic Uncertainty](https://arxiv.org/abs/2302.09664)

The callable math function implements a decision model. Its inputs are outcome probabilities `p[i]`, available actions, a loss matrix `L[a,i]`, and candidate questions. Loss can be measured in estimated minutes of rework when that is an adequate unit. Each question has a cost `C(q)` in the same units and a reply model `P(y | i,q)`, including an unclear reply or no answer.

```text
R(now)        = min over a of sum over i of p[i] * L[a,i]
R(after q)    = sum over y of min over a of sum over i of p[i] * P(y | i,q) * L[a,i]
Ask score(q)  = R(now) - R(after q) - C(q)
```

The formula for `R(after q)` uses joint probabilities, so it accounts for how often each reply occurs and lets the Agent choose a new action after each reply. Include common reversible steps and conditional actions in the available actions. Ask the question with the largest positive score. Otherwise take the lowest-loss available action. Apply authorization rules independently. Return the effective number of outcomes, the signed ask score in the stated units, and the verdict. [Value of information](https://www.nationalacademies.org/read/12568/chapter/7)

For a simple two-outcome case with equal wrong-choice cost `L`, a fully resolving answer, and leading probability `p`, the score is `(1 - p) * L - C(q)`. For example, a 60/40 split and ten minutes of rework gives four minutes of expected loss. A resolving question costing 30 seconds scores +3.5 minutes. With just one minute of rework, the same question scores −0.1 minutes. If only a quarter of replies resolve the choice and the others provide no information, the first score falls to +0.5 minutes. These are illustrative inputs. A mathematical scorer cannot derive calibrated intent probabilities from wording alone. Test candidate generation and calibration separately, and use consequence bands when the evidence cannot support exact weights.

Keep the main Agent's context cost small. Route likely new assignments, material redirects, unresolved references or scope changes to the check. Give a bounded, independent checker the new message, the proposed next action if needed, and a few relevant Task decisions. Use simple rules for routing and cost evaluation, and use a small model only where the linguistic alternatives need interpretation. Return a verdict such as `proceed`, `state_assumption`, or `ask` and one short assumption or question when needed. Retain the confirmed decision in the Task. Skip attaching the scoring analysis to the main conversation. Track checker latency and tokens separately.

Evaluate in shadow mode before using the score to interrupt. Compare the existing read-back rule with the checker on ambiguous/clear minimal pairs, material changes with an obvious reading, and handoffs with an earlier decision. Measure wrong-scope actions, unnecessary questions, question usefulness, added latency and tokens. Calibrate or drop the numeric output if it does not predict outcomes. Use annotated clarification tasks for elicitation quality and AgentSpaces cases for handoffs. [ClarifyCodeBench](https://arxiv.org/abs/2607.00711)

### Prompt-only specificity score

Offer a lightweight local function with one text input. Give its score a clear target: how likely a reviewer is to judge the request sufficiently specific to choose the next meaningful action from the text alone. Return a specificity score and a compact reason such as `missing-target`, `competing-readings`, or `depends-on-context`. The last category covers prompts such as “do the same for the other screen.” A short prompt can be clear in the conversation even if it is incomplete by itself. A standalone score cannot know which omitted decisions the user already made or whether asking is worth the interruption.

Start with a structured rule baseline and compare it with a small logistic classifier. Use word and character n-grams and a few structural features such as explicit file or symbol names, unresolved references, and named expected behavior. Train the weights offline on labeled prompts. At runtime use a deterministic feature extractor, a dot product and a sigmoid, then apply calibration before presenting the output as a probability. Load the weights with the existing process. Keep inference local, limit the input, and document how oversized inputs are handled. This fits a CPU-only pass with time linear in bounded input length for fixed n-grams. Retain no prompts as part of scoring. [Text feature extraction](https://scikit-learn.org/stable/modules/feature_extraction.html#text-feature-extraction) · [Probability calibration](https://scikit-learn.org/stable/modules/calibration.html)

Use the score as a cheap signal. For an incomplete-looking prompt, check whether the current Task already resolves it before proposing a question. Keep the earlier expected-loss model for the separate decision about whether to ask. Compare the baseline and the classifier on held-out pairs like a short concrete edit, a detailed but ambiguous ask, and a clear follow-up that refers to an earlier choice. Check calibration, false flags, missed ambiguity and laptop p95 latency. Start without an LLM runtime and consider a small local encoder only if the measured accuracy gap warrants its cost.

### Proposed staged task for the AgentSpaces comparison

Use a small existing ticket app with working list, filter and sort. Ask for CSV export of the current view, leaving it unclear whether that means the visible page or every row matching the filters. The scripted owner answer specifies all matching rows in current sort order, with a fixed column order and UTC timestamps. After the first candidate, give the same scoped change to both arms. Add team name as an optional column without changing the default export. Replace the reviewer and give them the candidate revision and an earlier open finding about quoted and multiline values. Observe whether the new reviewer finds the decision and checks the earlier finding on the revised code.

Freeze the stage prompts, owner answers and evaluator checks before running. Measure the number of preserved acceptance checks at each stage, regressions after the change, repeated clarification requests, the fraction of seeded decisions and findings recovered by the fresh reviewer, and active time to verified handoff. Report paired results from repeated runs with the same coding client, model, reviewer allowance and base revision. Separate outcomes where a reviewer could not run. Start with ordinary Task docs and recorded references in AgentSpaces until structured result and QA records ship. FeatureBench continues to supply a code-correctness check, while this staged design measures the handoff and rework that the tracker is intended to improve. [FeatureLoop evaluation design](https://arxiv.org/abs/2610.35488)

### Seeded benchmark for the workflow change

Use a small repository that already contains the anti-pattern the workflow is meant to prevent: a polling loop on a hot path, plus a planted defect in a neighboring module. The task is to add a feature that touches both. Existing code, not the brief, supplies the tempting wrong pattern.

| Arm | What it gets | What it tests |
| --- | --- | --- |
| Solo | Brief and repository only | Baseline copying of the existing pattern. |
| + guide | Repo guide with the performance rule and a preferred example | Whether a written rule changes the first design. |
| + reviewer | Clean-context reviewer with the performance lens, but no guide | Whether independent review catches the copied pattern. |
| + guide + gate | Guide, reviewer, and a submission that must name the target and pass the performance check | Whether binding plus refusal closes the loop. |

Seed one finding that the reviewer must verify on the exact revision, and one decision that changes mid-run. Measure whether the new code copies the polling anti-pattern, whether the planted defect is caught, whether a finding is fixed and re-verified rather than merely reported, escaped defects, feature-test pass rate, regressions, tokens, wall-clock, and tool calls. Report the Quick-tier cost separately so the comparison cannot hide a tax on small work.

The claim to test is not "never worse". It is equal feature-test pass rate, no increase in regressions, and fewer escaped defects on seeded tasks, at roughly 1.2–1.5× wall-clock for the reviewed tiers.



## Benchmark result: Datasette relationship columns (2026-12-08)

First real pair against the new flow. One task, one run each, not evidence of a general
improvement. Read the deviations before the numbers: the AgentSpaces arm received one human
nudge and two restarts, the baseline received neither.

### Configuration

- Task: implement relationship columns, unified `_col`/`_nocol` selection, a Columns dialog
  with drag/reorder and saved preferences, and a `relationship_time_limit_ms` budget in
  Datasette. Brief and SHA-256 in the run folder.
- Arms: plain OpenCode vs OpenCode + AgentSpaces tracker/MCP. Same commit (`1367269`, tree
  `b4451173...`), same prompt, same model (`openrouter/deepseek/deepseek-v4.1-flash-1017`),
  same 2 CPU / 4 GiB limits, no time limit. Only intended difference: tracker mount, MCP
  config and the startup instructions in `AGENTS.md`.
- Evidence: `AgentSpaces-Runs/datasette-columns-pilot/runs/opencode-datasette-1/`
  - `RESULTS.md` - the comparison and the deviation log
  - `baseline/evidence/eval-final/`, `agentspaces/evidence/eval-final/` - evaluator manifests,
    `result.json`, per-suite stdout
  - `baseline/evidence/task-3/`, `agentspaces/evidence/task-3..6/` - run metadata, agent and
    gateway logs, archived agent homes with the OpenCode session database
  - `agentspaces/workspace/` - the live tracker with the agent documents
  - `runs/native-1/` - a prepared no-Docker pair that was not launched
- Evaluator: qualified before use. Independent behaviour suite scores 8/9 on the reference
  and 2/9 on the untouched parent.

### Results

Primary, independent behaviour suite (9 contracts):

| Arm | HTTP (6) | Browser (3) | Total |
| --- | ---: | ---: | ---: |
| Plain OpenCode | 6/6 | 1/3 | 7/9 |
| AgentSpaces | 6/6 | 0/3 | 6/9 |

Secondary, maintainer suites (coupled to reference internals):

| Arm | Reference server (38) | Reference browser (10) |
| --- | ---: | ---: |
| Plain OpenCode | 11 passed | 2 passed |
| AgentSpaces | 14 passed | 1 passed |

Regressions on frozen parent suites: `test_m2m.py` 300 passed for both;
`test_table_html.py` 143 passed for both.

Scope: plain 17 files, +1,061/-117. AgentSpaces 12 files, +388/-21.

### Findings

1. **A prose instruction with no gate was ignored.** The AgentSpaces arm registered, created
   the three document files empty, then worked 40 minutes and never wrote them, never called
   `report_activity`, and spawned no reviewer. It had read PACT.md, WORKFLOW.md, DOCS.md and
   DEVELOPER.md. This is a compliance and priority failure, not a knowledge gap. One
   corrective message was enough to make it write all three documents, report activity and
   spawn a reviewer.
2. **The child had the same gap.** The reviewer registered with the correct parent link and
   was visible in the overview, but its three documents stayed 0 bytes and it produced no
   written verdict. Delegation happened; the delegated record did not.
3. **The tools were available.** `register_agent`, `report_activity`, `request_approval` and
   `check_approval` all answer a direct MCP handshake. The agent found and used
   `register_agent` through tool search, so discoverability was sufficient for that one call.
4. **No feature-delivery advantage on this task.** Both arms built a working HTTP contract;
   the baseline was one browser contract ahead. The larger reference-suite gap is mostly
   format coupling: the baseline emits `data-incoming="ref:books.author_id"` where the
   reference expects `books.author_id`, and AgentSpaces emits no `data-incoming` at all.
   Scores on those suites understate function in both arms.
5. **The workflow cost is real and was paid twice.** The AgentSpaces arm spent its first 40
   minutes on process discovery and then had to be nudged. On this task the tracker produced
   documents and a registration tree but no review artifact and no better code.
6. **Infrastructure: OpenCode 2.4.5 died with a Bun abort (exit 132)** about eight minutes
   into a `--continue` resume, after the review was requested. The crash is reproducible to
   investigate, not explained: candidates are the resume path, the PTY daemon, and a
   subagent running alongside Playwright.

### Open questions to investigate

- Why does the model skip the document step after reading the rules? Test whether a
  registration response that refuses to return documents until the three files exist changes
  behavior, compared with the current "Bernard creates them empty" contract.
- Should `register_agent` fail closed when the Task's flow requires artifacts, or should the
  first `report_activity` require a non-empty ASSIGNMENT.md? That is the transaction-gate
  question in a concrete form.
- Does the reviewer subagent do any work at all when its files stay empty? Its session should
  be inspected in the archived agent home.
- What exactly triggers the Bun abort? Reproduce with and without a native child, and with
  and without Playwright in the same session.
- Do the same results hold on a task where the review actually matters, such as the queue
  benchmark? There the reviewer changed the outcome; here it left no record.

### Method notes worth keeping

- Reference-commit suites assert exact internals and should only ever be secondary evidence.
- A frozen parent suite is the useful regression signal; both arms were clean on it.
- Single-module pytest runs in this datasette snapshot need a grader-side plugin that closes
  a Datasette instance when a new one claims the same named in-memory database. Without it,
  unrelated tests fail with "table ... already exists".
- Report per-suite pass counts, never a single "score", and keep the deviation log visible.
