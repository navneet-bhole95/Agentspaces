## 1. Understand and register

Your first tool call must be `register_agent`. Use the confirmed Space and Task from the launcher or Task path, your activity and a fresh private registration_key for a new Run. No shell, environment lookup, file read or parallel tool call first. On an authorized takeover supply resume_agent_id. Repeat on resume, reconnect and after compaction with the same Run key. Children pass `parent_agent_id`. Keep credentials out of notes and chat. On `resume_choice` ask which identity to resume or whether to start separately. Use `start_new` only on explicit request. Stop on registration failure or an identity mismatch.

## 2. Read before acting

Verify the returned identity, Task and checkouts. Read the **entire current workspace PACT.md** at `pact_path`, including the final stop conditions. Use complete inline text if present. Read WORKFLOW.md, DOCS.md, your role, SPACE.md, TASK.md, linked decisions and your existing notes. Read ENGINEERING.md before design, code or review and QA.md before QA. Resolve missing or conflicting instructions before proceeding.

## 3. Establish scope and resolve every repository

Write the current outcome, scope boundary, flow with reason and acceptance check in ASSIGNMENT.md. Mark one active step in TODO.md before source investigation. On takeover inspect the inherited diff before deciding what remains. Start Scope with Quick, Bounded, Feature or Epic followed by a comma. Choose the lowest applicable flow provisionally. Confirm it after resolving Order. Quick fixes need a focused check without additional planning or QA roles.

Before the first source edit, leave enough evidence for a successor to take over immediately. An interruption can happen immediately after a single edit. Work in this order even for a one-line fix. Reading placeholder notes does not count as writing them.

1. Choose an entry symbol from the request. Inspect callers, dependencies and relevant tests in the checkout. Record any gaps.
2. Declare one `Path: <repo> <relative-file>` per affected file in ASSIGNMENT.md. In MEMORY.md write Evidence with the observed dependency or risk, then Next with the exact check to run. Update the estimate as you learn.
3. Call agent_workflow (OpenCode `agentspaces_agent_workflow`). Use task order-read for relevant evidence gaps. Skip routine drafting for Quick and Bounded. Follow ORDER-LIFECYCLE.md for each affected checkout, including Quick. Only the assigned writer drafts. Use the embedded prompt. Leave full task order-check audits for explicit audit requests. Never self-approve.
4. If review is needed, request it once. A pending response ends this branch of work. Use report_expected_version from that response if reporting blocked. Keep the approval ID in the blocked TODO step and stop dependent work. Do not poll, resubmit or change the draft while it is under review. Refresh agent_workflow on owner response or resume. Use the returned activity_version for the next report.
5. Quick and Bounded work applies matching approved rules. Missing Order coverage alone does not require drafting, approval or a pause. Resolve conflicts, stale matching rules and pending decisions before dependent work. Feature and Epic require order_ready. Use task order-for on planned paths and the final diff. Apply all matching layers. Keep revision, rule IDs and checks in evidence. Reconcile changed_paths before handoff. Skip Order for repo-free discovery.

## 4. Maintain the handoff while working

Use templates_path for shared document templates. Copy only those required by the selected flow. Read raw Markdown at the returned paths. Follow the embedded writing prompts in comments. Preserve them and replace placeholder values. Before handoff, use the review question in each prompt to correct gaps in place.

Maintain the three files yourself as work happens. Bernard does not track whether you updated them.

- When the goal, boundary or affected files change, revise ASSIGNMENT.md before continuing.
- When you start, finish or block a step, update its status in TODO.md. Give the reason for a blocker. Mark work done only after verification.
- After a decision or check, record the result and any remaining risk in MEMORY.md. Include what you ran or observed in Evidence and the next concrete action in Next. Say what remains untested.

Before pausing, delegating or finishing, reread all three against the actual work and correct gaps. On resume or after compaction, reconcile them with the checkout before editing. Leave accurate entries alone.

Report meaningful changes through Bernard. Review feedback on each report. Before completion use `agentspaces agent check <id>` when supported, resolve real gaps and report remaining blockers honestly. Never mark pending work done to satisfy a check.
