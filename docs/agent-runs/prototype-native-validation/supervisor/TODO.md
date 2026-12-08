# Supervisor — TODO

- [x] Preserve user steering and direct source context in shared handoff and role assignments.
- [x] Delegate implementation and E2E to Luna; establish ownership and build/test freeze coordination.
- [x] Review focused Rust changes and inspect actual native task screenshot.
- [x] Verify actual Codex file-read and write-denial evidence, cancellation and native reopen.
- [x] Inspect runtime screenshots and validation report; accept only the tested Linux read-only slice.
- [ ] Verify no credentials or fixture databases are staged.
- [ ] Commit/push only prototype branch; retain clear proposal status for unapproved UI models/map.
- [ ] Obtain user review of complete10-destination screen map, then model remaining IDE screens before implementation approval.

## Windows continuation — 2026-10-31
- [x] Clone full repository and check requested branch; read shared handoff and supervisor records first.
- [x] Locate cloud chat transfer-patch reference; search likely local download directories.
- [ ] Obtain, inspect, and apply cloud transfer patch without overwriting local changes.
- [ ] Read all project documentation and consolidate canonical docs under docs/ with repaired references.
- [ ] Record architecture review: responsibilities, implemented boundaries, historical contradictions, current messaging contract.
- [ ] Set up native Windows toolchain and run baseline frontend/Rust checks.
- [ ] Review Luna Control Plane/MCP implementation: scoped identity, parent-child authorization, polling, stop/revocation, explicit result submission, separate revision-bound parent QA.
- [ ] Test multiple native sessions, running-recipient delivery, cancellation, restart, authorization and stale revisions.
- [ ] Run actual Windows app; capture and inspect screenshots. Keep unsupported/auth-blocked outcomes explicit.
- [ ] Independently inspect diffs, test logs, sensitive staging and final operational records.

- [x] Canonical documentation relocated under docs/; root independently checked relative link targets.
- [x] Architecture review completed and corrected under supervisor review in docs/ARCHITECTURE_REVIEW.md; implementation claims remain evidence-bound.

- [x] Windows prerequisites installed; frontend check/build and Cargo fetch verified.
- [x] Implemented simple in-crate Control Plane/MCP/runtime slice with minimal native controls.
- [x] Root independently ran all 21 Windows Rust tests successfully; final post-format suite also passes per implementation/E2E. Root fmtcheck and diffcheck pass.
- [x] Actual Windows Codex no-tool provider probe succeeded; evidence artifacts/windows-provider-probe.json.
- [x] Windows optimized executable compiled; final embed/frozen-source build is E2E-owned.
- [ ] Independently accept actual native UI/MCP/stop/reopen evidence and inspect final screenshots.

## Session workspace redesign
- [x] Record selected layout, file map, and acceptance criteria in docs/SESSION_WORKSPACE_PLAN.md.
- [x] Implement the workspace and review task/session behavior. Terra reviewed the final fixes and Bun type checking passed.
- [ ] Verify the Windows build and record native screenshots and observed behavior.


## Product hierarchy correction
- [x] Define Space → Task → Agent journey and Task-owned repositories.
- [x] Implement Space task list, Task workspace, and repository attachment for existing Tasks.
- [x] Record Windows release startup, 24 Rust tests, and the browser fixture journey. Native click-through remains open.

## Terminal engineering handoff

- [x] Finalize `docs/CLI_PRODUCT_SPEC.md` with the user-approved read-back behavior.
- [x] Review the terminal implementation plan and its proposed source layout.
- [x] Review the PACT, role instructions and workspace templates against the approved spec.
- [x] Align the terminal design with native-client registration, tracker approvals and Agent-authored docs.
- [ ] Verify direct MCP registration and transcript coverage for one native client and its subagent.
- [x] Implement and verify the local tracking slice against the updated terminal plan.

## Terminal tracker build · 2026-12-06

- [x] Divide the work among Bernard, MCP and terminal agents. Integrate their source, run the combined Windows suite and check that each surface uses the same Bernard operations.
- [x] Verify registration retries, interrupted scaffolding, same-Task child links, versioned activity and a v1-to-v2 migration preserving existing Runs.
- [x] Verify an MCP approval request through a local decision and requester read-back. Check that conflicting decisions and foreign Run reads fail.
- [x] Run the Codex CLI in a disposable Windows MXC fixture. Verify the project instruction leads to an actual PACT read and a real MCP registration.
- [x] Drive the tracker through Windows ConPTY. Confirm Esc preserves a pending approval, Y records the chosen decision, and Q exits.
- [x] Verify the parent Codex Run authors all three documents using its ordinary workspace permissions.
- [ ] Prove native child registration and native approval read-back. The live delegation smoke reached the provider usage limit after parent registration and file authorship.
- [ ] Implement repository attachment and worktrees, then exact-diff results, reviews and Task acceptance.
- [ ] Verify provider-backed transcript capture and run the native workflow on the other supported client and OS combinations.

## Terminal design verification

- [x] Assign Terra the implementation and running-app screenshots. Assign Luna an independent comparison and interaction test.
- [x] Compare the revised overview and approval detail with the design. Inspect live Windows ConPTY output at 60×20, 80×24, 100×30 and 120×40 and retain overview and approval captures.
- [x] Verify keyboard navigation, cancellation and durable approval decisions against the running Windows executable. Verify that periodic refresh preserves parent-before-child ordering.
- [x] Exercise OpenCode parent registration, three Agent-authored files, tracked approval read-back, and native child registration with its own three files.
- [x] Document the tested project-local OpenCode configuration and the discrepancy between runtime tools and the MCP list command.

## FeatureBench pilot

- [x] Select a benign FeatureBench Lite task before model execution. Use the Seaborn bootstrap-resampling task at the dataset's specified base commit.
- [x] Check Windows environment prerequisites and prepare a disposable Python environment for a native pilot.
- [x] Qualify the native verifier with the benchmark's held-out tests and run the OpenCode baseline. The pristine reference passes all 13 feature tests. Baseline A passes 11 of 13 with no additional regressions.
- [x] Grade B and C coding outputs. Both pass 11 of 13 and match the reference regression suite. C verifies PACT read, registration, Agent-authored notes and completion reporting during the task.
- [ ] Compare native reviewer and AgentSpaces workflows under the same model, task, environment and budget. Record environment deviations and validation evidence.
- [ ] Complete the independent reviewer in both B and C once the OpenCode quota allows it. Free usage limits prevented both reviewers from running in this pilot.
- [ ] Agree on the separate clarification trial before changing the PACT or scoring semantic ambiguity.

## Codex GPT-6 Luna rerun

- [x] Verify the installed Codex CLI runs `gpt-6-luna` under the ChatGPT subscription login.
- [x] Verify Windows MXC can allow reads from the coding directory while denying reads from a separate evaluator directory. Confirm the rule through an actual Codex tool call.
- [x] Run the Codex GPT-6 Luna pilot and grade both reviewed candidates. Both scored 10/13 feature tests, with 382 regression passes and 5 expected failures. The solo arm ended without a candidate.
- [ ] Before the next comparison, put a pinned Python runtime in an allowed path and preflight it inside every coder and reviewer sandbox. Preserve evaluator deny-read rules and verify the review-and-fix workflow.

## Antigravity staged-task pilot

- [x] Install Docker Desktop and verify its Linux engine.
- [x] Compare the same Antigravity coder model and public ticket-export tests with and without AgentSpaces. Both native reviewers ran the tests; the AgentSpaces reviewer registered as the coder's child.
- [ ] Test an in-scope finding through coder fix, re-review and parent QA. The pilot reviewers found no in-scope defect, so this path did not run.
- [ ] Run a CooperBench task with matched teams to test parallel development and coordination.
- [x] Run an exploratory CooperBench Click task with two Antigravity teams and the original public tests. Both manually integrated results passed 164 tests, with 11 skips. The AgentSpaces arm used the historical native MCP bridge and harness-seeded assignments.
- [ ] Repeat with the current Bernard CLI, verified evaluator isolation and agent-driven patch integration. Docker built the task image but hung starting its container.
