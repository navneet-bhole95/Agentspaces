# AgentSpaces documentation rules

Write the smallest durable document that changes a future decision. Link the source; do not copy it. One subject, one owning document.

## Where a document belongs

| What | Where | Entry point |
| --- | --- | --- |
| The agent's own work | `ASSIGNMENT.md`, `TODO.md`, `MEMORY.md` in the agent folder | The registration response |
| Task-specific product or engineering | The Task's `docs/product/` or `docs/engineering/` | `TASK.md` |
| Space-wide decisions | The Space's `docs/product/` or `docs/engineering/` | `SPACE.md` |
| Repository conventions | The repository's own `AGENTS.md` or `docs/engineering/REPOSITORY_GUIDE.md` | The repository root |
| Review findings and evidence | Task findings and the submission's evidence folder | The submission or Task view |
| Lessons about how we work | `learnings/`, after a repeated failure and owner review | The lesson index |
| Conversation transcripts | The client's capture record | The Run record |

Do not create a second copy of a document that already has an owner. Space docs govern multiple Tasks; Task docs govern one Task; repository docs govern code.

## The three agent files

Keep each to one page. Revise on a material redirect; do not append a diary.

### `ASSIGNMENT.md`

- Outcome and deliverable.
- In scope and out of scope.
- Acceptance checks, with criterion keys.
- Governing decisions and revisions.
- Assumptions and open questions.
- The read-back: three constraints most likely to change the implementation, one prohibition, the evidence you will produce.

### `TODO.md`

- The current slice, in order.
- Dependencies and what must not be touched.
- State: pending, in progress, done, blocked.
- The verification for each step.
- The next action and the blocker, if any.

### `MEMORY.md`

- Last verified revision.
- What changed since the last Run.
- The next action and the handoff point.
- Evidence references.
- Open risks and unresolved decisions.

Check `MEMORY.md` before pausing, delegating, or finishing. Leave it empty if there is nothing a new Run needs.

## Task and Space artifacts

| Artifact | Use for | Required content |
| --- | --- | --- |
| `TASK.md` | Every Task | Objective, scope, criteria keys, flow and triggers, repositories and guide state, links |
| `SPEC.md` | Feature and Epic | Outcome, non-goals, criteria, decisions, open questions |
| `PLAN.md` | Feature and Epic | Slices, dependencies, owners, risks, checks, integration |
| `FINDINGS.md` | Bounded and above | Stable ID, target revision, criterion, severity, location, evidence, consequence, proposed fix, status |
| `EVIDENCE/` | Any submitted check | Command or procedure, environment, result, gap, digest; link from the submission |

Snapshots are immutable once submitted: the criteria text and the target revision. A later revision gets a new submission or a new verification, not an edit to the old one.

## Repository guide

- Keep it in the repository's existing guidance file or at `docs/engineering/REPOSITORY_GUIDE.md`.
- Each rule has: rule and scope, reason, a real preferred example, the pattern to avoid, and how to verify it.
- Record the status (`missing`, `in_progress`, `ready`, `review_needed`) and the reviewed baseline.
- Ask once per Task and repository. One writer produces the initial guide; children inherit the Task decision.
- Refresh only when CI, the framework or runtime, the architecture, or a verified recurring failure changes what a future agent should do. A new commit or worktree alone is not a reason.
- A prevalent pattern can still be a defect. Record it as a finding, not as a rule, until the owner agrees.

## Writing rules

- Lead with the decision or the question the reader must answer. Then give the evidence.
- One subject per document. Link related decisions, code, and evidence at their source.
- Prefer tables and checklists for procedures; prose for reasoning.
- Use stable keys for criteria (`T1`), decisions (`D3`), and findings (`F-014`).
- Mark observation, inference, assumption, decision, and approval distinctly.
- Follow the workspace folder cap (currently five direct files and five direct subfolders per `docs/` folder). No placeholder documents; ask before an exception.
- Do not write secrets, registration keys, tokens, or full transcripts.
- Do not claim a check, approval, or acceptance that did not happen. State the gap.

## When to update, when to create

Update the owning document when the audience and purpose match. Create a new document only when the subject is distinct and has a durable reader. After a changed decision, contract, or verified recurring failure, recheck the affected documents and link the new revision. Preserve history by superseding with a link; do not rewrite the old record.

## What not to write

- A second PACT or a second Task brief.
- A chat transcript or a status diary.
- A speculative design presented as a decision.
- A rule with no example, check, or owner.
- A finding without a target revision.
