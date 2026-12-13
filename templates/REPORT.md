# Template report

What was built, which research shaped it, and why each budget is the number it is.

## Research findings applied

1. **Minimise context, not words.** Anthropic's context-engineering guidance treats
   context as a finite attention budget: more tokens decrease recall, so the target is
   the smallest set of high-signal tokens. Applied as hard line and entry ceilings, fixed
   headings, and links instead of copies. The Order is not pasted into an assignment; the
   assignment points at it.
   Source: <https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents>
2. **Stable sections beat prose.** Anthropic's prompting guide recommends separating
   instruction, context, and output with consistent Markdown or XML sections; OpenAI's
   GPT-4.1 guide recommends a fixed structure (role, instructions, output format,
   context). Applied as one front-matter schema and an exact H2 set per document type, so
   both a human and the validator know where a fact belongs.
   Sources: <https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices>,
   <https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide>
3. **Say what to write, not only what to avoid.** OpenAI's API guidance and GPT-4.1 guide
   both note that models follow explicit format and length instructions literally, and
   otherwise add unrequested prose. Applied as positive placeholders that name the
   expected content, `None` as an explicit empty value, and budgets stated as numbers
   rather than "keep it short".
   Sources: <https://help.openai.com/en/articles/6654000-best-practices-for-prompt-engineering-with-the-openai-api>,
   <https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide>
4. **Keep instruction files short and non-duplicative.** Claude Code's best-practice
   guide says every line in a loaded instruction file costs attention on every task, to
   write only what an agent cannot find by reading the repo, and to keep the file well
   under 200 lines. Applied as one page by default, `path:line` references in The Order,
   and the "link, do not restate" rule.
   Source: <https://code.claude.com/docs/en/best-practices>
5. **Enforce with a deterministic check, not stronger wording.** The same guide separates
   model-decided instructions from harness-enforced rules and recommends giving the agent
   a check that returns pass or fail. Applied as a std-only Rust validator plus six
   integration tests; the README documents the rules, the code enforces them.
   Source: <https://code.claude.com/docs/en/best-practices>
6. **Templates are checklists, not blank pages.** GitHub Spec Kit's methodology describes
   template-driven quality: mandatory sections, explicit uncertainty markers, measurable
   criteria, and no speculative features. Applied as required headings, a dated
   `Open questions` section with an owner, acceptance keys (`T1`), and a failed validation
   for an unknown document type.
   Sources: <https://github.com/github/spec-kit/blob/main/spec-driven.md>,
   <https://github.com/github/spec-kit/blob/main/templates/spec-template.md>

## Why each anti-bloat rule exists

- **One page by default** keeps the common document inside one screenful, so a human
  reviewer can actually read it before approving.
- **Link, do not restate** prevents two versions of one rule. The linked document keeps
  ownership; the copy drifts and doubles the reader's context.
- **Fixed headings** make omission visible. A missing section is a validation failure,
  not a silent judgement call.
- **Capped append-only sections** stop observations, changes, completions, and findings
  from becoming a diary. New facts supersede or resolve old ones.
- **Every entry earns its line** makes "no decision changed" a valid reason to delete a
  line. It also rules out status diaries and transcripts.
- **Replace every placeholder** stops an unfilled template from passing as a document.
- **Evidence is a command and its result** makes a claim auditable without re-running the
  check; an unverified claim belongs under `Gap`.

## Budgets

Body lines are non-blank lines after the front matter; entries are `-` list lines.
Budgets are ceilings, not targets.

| Type | Lines | Why this number |
| --- | --- | --- |
| `order` | 90 | Ten mandated sections at about nine lines each; it is the only repository-level document everything else links to. |
| `amendment` | 36 | Six sections and at most fourteen entries; an overlay must stay smaller than the canonical Order it modifies. |
| `task` | 50 | Eight sections, a criteria table, and the flow fields; enough for a Feature contract, still under two screens. |
| `flows` | 36 | Six sections describe one flow; longer detail belongs in the linked task or graph node. |
| `assignment` | 40 | Seven sections plus the five-line read-back; forces a brief an agent can act on without rereading the task. |
| `todo` | 28 | Current slice, state, and verification only; the backlog belongs to the task or plan. |
| `memory` | 24 | Five sections and at most five changes; it carries only what the next Run needs. |
| `handoff` | 28 | Seven short sections; state transfer, not a completion report. |
| `findings` | 36 | Ten one-line findings plus the target revision and recheck list; detail stays in linked evidence. |
| `evidence` | 24 | One command/result pair per record; a second check gets a second file. |

Section caps: The Order observations 10, memory changes 5, handoff completions 8,
findings 10, and amendment additions/overrides/removals 4 each. These are the sections
that only grow, so they get a tighter cap than the document total.

## Deliberately left out

- No heading-order check, extra-heading rejection, or H1 check: the assignment asks for
  missing headings and budgets, and the templates already fix order.
- No semantic checks (prose quality, duplicated text, links resolving). That needs a
  reader or a model, and this validator must stay deterministic.
- No word-level cap: line and entry caps are easier to audit and match the template
  shape.
- No CLI command and no registry integration: the module is a library function with
  tests, as scoped.
