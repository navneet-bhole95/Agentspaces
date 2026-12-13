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

Contract for one user-visible flow. Rules live here; implementation details are linked.

## Actors

- <Actor> — <goal and permission boundary>

## Entry points

- `<path:line>` — <what starts the flow>

## Happy path

1. <User action or trigger>
2. <System response and state change>
3. <Observable result>

## Failure and recovery

- <Failure> — <what the user sees, what state survives, and the link to evidence>

## Rules and invariants

- <Rule> — <scope, reason, and the check that enforces it>

## Out of scope

- <Excluded behavior and the owning document, or "None">
