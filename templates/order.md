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
<!-- Agent prompt: Maintain the smallest set of decisions that changes how the next engineer builds or reviews code. Default to no change. Only the assigned writer edits a draft. Preserve metadata and approved text. Read ORDER-LIFECYCLE.md.
Start with the Task and graph impact estimate. Inspect the likely entry points, owners, callers and tests. Revisit the actual diff before handoff. Use task order-for on relevant paths, with the draft flag for proposals.
Run agentspaces task order-scan <space> <task> <repo>. Check HEAD, local changes and missing groups. Record affected paths in ASSIGNMENT.md. Use agent_workflow to inspect just these gaps. Leave unrelated areas unsampled. Coverage is not a quota for rules. Keep file lists and read history out of this document.
Use agentspaces task order-read <space> <task> <repo> path:start-end with your agent ID. Cite the returned range and blob. Inspect an independent example or explicit policy and seek a counterexample. Never cite secrets or generated examples.
For each candidate ask which two plausible implementations compete, what should be reused and what observable failure the wrong choice causes. If you cannot answer, omit it. Skip task history, generic advice, folder inventories and restatements of automated checks.
If an existing rule already decides the case, reuse its ID and leave the file unchanged. New supporting examples belong in the evidence store. If the same decision needs clarification, revise that ID in a proposal rather than adding a synonym.
If practice conflicts with an approved rule, preserve the rule. A workaround is not a precedent. Report the conflicting IDs, paths, evidence and decision owner. Propose a narrow exception via AMENDMENT.md only when justified. A more specific path never silently overrides policy.
Add a rule only for a distinct recurring decision supported by evidence or an explicit owner decision. Use a fresh ID. Never renumber unrelated rules. Choose the narrowest supported path and one layer according to what makes the decision true.
Language governs local code independent of libraries. Framework governs an API or lifecycle. Repository governs ownership, reuse and dependency direction. Use a reasoned N/A for an inapplicable language or framework. Never invent a rule to fill a section.
Use root-relative paths, trailing slashes for folders and . only for a proven repository-wide rule. Repeat the five-line block below. Keep one decision per block and give a check with an observable result.
Example: export must reuse TicketQuery because a second SQL filter can change which tickets appear. Compare exported IDs with filtered screen IDs. If another rule already requires TicketQuery here, add nothing.
Review: If this rule disappeared, what specific mistake would become more likely? Can the next writer pick the right implementation and verify it? Merge duplicates, flag unresolved conflicts and remove resolved draft observations. Leave Observations empty when there are none.
Refresh agent_workflow for scoped checks. The separate task order-check audits the entire repository. Preview relevant paths with task order-for. Recheck changed evidence without rewriting unchanged citations. Record checks and gaps in MEMORY.md. Request owner review for changes. Never self-approve. -->

## Language

- L1 | <language> | <line, expression, statement, type or function> | <target>
  Require: <when this expression or function needs a particular language construct>
  Avoid: <the concrete alternative that obscures intent or fails>
  Evidence: <path:start-end@blob>
  Check: <lint, compile or small test and expected result>

## Framework

- F1 | <framework or library> | <function, hook, component, file or folder> | <target>
  Require: <framework API, lifecycle or placement convention>
  Avoid: <competing API or placement and its failure mode>
  Evidence: <path:start-end@blob>
  Check: <exercise the integration and state the observed behavior required>

## Repository

- R1 | <owner or product flow> | <file, folder, module, dependency, flow or architecture> | <target>
  Require: <trigger → existing owner or entry point to reuse and allowed dependency direction>
  Avoid: <specific bypass or duplicate implementation and the resulting defect>
  Evidence: <path:start-end@blob>
  Check: <boundary test or user journey and expected result>

## Observations
