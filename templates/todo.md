---
id: todo-<task>-<agent>
type: todo
owner: <agent-id>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <assignment, verification evidence>
---

# TODO: <task>

One slice at a time. The next action is the only line that may be new work.

## Current slice

- [ ] <Step, in order, with its exact file or command target>

## Dependencies and touch limits

- Depends on: <task, decision, or "None">
- Must not touch: <path or subsystem>

## State

| Step | State | Note |
| --- | --- | --- |
| <step> | <pending | in progress | done | blocked> | <one line> |

## Verification

- `<command>` — <what a pass proves>

## Next action

- <The single next action, or "None — ready for review">
- Blocker: <reason and owner, or "None">
