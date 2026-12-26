---
id: findings-<task>-<revision>
type: findings
owner: <agent-id>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <task, evidence, target revision>
---

# Findings: <task>
<!-- Agent prompt: Help a developer reproduce and close a defect. Bind findings to the exact reviewed revision and criterion. Sort by user impact. Use one short line per issue with a stable ID.
Give the smallest trigger, expected → actual result, consequence, location, evidence link and a recheck that fails before the fix. Separate unanswered questions from reproduced defects.
If no defect was reproduced, name what you tested and what remains unverified. Never invent an issue to fill the form.
Review: Could another person reproduce this on the named revision and tell when it is fixed? Maximum 36 body lines. -->

Stable IDs. One line per finding; the detail lives in the linked evidence.

## Target revision

- Revision: <sha>
- Acceptance keys: <T1, T2>

## Findings

- **F-001** (<high | medium | low>) `<path:line>` — <criterion> | <trigger> | <expected → actual> | <impact>. Evidence: `<command or link>`. Fix: <change>. Status: <open | fixed | waived>.

## Recheck

- <Flow, node, or check affected by the fixes, and what must be re-verified>
