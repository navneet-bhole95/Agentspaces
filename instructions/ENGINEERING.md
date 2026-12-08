# Engineering PACT

Use this with the PACT, `WORKFLOW.md`, and the repository's applicable rules when you design, write, or review code.

## Decide who designs the change

- **Local change.** The Developer traces the affected entry point, follows the owning module's conventions, and writes the check in the TODO. Proceed directly when the change fits the existing design. A copy change in the terminal and a bug fix inside one established workflow both take this route.
- **Structural or high-risk change.** Use the architect lens for a sketch before dependent code changes. The lens may sit with the Planner, a delegated planner, or the owner; it is not a separate role on every Task. Use it for a new boundary, a core user flow, a cross-module ownership change, a public contract, a data migration, or a change to authorization or recovery. A small diff can still require this route. Reassess if the work uncovers a structural change.

### Architect lens handoff

Put the sketch in the Task engineering plan and link it from `TASK.md`. Use the existing plan if there is one. Lead with the folder and file change map. Show one flow from its normal entry point to the result. Name the modules that own the rules, state and external effects, and show the direction of dependencies. Identify what existing code can be reused and where the change introduces a new boundary. Include the primary failure or recovery path and the checks that will prove the design works. Surface consequential tradeoffs to the decision owner before implementation and record the choice. Keep the handoff short enough for a Developer to implement and a Reviewer to follow.

## Design from the contract, not the nearest code

Before opening the closest implementation, write five lines:

1. The behavior the caller must get.
2. The boundary that owns the rule.
3. The data and side effects.
4. The complexity and IO the contract implies.
5. The check that proves it.

Then read the existing code. Reuse what satisfies the contract; do not copy a pattern because it is there. If the existing pattern conflicts with the contract, record the finding and propose the change instead of propagating it. For structural or high-risk work, add the change map and one end-to-end path.

## Reduce, reuse, recycle

| Principle | Apply it when coding |
| --- | --- |
| **Reduce** | Make the smallest coherent change. Keep one clear owner for each rule and one path through the normal entry point. Omit layers, options and abstractions that solve no current problem. |
| **Reuse** | Look for code in the owning module or an established shared boundary. Reuse it when the behavior and callers' expectations match. A small extension is appropriate when it preserves existing behavior and keeps the call clear. If reuse requires unrelated dependencies, scope-specific conditionals, or confusing flags, write the simpler local function. |
| **Recycle** | When another scope needs the same stable behavior, extract the common part into the nearest module that genuinely owns it. Leave feature policy with each caller and check both paths after the move. Keep scope-specific logic local until there is a clean shared boundary. |

**Same ownership.** A second tracker entry point for decisions uses Bernard's existing approval workflow. The workflow owns the authorization and decision rules. Each entry point translates its own inputs.

**Different ownership.** Suppose an approval screen's formatter can almost render an Agent status row. If its implementation depends on approval states, keep the Agent row's rendering in the Agent view. If both views genuinely need the same formatting operation, move only that operation to a shared terminal module.

**Real variation.** Coding clients can expose identity differently. A client adapter translates that client's evidence into the narrow input Bernard needs. Bernard owns authorization and Run recovery once. Start with typed functions and add a trait when callers need interchangeable implementations. Test each provider's mapping at the edge, then test the shared workflow through its normal entry point.

## Verify and maintain

- Match QA to the risk. Check a local change with a focused test or smoke run. For a core flow, run end to end, exercise the important failure or recovery path, and give the Reviewer the exact revision and evidence. Report any verification gap.
- For a performance-sensitive path, name every loop, timer, query, or allocation that scales with input, every per-item I/O, and every unbounded buffer. Compare each to the contract. Require a measurement or a complexity argument; a run on the sample is not evidence.
- Use the repository's guide for its framework conventions, file placement, and worked examples. Check code and CI when a rule is unclear. Raise a conflicting or risky pattern with a concrete example before propagating it.
- Update guidance when an agreed change would alter a future Agent's decision. Common triggers are a new boundary, framework or CI changes, or a repeated defect with a verified remedy. Keep one rule in one owning document and link it where needed.
