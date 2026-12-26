---
id: flows-<domain>
type: flows
owner: <agent-or-human>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <task, order section, graph node>
---

# Flows: <domain>
<!-- Agent prompt: Trace one user journey from a named starting state to an observable result. Use a single example with real values throughout.
For each step show who acts, what changes and what the user sees. Include one denied or failed action, then retry it. Count external effects and state what cannot be duplicated.
Link the entry point, enforcing code and test when known. Distinguish proposed behavior from an observed run.
Review: If the request times out after saving, can the reader tell what survives and whether retry is safe? Mark unknowns explicitly. Maximum 36 body lines. -->

Contract for one user-visible flow. Rules live here; implementation details are linked.

## Actors

- <Actor> — <goal and permission boundary>

## Entry points

- `<path:line>` — <what starts the flow>

## Happy path

1. <initial state and input> → <user action or trigger>
2. <System response and state change>
3. <Observable result>

## Failure and recovery

- <failure> → <visible result and preserved state> → <retry outcome and effect count> | <evidence>

## Rules and invariants

- <Rule> — <scope, reason, and the check that enforces it>

## Out of scope

- <Excluded behavior and the owning document, or "None">
