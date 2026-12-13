# Knowledge pilot: what we tested and what it showed

Status: complete. This is the record for the first real test of the shared-knowledge idea.
Evidence: `AgentSpaces-Runs/datasette-knowledge-pilot/`.

## The question

Does knowledge authored by one agent help the next agent converge on an existing repository:
same entities, same conventions, reuse of what exists, no parallel invention?

## The test

- Repository: Datasette, two merged 2026 changes.
  - Feature A: column API unification (PR 3101).
  - Feature B: row key encoding (PR 3112).
- Agent A1 implemented feature A and wrote `ORDER.md` (repo conventions) and `GRAPH.json`
  (rule graph).
- Two agents then implemented the **same** feature B from the **same tree**, in parallel:
  - **B1** received `ORDER.md` and `GRAPH.json`.
  - **B2** received neither.
- Same model (`openrouter/deepseek/deepseek-v4.1-flash-1017`), same budget, same prompts
  except for the knowledge instruction. Only one variable.

## Acceptance

`acceptance/blackbox_b.py` starts the candidate's Datasette and checks user-visible
behaviour: `$empty` keys, `i:` typed keys, ordinary text keys, `_shape=object` rejection for
null keys, and pagination. Qualified before use: human reference 7/7, untouched parent 3
failures.

## Results

| | B1 knowledge | B2 plain |
| --- | ---: | ---: |
| Black-box checks | **7/7** | **7/7** |
| Files changed | 33 | 28 |
| Lines | +895 / -437 | +854 / -381 |
| Docs touched | 6 | 4 |
| Row encoder name | `encode_row_value` | `encode_row_key` |
| Display helper | none | `key_value_display` |

## Findings

1. **Correctness tied.** Both implementations satisfy every user-visible contract.
2. **Convergence did not happen.** The two agents named the same concepts differently. The
   Order described the column API; row keys were a new subsystem with no rule to follow, so
   each agent invented its own vocabulary.
3. **Knowledge increased documentation coverage.** B1 updated six docs against B2's four,
   consistent with the Order's verification and documentation rules.
4. **The Order constrains only what it documents.** This is the sharp conclusion: shared
   knowledge is not a general style prior. Where it is silent, agents diverge even when
   behaviour matches.
5. **Model memorisation breaks repository recency as a guard.** A1 reproduced PR 3101 at
   **15 of 16 files** with no patch file present. A transient `.task.patch` containing the
   human diff appeared in one earlier run, but the clean rerun had no such file and still
   reproduced the reference. Recent merged features are not automatically unknown to the
   model.
6. **A reference-similarity gate is mandatory.** `verify_run.py` now fails a run that
   contains patch files or reproduces the reference. Without it, a memorised implementation
   would silently become the "agent's work".
7. **Infrastructure is still fragile.** OpenCode/Bun aborted twice (exit 132); one arm ended
   on a provider reset. Trees and evidence survived, but each crash costs a run.

## Limitations

- **Scope was the knowledge artifacts only.** The pilot tested `ORDER.md` and `GRAPH.json`.
  AgentSpaces itself — tracker, MCP registration, parent links, activity reporting, subagents
  and the `ASSIGNMENT.md`/`TODO.md`/`MEMORY.md` triad — was deliberately out of scope. The
  absent triad is therefore not a failure of this pilot; that behaviour is simply untested.
  A separate run is needed before claiming anything about the product workflow.
- One repository, one task, one model.
- The shared base is human code reproduced by the model, so this says nothing about
  independent feature-A capability.
- Convergence is judged by names and structure the Order covers, not by a deterministic
  score (that is not implemented yet).

## What this implies for AgentSpaces

- Do not claim a general consistency benefit from the Bible. Claim only what is written.
- The Order must be extended before a subsystem is built by a second agent, or divergence is
  expected there.
- The graph was not the limiting factor here: B1 read it and kept it current, but no rule
  existed for row keys.

## Next experiment

1. Take B1's finished tree and update `ORDER.md` to document the row-key subsystem (names,
  error handling, where decode happens).
2. Give a third agent a related follow-up task with that updated Order, and a fourth agent the
  same task without it.
3. Pass condition: the informed agent reuses the existing helper names and extension points,
  measured by diff review, not by tests alone.

This tests the actual claim: knowledge helps *where it exists*, and updating it is how the
system learns.

## Evidence map

- Run record, prompts, deviations: `AgentSpaces-Runs/datasette-knowledge-pilot/README.md`
- Results and limits: same folder, `RESULTS.md`
- Patches: `evidence/B1/candidate.patch`, `evidence/B2/candidate.patch`
- Knowledge: `evidence/B1/ORDER.md`, `evidence/B1/GRAPH.json`
- Acceptance: `acceptance/blackbox_b.py`, `acceptance/QUALIFICATION.md`
- Contamination record: `evidence/A/CONTAMINATED.md`
