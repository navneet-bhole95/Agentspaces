---
id: task-<space>-<task>
type: task
owner: <agent-or-human>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <assignment, flows, evidence>
---

# <Task name>
<!-- Agent prompt: Give the owner a decision they can check in a minute. Lead with the requested change as before → after. State what stays unchanged.
Choose the lightest flow and name the fact that justifies it. Give each criterion a stable ID, concrete input, expected output and a check capable of failing. Include an edge case when behavior changes.
Keep quick fixes here. Link a larger spec or plan once. Label guesses as assumptions and assign unresolved choices to a person.
Review: Could two implementations satisfy these words but disagree on a visible result? Add a distinguishing example or flag the decision before proceeding. Maximum 50 body lines. -->

## Flow

- Flow: <Quick | Bounded | Feature | Epic>
- Triggers: <contract | migration | auth | new boundary | performance | ambiguity | irreversible | multiple writers | no automated check | none>
- Why: <one line>

## Objective

<actor and action> — <current result> → <requested result>

## Scope

- In scope: <specific work>
- Out of scope: <explicit exclusion>

## Acceptance criteria

| Key | Criterion | Check |
| --- | --- | --- |
| T1 | <input and action → observable result> | <command or evidence> |

## Repositories and guide

- <Repository name and purpose, or “None — discovery Task”> — <path> — Order: <action or approved revision> — <shared Order link or pending>

## Context and plan

- Product flow: <link or "Not needed">
- Engineering plan or change map: <link or "Not needed">
- Open questions and assumptions: <key, owner, or "None known">

## Review target

- Latest submission: <id or revision, or "None">
- Review: <pending | accepted | changes requested | blocked>
- Evidence: <link>

## Agents and results

- <Agent id> — <role> — <submission or review link>
