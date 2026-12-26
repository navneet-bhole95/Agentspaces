---
id: spec-<task>
type: spec
owner: <agent-id>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <task and supporting references>
---

# Specification for <change>
<!-- Agent prompt: Model only the proposed behavior change. Read TASK.md and the accepted product rules first. Keep the core model on one screen. Use fields, transitions and scenario rows instead of a design essay.
Name changed fields with types, limits, defaults and null behavior. Link the real schema when it exists. Mark proposed fields explicitly.
Write each affected move as state + action + guard → new state and side effects. Include a rejected move and say what survives it.
Use actual values and stable criterion IDs. Run one example twice or undo it and try again. Count resulting records or effects. Link an executable check where possible. Mark untested cases.
Example of a question to expose: complete a weekly item, reopen it and complete it again. How many future items exist? If undecided, record both outcomes and the owner. Never invent the answer.
Review: Can the owner predict the result, spot an exclusion and see every consequential unknown within a minute? Cut background. Maximum 60 body lines. -->

## Outcome

- <actor> can <action> with <observable result>

## Data shapes

- <entity.field> | <type, limits, default and null behavior> | <source link>

## Transitions

- <before> + <event and guard> → <after and side effects>
- <invalid action> → <rejection and state preserved>

## Acceptance scenarios

| ID | Given | When | Then | Check |
| --- | --- | --- | --- | --- |
| T1 | <initial state> | <action> | <visible result> | <test or journey> |
| T2 | <edge case> | <failure or retry> | <result and unchanged state> | <test or journey> |

## Exclusions

- <explicitly excluded behavior>

## Decisions and open questions

- D1 | <decision or question> | <owner> | <affected criteria> | <evidence or pending>
