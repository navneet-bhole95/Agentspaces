---
id: spec-order-reuse
type: spec
owner: AgentSpaces
created: 2026-12-22
revision: 1
status: draft
links: ../benchmarks/order_workflow.py, ../src/bernard/order/fingerprints.rs
---

# When can we reuse an approved Order?

## Outcome

A developer can add a helper without asking the owner to approve unchanged rules again.

## Data shapes

- Citation = repository path + first and last line + original Git blob ID
- Read receipt = path + blob ID + lines Bernard returned to the agent
- Range hash = SHA-256 of those lines joined with LF, including spaces

## Transitions

- Approved + same blob → reuse the recorded evidence.
- Approved + changed blob → compare the cited lines, following an unchanged block through the Git diff if its position shifted.
- Exact match → reuse the rule. Missing or changed evidence → request review and withhold the rule.
- A cited hash without a recorded read → reject it, even if Git confirms the hash.

## Acceptance scenarios

| ID | Starting point | Change | Expected result |
| --- | --- | --- | --- |
| T1 | Billing lines 1–5 | Append a helper below line 5 | Order unchanged, no new read receipt |
| T2 | Same lines | Insert one header line above | Verify lines 2–6, preserve the original citation |
| T3 | Billing returns 12 for input 12 | Commit a change that returns 13 | Request review in this checkout. The original checkout still passes. |

[Run these cases](../benchmarks/order_workflow.md) · [See the range checks](../src/bernard/order/fingerprints.rs)

## Exclusions

- Uncommitted edits are outside the comparison. A matching hash cannot prove the rule is sound.

## Decisions and open questions

- D1 · Open for the owner · T3 · Should Bernard reject completion when the Order needs review? The current benchmark shows that it accepts completion.
