# AgentSpaces documentation rules

Write the smallest durable document that changes a future decision. Link the source; do not copy it. One subject, one owning document.

## Where a document belongs

| What | Where | Entry point |
| --- | --- | --- |
| The agent's own work | `ASSIGNMENT.md`, `TODO.md`, `MEMORY.md` in the agent folder | The registration response |
| Task-specific product or engineering | The Task's `docs/product/` or `docs/engineering/` | `TASK.md` |
| Space-wide decisions | The Space's `docs/product/` or `docs/engineering/` | `SPACE.md` |
| Repository conventions | One shared `ORDER.md` per upstream | Link the approved revision from the Space and affected Tasks |
| Review findings and evidence | Task findings and the submission's evidence folder | The submission or Task view |
| Lessons about how we work | `learnings/`, after a repeated failure and owner review | The lesson index |
| Conversation transcripts | The client's capture record | The Run record |

Do not create a second copy of a document that already has an owner. Space docs govern multiple Tasks; Task docs govern one Task; repository docs govern code.

## The three agent files

Bernard creates these files on first registration. Reconnects preserve edits. Each field below occupies one line. Keep embedded prompts in Markdown comments and replace example values. Link to shared decisions and evidence. Keep one current slice, with no diary or duplicated metadata.

| File | Required form | When to revise | Line cap including headings |
| --- | --- | --- | --- |
| ASSIGNMENT.md | One each of `Outcome:`, `Scope:` (include boundaries), `Check:` (observable acceptance) | Start and scope changes | 40 |
| TODO.md | One step per line. Use `- [ ]` pending, `- [>]` active, `- [!]` blocked or `- [x]` done. At most one active. | Each change of state | 28 |
| MEMORY.md | One `Evidence:` with check and observed result, one `Next:` with the next action or none. Add risks or revision links when useful. | Verification, pause and handoff | 20 |

Registration returns `document_issues` for unfinished work. Run `agentspaces agent check <id>` for a read-only check. Both completion paths require filled fields and at least one step, all done. Keep blocked work open. Each file must be UTF-8 and at most 64 KiB. For older notes, preserve relevant decisions and links while converting to the lines above. The check cannot establish that evidence is true.

## Checkpoints

Add `Path: <repo> <relative-file>` lines to ASSIGNMENT.md as the estimate evolves. Use `agent_workflow` to compare the declared files with observed Git changes. Investigate unexplained changes before including them. Use separate checkouts for concurrent writers. Git can show changed paths, not who edited them.

Follow AGENTS.md throughout the Run. Update the relevant notes when facts change. Before handoff compare them with the actual work. Bernard checks the required fields at completion without tracking edits. Report blocked work with a reason even when notes are incomplete.

## Product and engineering ownership

The Space records accepted behavior and shared constraints. Each Task describes only its proposed change. Keep small changes in TASK.md. For larger changes link one owning document per subject under the Task. On acceptance, reconcile durable changes into the Space and link the Task as evidence.

- Product: entities, allowed transitions, concrete input → output scenarios including failure, explicit exclusions.
- Engineering: link real types and schemas, trace the execution path, list invariants and checks, name affected boundaries.
- Link the implementation or test instead of copying it. Mark unresolved choices as questions. Brief rationale is useful when alternatives would change a decision.

## Choosing a template

Registration returns `templates_path` pointing to `instructions/templates/`. Read the raw Markdown prompt. Copy a template only when the owning document is needed and missing. Fill it and link the result from TASK.md or SPACE.md. Edit the existing document on later passes. Never edit the library to record Task work.

- Quick uses the three agent files and a focused check in MEMORY.md. Link a separate evidence file only for a formal submission.
- Bounded adds review findings and evidence. Put any triggered five-line design note in TASK.md under Context and plan. State the contract, boundary, cost and I/O, risk and check.
- Feature and Epic add `docs/product/SPEC.md` for the behavioral change and `docs/engineering/PLAN.md` for delivery. Keep one set of criteria IDs. Use PLAN.md for dependencies, integration, QA and rollout. Link the architecture decision for Epic.
- Use FLOWS for a distinct reusable journey, HANDOFF for a transfer that needs a separate record and AMENDMENT for a proposed Order exception. Use PRODUCT, ARCHITECTURE and DECISIONS for durable shared knowledge. Link the source instead of copying it.
- Bernard supplies SPACE.md, TASK.md, the three agent files and assigned ORDER.md drafts directly. Never copy those from another Task.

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

- Use the shared ORDER.md from [the Order step](WORKFLOW.md). Link existing repository instructions and cite them as evidence. Preserve local constraints and escalate conflicts. Do not create a parallel guide.
- Record the checkout baseline and approved revision in existing Task evidence. Refresh readiness through Bernard on each affected checkout. A new Task alone does not require another draft.
- One assigned author investigates missing areas. Check [the lifecycle](ORDER-LIFECYCLE.md) for evidence, review and amendments. Only the owner approves.
- A prevalent pattern can still be a defect. Record it as a finding until the owner decides.

## Writing rules

- Lead with the decision or the question the reader must answer. Then give the evidence.
- One subject per document. Link related decisions, code, and evidence at their source.
- Read the embedded prompt and use its review question before handoff. Correct the field that fails. Do not append a separate explanation.
- Make the decision visible in a minute. Use typed fields, state changes, concrete examples and exclusions for product behavior. For work records prefer actions, evidence and the next decision. Use short prose only when the reason changes what a reader should do.
- Try the example twice, undo it or force a failure when applicable. If outcomes differ and no decision settles them, show the alternatives and owner. Link a real test when it exists. Label untested claims.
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
