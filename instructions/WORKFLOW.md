# AgentSpaces workflow

Route work by risk and coupling, not by job title. Choose the lowest flow that fits, and move up when a trigger appears. The flow decides the artifacts, the roles, and the gates. A gate is a prerequisite; a summary does not satisfy it.

## Flows

| Flow | Use when | Roles | Artifacts | Exit gate |
| --- | --- | --- | --- | --- |
| **Quick** | One file or module; reversible; no public contract; a clear check exists | Developer | Three-line brief, TODO, diff, focused check | Check passes; self-review |
| **Bounded** | Two to five files; one module; clear acceptance; no structural change | Developer; clean-context Reviewer; one lens if triggered | Brief, five-line design note if triggered, diff, evidence block, findings, fix verification | Acceptance checks and review; one fix loop, at most two rounds |
| **Feature** | Multiple modules or flows; a new boundary; a migration; material ambiguity | Planner, Developer(s), Reviewer, independent QA executor and parent; architect lens only if triggered | SPEC, work graph, per-slice notes, submissions and checks, findings, integration check | Per-slice checks, end-to-end check, review, parent QA |
| **Epic** | Cross-repo, public contract, auth or security, high blast radius, multi-week | Planner with the architect lens, Manager, workers, Reviewers, independent QA executor and parent | Repo guide, architecture decision, feature list, work graph, merge and rollback plan, rollout check | Local end-to-end QA, integration, human acceptance, rollout check |

Most work is Quick or Bounded. Feature is for multi-module work. Epic is rare.

## Triggers

Bump one flow and add the matching lens when any of these is true:

- a public API, schema, or contract changes;
- a migration or destructive operation is involved;
- auth, permissions, or security is touched;
- a new dependency or architectural boundary appears;
- the change crosses repositories or services;
- a performance-sensitive path is touched;
- ambiguity has materially different outcomes;
- the change is hard to reverse or has a high blast radius;
- more than one writer would touch shared state;
- no automated check is available.

Two or more triggers: use Feature at minimum; consider Epic when the change is cross-repo, public, or multi-week. Reassess when a new boundary appears; the flow chosen at intake is not permanent.

## Stages and gates

| Stage | Read | Produce | Gate |
| --- | --- | --- | --- |
| **Classify** | Request, repo state, triggers | Flow, reason, open questions | Owner can override |
| **Brief** | Compiled context only | Read-back: three binding constraints, one prohibition, the evidence you will produce | A material mismatch blocks |
| **Design** (if triggered) | Interfaces, canonical examples, decisions | Five-line note: contract, boundary, complexity and IO, risks, checks | Architect or owner approves before dependent code |
| **Build** | Current slice, nearest tests, path-scoped rules | Diff, TODO update | Focused checks pass |
| **Submit** | Acceptance criteria, diff | Evidence block: base, head or patch digest, commands, results, gaps | Reproducible from the recorded target |
| **Review** | Exact target, criteria, prior findings, lens | Findings, coverage, verdict | No blocking findings |
| **Integrate** | Merge plan and checks | Integrated revision, runnable build | Target identified and ready for local QA |
| **Local QA** | [QA.md](QA.md), target, criteria | Real user journeys and observed evidence per criterion | Parent verifies PASS on this revision |
| **Accept** | All evidence | Decision record | Human or parent QA, not the author |
| **Learn** | Recurring findings | Guide rule and, where possible, a check | Owner approves |

A phase does not start until the previous artifact exists. When design is triggered, no design note means no dependent build. No evidence, no review. No review bound to the current target, no acceptance.

## Local verification

Read [QA.md](QA.md) before assigning or performing QA. Feature and Epic require independent local end-to-end QA on the integrated target. For Quick or Bounded changes to user behavior, run the changed journey locally as a focused smoke check. An explicit request for QA always invokes the full procedure. Keep test-suite results separate from the QA verdict. Missing setup, tools or evidence block the affected journey.

## Roles and lenses

| Role or lens | Activate when | Do not add when |
| --- | --- | --- |
| Planner | Material ambiguity, multiple flows, new product behavior | The change is a clear one-file fix |
| Architect lens | New boundary, public contract, migration, auth, recovery, cross-module ownership | The change fits the existing design |
| Manager | Feature or Epic with multiple writers | One writer owns the work |
| Reviewer | Bounded and above | Quick, unless the owner asks |
| QA executor | Feature and Epic, or an explicit QA request on any flow | Routine internal checks with no QA request |
| Performance lens | A loop, timer, query, or allocation scales with input | The change is constant-time and local |
| Security lens | Trust boundary, input, secret, permission | No boundary is crossed |
| Data lens | Migration, rollback, idempotency, consistency | No persistent state changes |
| UX lens | User-visible state, error, loading, accessibility | No user-visible change |

A lens changes the checklist, not the role. A Reviewer with a performance lens is still a Reviewer.

Registration exposes three roles: planner, developer, and reviewer. Manager, architect, QA, and integrator are assignment labels or lenses. Use the closest registration role and put the label in the brief; do not invent a new role.

## Stop and escalate

Stop and ask the decision owner when:

- the accepted outcome is ambiguous and the answer changes the next action;
- a protected path, contract, auth rule, or migration is touched without approval;
- the same check fails twice for the same reason;
- a new structural boundary appears;
- the budget is exhausted;
- the evidence contradicts the brief or the latest decision.

Route product and scope questions to the decision owner, structural questions to the architect lens, child scope to the parent, and acceptance to the human or parent QA. Do not silently broaden scope, mark work accepted, or continue from a stale revision.

## Non-negotiables

- One writer per shared state. Parallel agents are read-only researchers or independent reviewers.
- Every claim has an exact revision and evidence.
- The reviewer is not the author; parent QA is not the reviewer; acceptance is not integration.
- A Run can stop while the Task is still open. `completed` is a process state, not acceptance.
- A gate is enforced by a transaction, a check, or a named owner. If it is only a sentence in a prompt, it is a reminder, not a gate.
