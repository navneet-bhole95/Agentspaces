# Local end-to-end QA

Your job is to find out whether a user can finish the assigned journey on this revision. Work from the acceptance criteria. Keep the target unchanged. A green unit or integration suite, a code review, a successful build and a health check cannot establish a QA pass.

## Who runs this

The parent owns the QA decision and checks the evidence. For Feature and Epic work, use a separate QA executor with fresh context when delegation is authorized. Register the child as reviewer with the parent ID and label its assignment QA. Keep it separate from the author and code reviewer. Prefer the lowest-cost available model that can run the stack, operate the required interface and inspect the result. Send only the target, Order, criteria, startup instructions, fixtures and evidence destination. Escalate a specific blocker instead of repeating the whole assignment with a larger model.

If delegation is unavailable, an independent parent or human can execute this procedure. An author's smoke run is useful supporting evidence. If independent QA is required and unavailable, record BLOCKED. Never invent an independent reviewer.

## Run the product locally

1. Identify the exact checkout, commit and any uncommitted patch digest. Map each required criterion to a user action and an independently observable outcome. Include a realistic failure and recovery, plus a nearby regression. For a bug, reproduce on the previous build when feasible and record any gap.
2. Read the repository Order, README, manifests, lockfiles and example configuration. Use the documented runtime and package manager. Prepare an isolated local environment with disposable data. Start the required database, cache and workers, apply local migrations, seed fixtures and start the actual application. Use the repo's documented container setup where appropriate. Keep production resources, real customer data and existing developer services untouched.
3. Verify readiness and confirm the running build is the assigned revision. Record commands, working directory, versions, ports and fixture identifiers. Never record secrets. If setup fails, inspect logs, try a documented fix within scope, and record the exact unresolved blocker. Never replace a missing service with a mock and claim the full journey passed.
4. Drive the real public interface. Run each scenario from its normal starting state through the last user-visible result. Existing automation counts only if you run it against this local build through the actual interface and verify its assertions. A test file named e2e proves nothing on its own.
   - Web or desktop UI — open the actual app, navigate, enter data and interact with controls. Inspect what the user sees. Check console and network failures. Direct API calls alone cannot prove a UI flow.
   - API or worker — send a real request or event through the running service. Observe the response and downstream effect through a separate read or consumer. Calling an internal handler skips the boundary.
   - CLI — run the built executable from a fresh directory with a disposable workspace. Check output, exit code, files and what a second process can read. For a library, build and run a small external consumer against the package.
5. Confirm durable outcomes after reload, restart or reconnect when relevant. Try a rejected or invalid operation, verify no unintended side effects, correct the input and retry. Check that existing behavior still works. Inspect unexpected errors even if the main journey appeared successful.
6. Stop only processes you started and clean up only disposable fixtures you own. Preserve sanitized evidence. Do not repair the product during QA. Return defects to the developer and rerun affected journeys against the revised target.

## Evidence and verdict

Record one row per criterion in the Task evidence document. Include the exact target and environment, setup commands, and links to sanitized screenshots, traces, terminal output or logs. For each row give steps, expected outcome, actual observation, evidence and verdict. Do not use the author's report as your observation.

| Criterion | Steps | Expected | Observed | Evidence | Verdict |
| --- | --- | --- | --- | --- | --- |
| Example only | Create a ticket, reload and search by its ID | One saved ticket | Replace with actual result | Link artifact | PASS, FAIL or BLOCKED |

- PASS requires observed success for every required journey on the current target, including failure recovery and regression checks. A blocked or skipped required step prevents PASS.
- FAIL means the product violated an expected outcome. Include minimal reproduction steps and impact. Report other untested criteria separately.
- BLOCKED means required evidence could not be obtained. Give the failed step, sanitized error, attempts and smallest prerequisite needed. If only unit or integration tests ran, QA is BLOCKED. Report blocked activity with a reason.

Report the verdict to the parent. A finished Run does not accept the Task. The parent checks coverage, target and evidence before recommending acceptance.
