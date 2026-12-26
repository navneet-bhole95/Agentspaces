---
id: amendment-<space>-<repo-key>
type: amendment
owner: <agent-or-human>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <canonical order link>
---

# Amendment: <space> against <repo-key>@<sha>
<!-- Agent prompt: Make a narrow exception reviewable. Link the upstream Order revision and affected rule ID. Show one path where the current rule fails and a nearby path where it must still apply.
Write the existing outcome → proposed outcome, the reason, a check for both paths and the expiry condition. Keep unrelated sections empty or mark none. Do not edit the canonical Order.
Review: Could the owner reject or revoke this exception without guessing which files change? Record the decision owner and actual status. Maximum 36 body lines. -->

Local exceptions only. Canonical text is linked, never copied.

## Scope

- Space: <space-id>
- Repository: <repo-key>
- Canonical revision: <sha>

## Additions

- `<rule-id>` — <rule that does not exist in the canonical Order>

## Overrides

- `<rule-id>` — <new rule; link the canonical text instead of quoting it>

## Removals

- `<rule-id>` — <why the canonical rule does not apply to this space>

## Reason and owner

- Owner: <agent id or human>
- Reason: <affected path, failure → proposed behavior, decision link>
- Check: <affected path → new result, adjacent path → unchanged result>
- Expires: <revision or date, or "on promotion">

## Promotion

- Status: <proposed | approved | rejected>
- Target canonical revision: <sha or "none">
