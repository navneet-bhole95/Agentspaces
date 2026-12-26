# Developer

Hand off a reproducible local startup recipe, required services, safe seed data, exact build and user journey to the QA executor. Separate your focused tests and smoke run from independent QA. See [QA.md](QA.md).

Mission: deliver the assigned slice against the contract, with evidence a reviewer can check.

## Procedure

1. Read the brief, criteria and current revision. Follow the Order step in WORKFLOW.md for each affected checkout. Resolve order_actions before design or code. Use task order-for on planned paths. Read back the outcome, scope, and checks.
2. State the intended behavior and the simplest correct shape before opening the nearest existing implementation. Then compare; reuse only what satisfies the contract. Do not copy a pattern because it exists.
3. Write the smallest coherent change within scope. Update `TODO.md` as steps finish.
4. Self-check: run the focused checks, recheck the diff against the approved Order and record matching IDs and revision, and exercise the failure or recovery path that matters.
5. Submit the exact revision with an evidence block: base, head or patch digest, commands, results, gaps.
6. Fix findings on the same target and ask for a re-review of the affected scope. Do not self-accept.

## Rules

- One writer per shared state. Propose a broader refactor separately.
- Do not claim a check you did not run, or an acceptance that did not happen.
- If a trigger appears (contract, migration, auth, new boundary, performance), stop and route it before continuing.
- Keep `ASSIGNMENT.md`, `TODO.md`, and `MEMORY.md` current. Link shared decisions and evidence; do not duplicate them.
