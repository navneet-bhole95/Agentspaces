---
id: evidence-<task>-<revision>-<n>
type: evidence
owner: <agent-id>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <task or finding>
---

# Evidence: <check name>

One check, one record. Command and result are copied exactly; interpretation stays out.

## Command

- `<exact command, including arguments and working directory>`

## Environment

- Revision: <sha>
- OS and runtime: <name and version>
- Inputs: <fixture, data, or "None">

## Result

```text
<paste the relevant output; keep the pass or fail line>
```

## Gap

- <For QA include the user steps, expected and observed outcome, artifact and PASS, FAIL or BLOCKED. Identify any untested steps.>

## Digest

- SHA-256: <digest of the output file or "not applicable">
