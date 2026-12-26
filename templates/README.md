# AgentSpaces document templates

Bernard installs ten optional templates once in each workspace under `instructions/templates/`. Registration returns `templates_path`. Keep the three agent notes and Order in the paths Bernard supplies. Open the raw Markdown. Each writable template carries its own instructions in an HTML comment after the title. Keep that comment when replacing example fields. Existing documents are preserved on registration.

The three agent files use the compact fields and line budgets in [DOCS.md](../instructions/DOCS.md). Bernard checks draft structure separately from completion readiness. The front matter and section tables below apply to shared documents and historical agent formats only.

## Review the result

Read the embedded instructions before filling the document. Keep them hidden in the Markdown comment and answer the review question by fixing the relevant field. Do not add a review essay. See the [filled example](../docs/ORDER-REUSE.example.md) for a feature specification.

## Shared front matter

The first line is `---`, the closing line is `---`, and each line between them is
a single `key: value` pair. Unknown keys are ignored. Required keys:

| Key | Format | Rule |
| --- | --- | --- |
| `id` | `<type>-<subject>` | Stable for the life of the document; never reuse. |
| `type` | One of the supported types | Must equal the validator's kind. |
| `owner` | Agent id or human | One owner, not a committee. |
| `created` | `YYYY-MM-DD` | Creation date; do not change it. |
| `revision` | Integer or content hash | Bump when an approved change lands. |
| `status` | `draft`, `approved`, `superseded` | Superseded documents stay readable. |
| `links` | Comma-separated paths or URLs, or `none` | Point to owners; never quote them. |

## Required headings

Headings are `## ` lines with the exact text below. The validator checks
presence; it does not reject extra headings, but the templates fix the set so
readers and agents can rely on it.

| Type | Required headings |
| --- | --- |
| `spec` | Outcome, Data shapes, Transitions, Acceptance scenarios, Exclusions, Decisions and open questions |
| `plan` | Boundaries, Slices, Risks and recovery, Integration and QA, Rollout and rollback |
| `order` | Language, Framework, Repository, Observations |
| `amendment` | Scope; Additions; Overrides; Removals; Reason and owner; Promotion |
| `task` | Flow; Objective; Scope; Acceptance criteria; Repositories and guide; Context and plan; Review target; Agents and results |
| `flows` | Actors; Entry points; Happy path; Failure and recovery; Rules and invariants; Out of scope |
| `assignment` | Outcome; In scope; Out of scope; Acceptance checks; Governing decisions; Assumptions and open questions; Read-back |
| `todo` | Current slice; Dependencies and touch limits; State; Verification; Next action |
| `memory` | Last verified revision; Changes since last run; Next action; Evidence; Risks and open decisions |
| `handoff` | State; Completed; Remaining; Verification; Revisions; Risks; First action |
| `findings` | Target revision; Findings; Recheck |
| `evidence` | Command; Environment; Result; Gap; Digest |

## Size budgets

A "body line" is a non-blank line after the front matter. A "list entry" is a
body line whose first non-space characters are `- `. Entries count toward both
their total and their capped section. Budgets are ceilings, not targets.

| Type | Body lines | List entries | Capped section |
| --- | --- | --- | --- |
| `spec` | 60 | 20 | none |
| `plan` | 60 | 20 | none |
| `order` | 90 | 40 | Observations: 10 |
| `amendment` | 36 | 14 | Additions: 4, Overrides: 4, Removals: 4 |
| `task` | 50 | 16 | none |
| `flows` | 36 | 16 | none |
| `assignment` | 40 | 12 | none |
| `todo` | 28 | 12 | none |
| `memory` | 24 | 8 | Changes since last run: 5 |
| `handoff` | 28 | 10 | Completed: 8 |
| `findings` | 36 | 14 | Findings: 10 |
| `evidence` | 24 | 6 | none |

## Anti-bloat rules

1. **One page by default.** Most documents should fit 24-40 non-blank lines.
   Only The Order, the task contract, flows, and findings may use their larger
   ceiling, and only because their readers need the whole set.
2. **Link, do not restate.** If a fact has an owning document, write the link.
   A copy doubles the reader's context and drifts from the source. This applies
   to rules, code, decisions, evidence, and transcripts.
3. **Fixed headings, no extra sections.** Put new material in the document that
   owns that subject; do not grow a section to cover it.
4. **Cap append-only sections.** Observations cap at 10, memory changes at 5,
   handoff completions at 8, findings at 10, and each amendment list at 4.
   Supersede or resolve old entries instead of appending. The total entry
   budget is the backstop.
5. **Every entry earns its line.** An entry must change a future decision or
   name a check. No status diary, chat transcript, restated transcript, or
   placeholder prose.
6. **Replace every placeholder.** Unfilled optional content is `None`; never
   delete a required heading. An empty section is a signal, not a style choice.
7. **Evidence is a command and its result.** A claim without a check is written
   under `Gap`, not presented as verified.

## Validator

`src/bernard/documents.rs` exposes:

```rust
pub fn validate(kind: &str, text: &str) -> Vec<String>
```

It returns one message per violation, including the missing heading or budget
number. An unknown `kind` returns `unknown document kind: <kind>`. Parsing is
line-based and exact: no regex, no model, no dependency.
