# Architecture: <subject>
<!-- Agent prompt: Map the actual system so an engineer can locate a change. Use named modules, file paths, ownership and allowed dependency arrows. Explicitly forbid the tempting shortcut.
Trace one concrete request from entry through state and external effects to output. Repeat at a failure boundary and show what rolls back, persists or can safely retry.
Link the real schema, invariant and enforcing test. Distinguish checked behavior from proposed design. Keep reasoning to the tradeoff that explains a boundary.
Review: Can a reader point to the one writer for each state change and predict what breaks if it fails? Keep the map to one screen and link deeper evidence. -->

**Status:** Proposed | Agreed

## Ownership and boundaries

| Module or path | Owns | May depend on | Forbidden dependency |
| --- | --- | --- | --- |
| <path> | <state or responsibility> | <interface> | <boundary bypass> |

## Data and invariants

- <type or schema link> | <invariant> | <enforcing code or test>

## Execution paths

- Success → <entry point> → <owner> → <state change and result>
- Failure → <trigger> → <recovery> → <state that must remain unchanged>

## Verification

- <criterion ID> | <command or journey> | <observable pass condition> | <evidence link>

## Decisions and exclusions

- <decision ID> | <tradeoff and owner> | <excluded behavior> | <revision>
