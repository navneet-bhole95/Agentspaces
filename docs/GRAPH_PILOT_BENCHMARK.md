# Benchmark: two real features, one repo, human reference

Status: design for approval. Supersedes the synthetic-fixture design.

## 1. What counts as value (not time)

The knowledge layer is worth it if it produces work that:

1. **Converges.** A second agent follows the same entities, error vocabulary and invariants
   as the first, instead of inventing a parallel design.
2. **Follows an opinionated structure.** Code, naming and file placement move toward the
   Order's ideal, not each agent's habit.
3. **Practises reuse, reduce, recycle.** It reuses what exists, adds less, and does not
   duplicate or contradict earlier work.
4. **Designs better.** The solution acknowledges what is already there, so it does not
   introduce new inconsistencies or reinvent an existing concept.

Time and tokens are recorded, never used as the pass condition. Even if the second agent is
slower, converged output is the result we want.

## 2. Repo and features

Use a real open-source repository with two recent, related, end-to-end testable features
already merged, and keep the human implementation as the reference.

Preferred candidate: **Datasette**, two recent merged changes in the same subsystem:

| Feature | What it establishes | Why it fits |
| --- | --- | --- |
| A. Column API unification (PR 3101) | The `Column`/`Columns` entity, field semantics, upgrade rules | Introduces the shared vocabulary the repo lacked |
| B. Row key encoding (PR 3112) | Row URLs, typed key encoding, null-key handling | Must reuse A's entity and error conventions; user-visible and browser-testable |

Reasons for this pair:

- **Recent.** Both are 2026 changes; the model is unlikely to have them memorised. Recency
  is the best available proxy for "not in training data".
- **Related, not identical.** B legitimately needs A's concepts, so reuse is testable.
- **Human reference exists.** Both merged implementations are the comparison, not a
  hand-written ideal.
- **End-to-end observable.** B changes URLs, JSON and HTML; A changes JSON column metadata
  and page rendering. Both can be exercised against a running server.

Alternative if this pair proves impractical: sqlite-utils with two recent merged features.
Do not invent a synthetic app.

## 3. Flow

1. **Agent A** receives feature A's brief and the repository, with web access blocked.
   It implements feature A, and it authors **The Order** (L2) and the **graph** (local
   subgraph plus kernel) as part of the work.
2. **Agent B** receives feature B's brief, the repository, A's Order digest, the nine-node
   working set and the kernel. It implements feature B and updates the Order and graph only
   through the batched close step.
3. Both arms run the same model, client, commit, limits and briefs as the human changes.

There is no second "control arm" of the same feature: the **human implementation is the
control**, and the baseline of an agent with no knowledge is already known from earlier
benchmarks (roughly equal output, frequent divergence).

If a no-knowledge comparison is wanted later, it is one extra B run; not part of this pilot.

## 4. End-to-end acceptance

Unit tests are insufficient: an agent may implement the feature in different files and a
unit test tied to the human layout would fail for the wrong reason.

For each feature, acceptance is black-box against a running server:

- start `datasette serve` on a fixture database;
- assert HTTP JSON and HTML for the feature's user-visible contract;
- browser assertions where the feature is interactive (row URLs, table pages).

Reuse the existing qualified suites as secondary evidence, and keep a thin black-box layer as
the primary one. The black-box checks are acceptance criteria for the feature, not a new
benchmark.

## 5. Measurements

| Measure | Source | Use |
| --- | --- | --- |
| Entity fields and types | A's kernel vs B's implementation | Convergence |
| Error codes and messages | A vs B | Convergence |
| Files, modules and naming | Diff vs the human PR | Structural similarity |
| Duplication of existing concepts | Review of B's diff against A's | Reuse / reduce |
| Feature behaviour | Black-box HTTP and browser | Correctness |
| Regressions | Frozen parent tests | Safety |
| Graph score | Coverage, conformance, adherence | Quality |
| Reviewer findings | Reviewer reading code plus memory and TODO | Design review |
| Time, tokens, retries | Session database | Reported, not gating |

## 6. Pass conditions

- Feature A and feature B both pass the black-box acceptance checks.
- No regressions against the frozen parent suites.
- Convergence: B introduces **no new entity shape** and **no new error code** unless it
  records an approved addition; zero conflicts.
- Structural similarity: B's touched files and public names overlap the human PR's intent,
  judged as a short written finding, not a fuzzy number.
- Score: coverage and conformance 1.0 for backend nodes; adherence 1.0; conflicts and drift 0.

## 7. Controls and threats

- **Search blocked.** The sandbox already allows only the model host; no web search, no
  fetch. Language and framework knowledge must come from the model and the Order.
- **Recency is a proxy.** We cannot prove the model has not seen the change; record the PR
  dates and the model's stated cutoff if known.
- **Feature A is expensive.** Its cost includes authoring the Order and graph; report it
  separately so the second feature's benefit is visible.
- **Different files are allowed.** Acceptance is behavioural, not layout-identical.
- **One repo, one pair.** A signal, not a product claim.

## 8. Decisions still open

1. Confirm Datasette PR 3101 then PR 3112, or name another repo and pair.
2. Confirm the black-box acceptance layer as the primary evaluator.
3. Confirm whether Agent A should author the Order and graph explicitly as part of its
   deliverable, or whether a separate short pass does it after feature A.
