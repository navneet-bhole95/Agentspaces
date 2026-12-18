---
id: order-<repository>
type: order
format: layered-v2
owner: <reviewer>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: order-evidence.sqlite3
---

# Order

Use a path from the repository root. A single dot covers the whole repository. End directory targets with a slash. Repeat the five-line block per rule. Keep only rules you can support from the target. See ORDER-LIFECYCLE.md for allowed units.

## Language

- L1 | <language> | <line, expression, statement, type or function> | <target>
  Require: <local syntax, type, return or error-handling decision>
  Avoid: <the concrete alternative that obscures intent or fails>
  Evidence: <path:start-end@blob>
  Check: <lint, compile or small test and expected result>

## Framework

- F1 | <framework or library> | <function, hook, component, file or folder> | <target>
  Require: <framework API, lifecycle or placement convention>
  Avoid: <framework-specific misuse>
  Evidence: <path:start-end@blob>
  Check: <exercise the integration and state the observed behavior required>

## Repository

- R1 | <owner or product flow> | <file, folder, module, dependency, flow or architecture> | <target>
  Require: <owner, existing entry point and allowed dependency direction>
  Avoid: <specific boundary bypass or second implementation>
  Evidence: <path:start-end@blob>
  Check: <boundary test or user journey and expected result>

## Observations

- <Evidence gaps and unresolved decisions for the owner>
