---
id: order-<repo-key>
type: order
owner: <agent-or-human>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <canonical paths or "none">
---

# The Order: <repo-key>

Approved revision: <sha>. Rules only; link the evidence instead of repeating it.

## Stack and versions

- Runtime and version: <name, exact version, source file:line>
- Package manager and manifest: <command, path>
- Test, typecheck and lint: <exact commands>
- Toolchain pins: <file:line>

## Folder map

- `<path>` — <what lives here; link the owning guide>
- `<path>` — <what lives here; link the owning guide>

## Naming

- <Rule, its scope, and one real example from `path:line`>

## Patterns to prefer

- <Rule. Example: `path:line`. Verify with `<command>`.>

## Patterns to avoid

- <Anti-pattern and the preferred replacement. Source: `path:line`.>

## Verify commands

- `<command>` — <what a pass proves; link the check>

## Domain index

- <Domain> — <entry point `path:line`, owning flow, linked document>

## Sharp edges

- <Trap, consequence, and the check that catches it; link the evidence>

## Open questions

- <Question, owner, date opened, and the linked decision or "unresolved">

## Observations

- <YYYY-MM-DD: observed fact, and the revision it was seen at>
