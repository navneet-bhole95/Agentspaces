# Repository Order

One upstream repository owns one Order. Its evidence is shared across checkouts only when both path and Git blob match. Keep cross-repository decisions in SPACE.md. A Space Order is only a fallback for Tasks without repositories.

## First review

1. The first planner, or the assigned developer if no planner is needed, owns the draft. Check `repositories[].order_review` at registration. Reuse a checked approved Order. Never infer approval from a file existing. Leave legacy and approved documents intact while preparing an amendment.
2. Run `agentspaces task order-scan <space> <task> <repo>`. Read the inventory summary and every missing group. Use the returned template and order_path for a missing Order. The owner selects a single writer. A quick fix does not become a repository redesign.
3. For each missing group, choose a representative implementation. Check entry points, tests, failures, manifests and counterexamples outside the Task. Use `agentspaces task order-read <space> <task> <repo> path:start-end --agent <id>` for each source range. Cite its exact returned path, inclusive lines and blob. Read enough to explain the decision. One token line or an incidental import is insufficient evidence of a convention.
4. Use the three sections below. Put one explicit decision, one forbidden alternative, a source range and a check with the expected outcome in each rule. Use `- N/A | reason` only for an inapplicable language or framework layer. Record disagreements in Observations for owner review.
5. Run `agentspaces task order-check <space> <task> <repo>`. Resolve coverage gaps and changed citations. Show the owner the draft, checks and unresolved choices. Only the owner may approve, by setting status to approved. Increment the revision on amendments. Recheck the final file. A successful check never grants approval.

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
- Sample each recognized source extension by its first two directory components and each recognized manifest or guide individually. Empty files, unsupported types and files over 2 MiB remain visible in inventory counts. Sampling is a minimum. A recurring pattern needs independent examples and human review.
- Read receipts record committed ranges returned through order-read, up to 200 lines per request. Only UTF-8 text is served. Never request credentials or private data. The agent ID is reported, not authenticated. Ordinary editor and shell reads are invisible. A receipt demonstrates retrieval only.
- The local order-evidence.sqlite3 stores inventory, reads and successful checks by commit and Order digest. Use order-scan with --offset 100 for older read records. last_check_for_commit records historical citations. Rerun order-check to validate the current file.
- Later Tasks reuse unchanged evidence. A new group needs sampling. If a cited file changes, verify the rule and update the citation through an amendment. Never treat a stale, draft or legacy Order as checked. Preserve prior evidence. If a build lacks these commands, report that gap and do not claim verified coverage.
