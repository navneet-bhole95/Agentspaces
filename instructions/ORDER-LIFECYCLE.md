# Repository Order

One upstream repository owns one Order. Reuse recorded evidence across checkouts at the same path when the blob or verified source range matches. Keep cross-repository decisions in SPACE.md. A Space Order is only a fallback for Tasks without repositories.

This is the Order step of [every development flow](WORKFLOW.md). Refresh order_actions after approval. Quick and Bounded work applies matching approved rules. Missing Order coverage alone does not require drafting, approval or a pause. Resolve conflicts, stale matching rules and pending decisions before dependent work. Feature and Epic require order_ready. Recheck against the actual diff before submission.

## First review

1. The first planner, or the assigned developer if no planner is needed, owns the draft. Check `repositories[].order_review` at registration. Reuse a checked approved Order. Never infer approval from a file existing. Leave legacy and approved documents intact while preparing an amendment.
2. Run `agentspaces task order-scan <space> <task> <repo>`. Use the inventory for orientation. Select paths by inspecting source and tests. Declare them in ASSIGNMENT.md and call agent_workflow to focus the review. For a missing Order, read the embedded prompt at the assigned draft_path. Bernard selects one eligible top-level writer when both the checkout and agent exist. Only the writer receiving author_draft edits draft_path. A quick fix does not become a repository redesign.
3. Review declared paths marked needs_read. Include counterexamples and policy files relevant to the decision. Other groups can wait for later Tasks. Check entry points, tests, failures, manifests and counterexamples outside the Task. Use `agentspaces task order-read <space> <task> <repo> path:start-end --agent <id>` for each source range. Cite its exact returned path, inclusive lines and blob. Read enough to explain the decision. One token line or an incidental import is insufficient evidence of a convention.
4. Use the three sections below. Put one explicit decision, one forbidden alternative, a source range and a check with the expected outcome in each rule. Use `- N/A | reason` only for an inapplicable language or framework layer. Record disagreements in Observations for owner review.
5. Refresh `agent_workflow`. Resolve scoped gaps and changed citations. Use `agentspaces task order-check <space> <task> <repo>` for a separate full audit. Show the owner the draft, checks and unresolved choices. Only the owner may approve, by setting status to approved. Increment the revision on amendments. Recheck the final file. A successful check never grants approval.

## Deciding whether to change the Order

Start with the existing decision for the affected paths. Sampling another file never obliges the author to add a rule. Preserve the original approved file during review.

| What did the investigation uncover? | What should the agent do? |
| --- | --- |
| A new example of the same decision | Leave ORDER.md unchanged. The read receipt already records the example. |
| A clearer test or wording for an existing decision | Propose an edit under its existing ID. Keep the original scope unless evidence justifies changing it. |
| A competing pattern or possible exception | Preserve the current rule. Show the owner a concrete path, outcome and counterexample. Use AMENDMENT.md for a proposed exception. |
| A distinct recurring choice with measurable consequences | Propose one narrow rule with evidence and a check. Show both a matching and an unaffected path. |
| A rule no longer needed | Propose retirement with the replacement check or decision. Keep its ID retired. |

If an approved document needs a change, summarize the proposed delta in the Task for owner review. Leave the shared document unchanged until authorized. For an older draft, consult the current embedded prompt returned by `task order-scan`. Keep the read log in SQLite and Task-specific choices in TASK.md.

Bernard rejects identical Require/Avoid pairs and directly reversed pairs for overlapping paths within the same layer, subject and unit. Wording is case-sensitive. Reviewers still compare meaning across different phrasing, subjects and layers.

## Choosing the layer

Ask what makes a rule true. A function or folder can participate in several decisions. Split them when their reasons or checks differ.

| Authority | Transfer test | Unit | Example |
| --- | --- | --- | --- |
| Language | Would this still apply after replacing the framework? | line, expression, statement, type, function | Propagate a fallible Rust operation with `?` instead of unwrapping external input. |
| Framework | Would another project on this framework have the same constraint? | function, hook, component, file, folder | A Next.js route segment needs a page or route file. A Fastify plugin sees its containing context. |
| Repository | Would switching products change the owner, dependency or entry point? | file, folder, module, dependency, flow, architecture | All Task attachment commands go through Bernard. The CLI must never update the database directly. |

Use `- ID | subject | unit | target` followed by `Require:`, `Avoid:`, `Evidence:`, `Check:` on separate lines. IDs start with L, F or R and a positive integer. Subject names a language provider, a framework or library, or a repository owner or flow. Language IDs are lowercase provider names such as rust and typescript. TypeScript also matches TSX. For extensions without a provider, use `ext:rb` or the corresponding extension. Framework and repository subjects are author declarations.

Use `.` for a repository-wide target, `src/api/` for a subtree, or `src/api/routes.ts` for one file. File and folder units require the corresponding path kind. Architecture and module units need a subtree or the repository root. Cite a real example inside the target. Scope narrowly where several frameworks share a repository.

## Applying the Order

Plan from repository boundaries to framework contracts to local language decisions. Registration delivers the checked layers. For an existing or planned file, run `agentspaces task order-for <space> <task> <repo> <relative-file>`. The author can add `--draft` to preview unapproved guidance. The result includes every matching layer. A narrower rule never silently overrides another. Stop and surface conflicting IDs to the owner.

Bernard checks layer, unit, target, language extension, source range and recorded coverage. Units classify what a rule governs. They do not select a particular live line number. The evidence points to a committed example. The written behavior still requires review or execution of the named check. Older free-text scopes require an explicit rewrite and review as layered-v2.

## Design references

- [ESLint selectors](https://eslint.org/docs/latest/extend/selectors) distinguish expressions, statements, types of syntax nodes and function declarations.
- [Fastify encapsulation](https://fastify.dev/docs/latest/Reference/Encapsulation/) and [Next.js project structure](https://nextjs.org/docs/app/getting-started/project-structure) illustrate framework behavior at function and directory level.
- [ArchUnit](https://www.archunit.org/userguide/html/000_Index.html) and [Nx](https://nx.dev/docs/features/enforce-module-boundaries) model allowed dependencies between components.
- [GitHub Copilot path-specific instructions](https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-repository-instructions) illustrate applying relevant guidance by path.

## What the evidence means

- Attach and registration inventory committed HEAD. Each new commit gets an inventory of paths, Git modes, sizes and object IDs. Cached commits reuse that inventory. Uncommitted, untracked and ignored local changes are outside the baseline. Submodule contents and symlink targets are never traversed.
- The optional full audit samples each recognized source extension by its first two directory components and each recognized manifest or guide individually. Empty files, unsupported types and files over 2 MiB remain visible in inventory counts. Sampling is a minimum. A recurring pattern needs independent examples and human review.
- Read receipts record committed ranges returned through order-read, up to 200 lines per request. Only UTF-8 text is served. Never request credentials or private data. The agent ID is reported, not authenticated. Ordinary editor and shell reads are invisible. A receipt demonstrates retrieval only.
- The local order-evidence.sqlite3 stores inventory, reads and successful checks by commit and Order digest. Use order-scan with --offset 100 for older read records. last_check_for_commit records historical citations. Rerun order-check to validate the current file.
- Later Tasks reuse unchanged evidence. New groups need sampling for a full audit. For scoped work check declared files individually. A different Git blob triggers SHA-256 comparison of the cited lines at the same path. An exact match at the original position or a Git-mapped unchanged interval needs no amendment. Whitespace matters except LF versus CRLF. Inspect reused_rules and reused_samples for the current lines. These are comparisons, never new read receipts. Changed manifests and guides still require sampling. If the evidence changes or cannot be mapped, review the affected rule. Amend only the citation or decision that needs to change. Never treat a stale, draft or legacy Order as checked. Preserve prior evidence. If a build lacks these commands, report that gap and do not claim verified coverage.
