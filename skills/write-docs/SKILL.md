---
name: write-docs
description: Create, revise, or organize Markdown product and engineering documentation in an AgentSpaces Space or Task. Use when recording a decision, documenting a flow or design, or choosing where durable project knowledge belongs.
---

# Write AgentSpaces docs

Produce the smallest durable record that lets its next reader understand the work and act on it.

1. Identify what the reader needs to know or do. Follow links from the relevant `SPACE.md` or `TASK.md` and inspect the existing docs. Update the document that already owns the subject. Add a file when the information has its own purpose and readers need to find it separately.
2. Choose the scope. Put shared product decisions and architecture at Space scope. Put a Task's flow, design and verification plan under that Task. Follow repository conventions for docs owned by the code repository. Link to decisions, findings and evidence at their source. Keep transient observations in agent notes and retained test output in evidence.
3. Write concrete content. For a flow, show who acts, what happens, and a meaningful alternate outcome. For a design, state what changes, the affected modules or interfaces, and how to verify it. For a decision, record its status, what was chosen, why, and any earlier decision it supersedes. Preserve the distinction between proposed behavior, agreed behavior and results actually verified. Preserve the user's wording when making a narrow edit.
4. Check placement before creating anything. Start with the existing product or engineering folder. Group related docs by a name a reader would search for. Use lowercase kebab-case for new names and preserve established entry points. Each folder in the Space or Task `docs/` tree can have up to five direct files and five direct subfolders. A README counts. Consider likely future siblings before using the last slot. At capacity, update the owning doc or propose a coherent grouping. If several agents share the folder, recheck just before writing.
5. Review the result against the original request. Verify references and changed links, check the touched folders against their limits, and remove repeated summaries or placeholder sections. If a test, decision, or code reference cannot be verified, describe the uncertainty where it affects the reader.

Use [the ticket visibility examples](references/ticket-visibility.md) when choosing between an update and a new file, drafting a flow or design, or handling a full docs folder.
