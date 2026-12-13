# The Algorithm: local graphs, a shared kernel, and a score

Status: revised for owner review. Supersedes the repo-wide derivation draft.

## 1. Principles

1. **Local first.** An agent builds the subgraph for its own task, not the repo. A repo graph
   is the union of accepted subgraphs, grown as work happens, never generated up front.
2. **Kernel first.** Subgraphs converge because they share a small, approved kernel:
   entities, invariants and error taxonomy.
3. **Opinionated nodes.** Backend nodes must declare the entity they act on and the errors
   they raise. That is what makes two independently written subgraphs compatible.
4. **Honest, not perfect.** Every node traces to a flow and a check, or is marked manual.

## 2. Local graph

An agent receives a scope (paths, task brief) and produces 5-15 nodes for its slice. That is
all it reads and all it writes.

```json
{
  "id": "tasks/create",
  "kind": "operation",
  "layer": "task",
  "statement": "Creating a task returns its id and emits task.created.",
  "entity": "tasks/model",
  "errors": ["errors/validation", "errors/conflict"],
  "checks": ["tests/tasks/test_create.py::test_creates"],
  "paths": ["src/tasks/create.ts"],
  "needs": ["tasks/model"],
  "source": "flows.md#create-task"
}
```

`kind` is `entity`, `invariant`, `operation` or `ui`. `layer` is `kernel` or `task`.
`entity` and `errors` are **mandatory for backend nodes**; `ui` nodes may omit them.

## 3. The kernel

The kernel is the smallest thing two parallel agents must agree on:

- **Entities:** `tasks/model` with fields, types and nullability.
- **Invariants:** rules that hold for every operation, e.g. `tasks/idempotent-delete`.
- **Errors:** a taxonomy, `errors/validation`, `errors/not-found`, `errors/conflict`.

Rules:

- Kernel ids are created once, approved, and never duplicated. A second agent that wants a
  different entity shape raises a **conflict**, not a second node.
- Every backend node must `needs` its entity and may only use declared error ids.
- A node declaring an unknown entity or error id is **blocked**, which is how the gate stops
  divergent subgraphs before merge.

If no kernel exists yet, the first task proposes one (small: one entity, its invariants, the
error list), the human approves it, and later tasks inherit it.

## 4. Convergence test

Two agents, `tasks/create` and `tasks/delete`, working in parallel from the same kernel:

- Both must use `entity: tasks/model`.
- Both must use error ids from the shared taxonomy.
- Neither may redefine fields or invent `errors/task-gone`.
- Merge reports: same id with different statement is a conflict; additive checks merge;
  disjoint nodes merge silently.

What convergence buys: the same field names, the same nullability, the same error codes and
the same validation shape in both paths. UI differences are tolerated; backend divergence is
a gate failure.

## 5. Merge and growth

- Accepted subgraphs merge into the repo graph, bumping its revision.
- The repo graph can grow to thousands of nodes; the agent never reads it whole.
- **Working set:** at task start, the selector returns at most nine nodes (kernel nodes the
  task needs, its own subgraph, direct needs) plus statements and checks only.
- Conflicts are reported with both sides, never auto-resolved.

## 6. Drift and truth

- `flows.md` changed without a graph change fails the next gate.
- A statement or checks change needs a reason (commit or amendment).
- Nodes without checks are marked **manual** and listed in the handoff.
- Nodes whose paths contain tested code must declare a check.

## 7. The score (deterministic, one number, gates acceptance)

The score is computed by code from counts. No agent, no judgement, no LLM.

Counts taken from the graph and the task:

- `B` backend nodes, `E` of them declaring an entity, `X` declaring errors from the
  taxonomy, `K` declaring a check.
- `T` code-touching nodes (backend plus UI that touches code), `Ck` of them with a check.
- `R` recheck items returned, `Rv` verified.
- `C` merge conflicts, `D` duplicate concepts, `Dr` drift events (flows changed, graph not).

Components, each in `[0,1]`:

```
coverage    = Ck / T                 (1 if T = 0)
conformance = (E + X) / (2 * B)      (1 if B = 0)
adherence   = Rv / R                 (1 if R = 0)
score       = (coverage + conformance + adherence) / 3
```

Equal weights because each is equally necessary, and equal weights are easier to audit than
a tuned formula nobody can defend. The components are printed for diagnosis; acceptance
reads the single number.

Hard gates, independent of the score:

```
C = 0, D = 0, Dr = 0
feature and regression tests pass
score >= 0.90
```

So a task cannot be accepted on tests alone. The score is the reason it exists: passing
tests with coverage 0.2 is not the same result as passing tests with coverage 1.0.

## 8. Scale

| Concern | Mechanism |
| --- | --- |
| Authoring | 5-15 nodes per task, not per repo |
| Compute | O(V+E) over the merged graph; incremental per accepted subgraph |
| Context | nine-node working set; statements and checks only |
| Storage | one JSON per repo, sharded by domain only above ~2MB |
| Review | per-task subgraph diff, small by construction |

## 9. Pilot

**A. Correctness.** Local subgraph, change one rule: exactly its dependents become `recheck`,
nothing else moves; removing a needed kernel node blocks dependents.

**B. Convergence.** Two agents, create and delete, same kernel. Measure: shared entity and
error ids, duplicate concepts, merge conflicts. Kill if either invents its own entity shape.

**C. Adherence.** Give an agent only the working set and two changed rules. It must verify
the named checks and skip the rest.

**D. Scale.** Synthesise 5,000 merged nodes. Full pass under 100 ms; working set still nine.

**E. Score sanity.** Two deliberately different implementations of the same task; the score
must separate them on coverage and convergence while both pass the same feature tests.

## 10. Open decisions

1. Is the error taxonomy one flat list (`errors/*`) or per-domain?
2. Do UI nodes get a lighter schema (statement + paths only)?
3. Is `0.90` the right acceptance threshold, or should it start at `0.80` for the pilot?
