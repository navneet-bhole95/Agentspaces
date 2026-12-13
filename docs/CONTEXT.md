# Context: what we decided and where we are

This file is the recovery point. If context is compacted, read this first, then the linked
documents. It is deliberately short.

## Mission

AgentSpaces is a shared knowledge and constraint layer above any coding client. It exists so
that:

- knowledge is written once per repository and reused by every later agent (hive mind);
- multiple agents on one repo converge on one opinionated structure instead of diverging;
- the human can audit an agent's assignment, TODO and memory to see whether it understood;
- switching clients (Claude Code, Codex, anything) loses nothing because the requirements
  live here;
- a reviewer reads code plus memory and TODO, so context catches hallucinations that a diff
  alone would miss.

It is not a tracker that watches agents. It is not a harness. It is the layer above them.

## Value model: reuse, reduce, recycle

Time is not the pass condition. The pass condition is converged, opinionated, non-duplicating
work that follows the Order. An agent that is slower but reuses what exists and adds nothing
contradictory is the better outcome. This is the 3Rs: reuse, reduce, recycle.

## Architecture decisions

1. **Root layout.** Everything under one `AgentSpaces/` root: `registry.db`, `spaces/`,
   `knowledge/repos/<key>/`, `templates/`. No app-data directory.
2. **Registry.** Bernard's SQLite database owns spaces, tasks, agents, approvals, repos, and
   knowledge revisions. It knows whether a repo already has an approved Order and graph.
3. **Repo key.** Normalized remote URL (`github.com/owner/repo`), local path fallback.
4. **The Order (bible) is layered.** L0 language pack, L1 framework pack (global, reusable),
   L2 repository layer (incremental, never a full scan), L3 task digest (~40 lines). The L2
   loop is broken by scope-first: five-line scope, scoped inspection, then the plan.
5. **The graph is local first.** Each agent builds a 5–15 node subgraph for its task. Accepted
   subgraphs merge into the repo graph over time. The repo graph is never generated up front
   and never loaded whole.
6. **The kernel.** Approved once per repo: entities (fields, types), invariants, and the
   error vocabulary. Every backend node must declare `entity` and use declared error codes.
   Unknown entity or error id makes the node blocked; a conflicting shape is a conflict.
7. **Amendments.** A space may overlay the canonical knowledge with a small amendment pinned
   to a revision. Same node, different text in two amendments is a reported conflict. Promotion
   into canonical needs approval.
8. **Score is deterministic code.** `score = (coverage + conformance + adherence) / 3`, where
   coverage = code-touching nodes with a check / all such nodes, conformance = backend nodes
   with entity + declared errors / all backend nodes, adherence = verified recheck / returned
   recheck. Hard gates: conflicts 0, duplicates 0, drift 0, tests pass, score >= 0.90.
   Acceptance uses the score; components are printed only for diagnosis.
9. **Caps cap exposure, not knowledge.** Loaded digest 40 lines; working set 9 nodes; new
   observations per task 5; kernel changes per task 3; visible observations 20 (rest
   archived); nodes per domain 40 before splitting the domain.
10. **Batched updates.** Agents never edit canonical knowledge mid-task. At close they append
    at most five observations to `observations.md` and propose kernel/Order changes as an
    amendment. Promotion bumps the revision.
11. **Drift.** `flows.md` changed without a graph change fails the next gate.
12. **Rust only runtime.** TypeScript from the old V2 chat is reference, not code.

## Naming (Silo)

The Pact (constitution), Bernard (control plane), The Order (repo bible), The Amendment
(space overlay), The Algorithm (graph and recheck), The Vault (canonical contracts), The
Founders (templates), The Manuals (L0/L1 knowledge packs), The Archive (evidence and
transcripts).

## Done

- Rust tracker: spaces, tasks, agents, approvals, MCP server, terminal UI.
- Instruction set: PACT, WORKFLOW, DOCS, ENGINEERING, role files.
- `task graph-handoff`: deterministic revisions, `unchanged` / `recheck` / `blocked`, cycle
  and unknown-dependency detection, tests.
- Ten document templates with front matter, fixed headings and enforced budgets; std-only
  validator and six tests. Verified: `cargo test --test documents` passes, fmt and build clean.
- Graph pilot A passed: changing one rule rechecks exactly its transitive dependents and
  leaves unrelated nodes unchanged; removing a rule blocks dependents and stops there.
  Evidence: `AgentSpaces-Runs/queue-design-2026-12-08/graph-pilot/RESULTS.md`.
- Benchmarks: queue comparison verified; Datasette columns comparison run and written up.

## Next

1. **Knowledge update experiment.** Extend B1's `ORDER.md` to cover the row-key subsystem,
   then run a third agent on a related task with the updated Order and a fourth without it.
   Pass condition: the informed agent reuses the existing helper names and extension points.
   This is the real test of "knowledge helps where it exists".
2. Extend graph schema: `kind`, `layer`, `entity`, `errors`, `checks`; kernel file; blocked on
   unknown entity/error; deterministic score command.
3. Choose future pilot repos by testing reference similarity first (`verify_run.py`), because
   recent merges can still be memorised.
4. After that: MCP tools, The Vault, worktrees, acceptance records.

## Shutdown rule

The laptop may be shut down only after the knowledge pilot finishes and is verified: all four
runs (`A1-clean`, `A2`, `B1`, `B2`) have `DONE` evidence, the contamination gate passes, the
black-box acceptance has run on both B trees, `RESULTS.md` is written, and no `knowledge-*`
container is running. Checklist: `AgentSpaces-Runs/datasette-knowledge-pilot/README.md`,
section "Before shutting the laptop".

## Knowledge pilot result (2026-12-12)

Ran in `AgentSpaces-Runs/datasette-knowledge-pilot/`. Two agents, same task (row keys, PR
3112), same base, one with `ORDER.md`/`GRAPH.json` and one without.

- Correctness: both **7/7** on the qualified black-box acceptance.
- Convergence: **none**. They named the same concept differently (`encode_row_value` vs
  `encode_row_key`; `key_value_display` only in the plain arm). The Order described the
  column API, not row keys, so there was no rule to follow.
- Scope: knowledge arm 33 files / +895-437 and more docs; plain 28 files / +854-381.
- Limitation: the shared base is memorised human code (PR 3101 reproduced 15/16), so this
  does not test independent feature-A capability.
- Conclusion: the Order constrains only what it documents. An uncovered subsystem will still
  diverge on naming even when behaviour matches. Next experiment: update the Order to cover
  the subsystem, then run a third agent and see if it converges.
- Full record: `docs/PILOT_RESULTS.md`. Evidence: `AgentSpaces-Runs/datasette-knowledge-pilot/`.

Pilot complete. No `knowledge-*` containers running; evidence, patches and `RESULTS.md` are
on disk. The laptop is safe to shut down.

## Decision log

- 2026-12-10: V2 TypeScript spec is architecture reference only; Rust is the runtime.
- 2026-12-12: Knowledge lives under `AgentSpaces/`, not app data.
- 2026-12-12: Order layered L0–L3; graph local-first with a kernel.
- 2026-12-12: Score is deterministic and gates acceptance; time is not a pass condition.
- 2026-12-12: Value is 3Rs and convergence, not speed.
- 2026-12-12: Benchmark uses a real repo with two recent features and human reference.

## Document map

- `docs/V2_PLAN.md` — lifecycle, artifacts, TODO sequence.
- `docs/GRAPH_MODEL.md` — graph schema, kernel, conflict rules, score, pilots.
- `docs/GRAPH_PILOT_BENCHMARK.md` — how the knowledge layer is judged.
- `docs/PILOT_RESULTS.md` — what the first knowledge pilot actually showed.
- `templates/README.md`, `templates/REPORT.md` — document rules and their research basis.
