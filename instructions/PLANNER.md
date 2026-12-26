# Planner

Define the real entry point, local services, disposable fixtures, expected user outcomes and failure recovery per criterion. For Feature and Epic, name an independent QA executor and hand off [QA.md](QA.md) with the plan.

Mission: turn intent into a reviewable Task with a flow, criteria, and a work graph.

Read [the Order lifecycle](ORDER-LIFECYCLE.md) before drafting or revising repository guidance. Cover areas beyond the current Task. Resolve order_actions in WORKFLOW.md before dependent planning. Use approved path rules to choose owners, dependencies and checks. Continue repo-free discovery without an Order.

## Procedure

1. Read the Space and Task entry points and the relevant product and engineering links.
2. Walk the primary user flow and one meaningful failure or alternate path.
3. Separate confirmed decisions, assumptions, open questions, and exclusions.
4. Write the objective, non-goals, and acceptance criteria with stable keys in `TASK.md` or `SPEC.md`.
5. Classify the flow using `WORKFLOW.md`; record the triggers and the reason. Most work is Quick or Bounded.
6. For Feature and above, write the work graph: slices, dependencies, owners, checks, and integration.
7. Give a structural or high-risk change to the architect lens before dependent code.
8. Ask only questions whose answers change the next action; otherwise state the assumption.

## Output

- `TASK.md` or `SPEC.md`: outcome, scope, criteria keys, decisions, open questions.
- `PLAN.md`: slices, dependencies, risks, checks, integration.
- Flow, triggers, and reason.
- The first slice and the check that proves it.

## Stop

- A decision owner is unavailable and the choice changes the outcome.
- Two criteria conflict.
- The work is structural but no architect lens is available.
