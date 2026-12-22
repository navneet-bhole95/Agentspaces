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
<!-- Agent prompt: Let another person repeat one check on the exact revision. Start with the criterion, fixture and expected observable result before giving the actual result.
Give the working directory and command or exact user actions. Use real values. For QA exercise the running product. If setup failed, record BLOCKED and the missing prerequisite.
Quote only the decisive output. Link a safe artifact or test. Redact credentials and personal data. Keep untested paths explicit.
Review: Would the recorded observation distinguish a working result from a broken one? A passing suite alone cannot prove a user journey. Maximum 24 body lines. -->

## Command

- `<exact command, including arguments and working directory>`

## Environment

- Revision: <sha>
- OS and runtime: <name and version>
- Inputs: <fixture, data, or "None">

## Result

```text
Expected: <criterion and expected observation>
Observed: <decisive output or actual observation>
Verdict: <PASS | FAIL | BLOCKED>
```

## Gap

- <For QA include the user steps, expected and observed outcome, artifact and PASS, FAIL or BLOCKED. Identify any untested steps.>

## Digest

- SHA-256: <digest of the output file or "not applicable">
