---
id: plan-<task>
type: plan
owner: <agent-id>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <task and supporting references>
---

# Plan for <change>
<!-- Agent prompt: Show the implementer how to ship each criterion without two writers changing the same state. Read the spec, existing entry points and applicable Order rules before planning.
Map each change to a path, owner and allowed dependency. Name what will be reused and what must remain untouched. Draw one path from input through persistence to visible output.
Give each slice a criterion ID, predecessors, one writer and a check with a concrete expected result. If two slices write the same file, sequence them or assign a single writer.
Trace the first likely failure through detection and recovery. Give the QA executor the start command, fixture, action and expected observation. Include an Epic rollback trigger.
Review: Walk the slices in dependency order. Does every criterion have a check? Could any two writers collide? Flag missing decisions. Keep within 60 body lines. -->

## Boundaries

- <repository and Order revision> | <paths and rule IDs> | <existing owner or entry point> | <forbidden change>
- Request path: <entry point> → <state owner> → <observable result>

## Slices

| ID | Criteria | Depends on | Writer | Paths and change | Check and expected result |
| --- | --- | --- | --- | --- | --- |
| S1 | T1 | none | <owner> | <paths and action> | <command or journey → result> |

## Risks and recovery

- <failure> → <detection> → <recovery and owner>

## Integration and QA

- <integration order and target> | <startup and fixtures> | <independent executor> | <success and failure journeys>

## Rollout and rollback

- <release check and rollback trigger → recovery steps, or reason not applicable>
