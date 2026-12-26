# Product: <subject>
<!-- Agent prompt: Show what a user can rely on today. Start from accepted decisions and verified behavior. Keep proposals in the Task and flag discrepancies instead of quietly adopting them.
Use fields with types, limits and defaults. List allowed transitions with guards, side effects and observable results. Show an invalid action and what remains unchanged.
Give one concrete success and one retry or undo using the same values. Link the source type and checks where available. List explicit exclusions.
Review: Could the reader predict the final state and number of side effects without opening the code? Aim for one screen per subject. Link details instead of repeating them. -->

**Status:** Proposed | Agreed

## Data shapes

- <entity.field> | <allowed values and limits> | <source of truth>

## State transitions

- <actor> | <current state> + <action and guard> → <next state and side effects>

## Scenarios

| ID | Input and initial state | Action | Observable outcome | Test or evidence |
| --- | --- | --- | --- | --- |
| T1 | <valid case> | <action> | <result> | <link> |
| T2 | <invalid or repeated action> | <retry or undo> | <error and preserved state> | <link> |

## Exclusions

- <unsupported behavior or explicitly deferred decision>

## Related decisions

- <decision ID and revision> | <affected scenario IDs> | <source Task>
