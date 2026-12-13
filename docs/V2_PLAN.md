# AgentSpaces plan: shared knowledge, not paperwork

Status: revised for owner review. Nothing here is built unless marked Done.

## 0. What AgentSpaces is for

1. **Hive knowledge.** The Order (repo bible) and the graph are written once per repository
   and improved by every agent afterwards, so a new agent starts from them instead of
   combing the repo.
2. **Consistency.** Multiple agents on one repo should not produce vastly different styles.
3. **Human control.** The human reads assignment, TODO and memory to see whether the Order
   was understood and the path is right.
4. **Agent-agnostic.** Claude Code, Codex, anything. The knowledge lives here, so switching
   clients loses nothing, and a reviewer reads code *plus* assignment, TODO and memory.
5. **Lightweight.** Rust only; it sits above the harness and must never become the cost.

6. **Value is 3Rs, not speed.** Reuse, reduce, recycle: converged, opinionated work that
   does not duplicate or contradict what exists. Time is recorded, never the pass condition.

## 1. Storage: one root, few folders

Everything lives under a single `AgentSpaces/` root. No app-data directory.

```text
AgentSpaces/
├── registry.db          # Bernard: spaces, repos, agents, knowledge pointers, revisions
├── spaces/
│   └── <space>/
│       ├── tasks/<task>/...
│       └── amendments/<repo>.md     # optional space-level overlay, see section 3
├── knowledge/
│   └── repos/<repo-key>/
│       ├── order.md
│       ├── graph.json
│       └── revisions/                # approved hashes, never rewritten
└── templates/                        # The Founders
    ├── order.md
    ├── amendment.md
    ├── task.md
    ├── flows.md
    ├── assignment.md
    ├── todo.md
    ├── memory.md
    ├── handoff.md
    ├── findings.md
    └── evidence.md
```

Four things at the top level, nothing else. Evidence and transcripts live beside their task
so the tree stays small.

**Repository key:** normalized remote URL (`github.com/owner/repo`), falling back to the
local path for repos with no remote. One repo, one Order, one graph, shared by every space.

## 2. Bernard as the registry

Bernard already owns spaces, tasks, agents, approvals and activity. Extend it to own:

- which repositories belong to a space;
- whether a repo already has an approved Order and graph, and at which revision;
- which amendment a space holds against which canonical revision.

A new space on a known repo does not regenerate anything. It registers, sees the existing
`order@sha` and `graph@sha`, and starts.

## 3. The conflict problem: canonical plus Amendment

The real issue: one repo used in two spaces, each changing a flow. Forking the knowledge
per space destroys the hive-mind benefit; sharing one mutable file makes parallel work
collide.

**Solution: canonical knowledge plus a per-space overlay.**

- `knowledge/repos/<key>/` is canonical, approved, revisioned. Nobody edits it directly.
- A space that needs different or extra rules writes an **Amendment**: a small file of
  add/override nodes, pinned to the canonical revision it was written against.
- Effective knowledge = canonical, then amendment applied. Every node carries its origin,
  so a reviewer can see which rules are local exceptions.
- Two spaces touching the same node differently is a **structural conflict**: the gate
  reports `node X defined by space A and space B with different text`. Disjoint changes do
  not collide, so parallel features do not block each other.
- Promotion is explicit: an amendment can be merged into canonical after approval, which
  bumps the revision and lets the amendment expire.
- Exceptions are always recorded with an owner and a reason. That is the difference between
  an opinionated Order and silent divergence.

This keeps one truth, allows parallel work, and makes disagreement visible instead of
hidden in two forked files.

## 4. The two knowledge artifacts

### The Order, in layers

The Order is not one document written after scanning a repo. It is four layers, and an agent
loads only what its stack and scope need:

| Layer | Content | Scope | Built |
| --- | --- | --- | --- |
| L0 Language | idioms, naming, error handling, test conventions for the language | global, all repos of that language | once per language |
| L1 Framework | framework rules, folder conventions, pitfalls, preferred patterns | global, all repos of that framework | once per framework |
| L2 Repository | conventions, good patterns, bad patterns, the ugly that must never repeat, domain index, verify commands | one repo | incrementally, from what work touches |
| L3 Task | the slice relevant to this task, plus any amendment | one space/task | at intake |

- L0 and L1 are reusable knowledge packs: Rust, TypeScript, Python; Datasette, Next.js,
  FastAPI. They are shared, so a new repo of a known stack starts with them already written.
- **L2 is never a full-repo scan, and it is not blocked by the chicken-and-egg problem.**
  The loop is broken with a cheap first scope:

  1. **Scope first, plan later.** From the brief, the agent writes a five-line scope: the
     directories, entry points and tests it expects to touch. It does not plan the whole task.
  2. **Scoped Bible pass.** It inventories only that scope, plus the stack packs, and records
     what it finds as good, bad or ugly, each with a file reference.
  3. **Plan informed by what it found.** The plan is written after this pass, not before.
  4. **Work.** L2 grows only where work actually goes.

  The Bible is cumulative, like a map filled in as you travel. A first task produces a
  provisional L2 for its slice; later tasks widen it. It is never "complete", and nobody
  waits for it to be.
- **Knowledge updates are batched at task close.** Agents do not edit canonical knowledge
  mid-task. At close, the agent appends at most five observations to a separate
  `observations.md` and proposes kernel changes as an amendment. Promotion into the Order
  body or the kernel happens on approval, bumping the revision. During work, an agent loads
  the digest only, so frequent updates never pollute the working context.
- Ugly entries are prohibitions; good entries are preferred patterns with a real example.
- L3 is the digest the agent actually receives: ~40 lines from L2, filtered by its scope.

Approval applies to L2 changes and to L3 exceptions. L0/L1 are reviewed once per stack.

### The Algorithm (graph), local first

Agents build **local subgraphs (5-15 nodes)** for their task, never the repo graph. Accepted
subgraphs merge into the repo graph over time.

Convergence comes from a **kernel**: entities, invariants and an error taxonomy, approved
once and shared. Backend nodes must declare `entity` and `errors`, so two parallel paths
cannot invent different shapes or error codes. Full model, conflict rules and the scoring
metrics are in `docs/GRAPH_MODEL.md`.

The graph is never capped in size; the agent's **working set** is capped at nine nodes.

## 5. Lifecycle

### A. Repository onboarding (once per repo, shared by all spaces)

1. Detect the stack from manifests and attach the L0 language pack and L1 framework pack.
   Known stacks cost nothing to onboard.
2. Inventory only entry points, manifests and test commands. Do not walk the whole repo and
   do not generate a repo graph.
3. The agent drafts the **L2 repository layer**: conventions, good patterns, bad patterns,
   the ugly that must never repeat, domain index, verify commands. It records doubts as
   questions instead of guessing.
4. Human reviews the L2 draft at the review surface; approval freezes `order@sha`.
5. No graph is created here. The kernel is created on the first task that needs it, and
   approved then.

Gate: a task cannot start against an unapproved L2 Order. A repo whose stack is unknown
still gets a minimal L2, marked provisional.

### B. Task intake

1. Brief, then the four-question triage: Quick, Bounded or Feature.
2. Contract: Feature defines types and `flows.md`; Bounded checks; Quick skips.
3. Agent receives a generated TODO skeleton and a compact assignment: Order digest (~40
   lines), contract card (~15 lines), working set (≤9 nodes), scope, acceptance keys.
4. Feature gate: `tsc` or equivalent type check, zero `TBD(`, no collisions.

Gate: registration refuses until `ASSIGNMENT.md` is non-empty; `report_activity` refuses
while the current TODO slice is empty.

### C. Execution

Slices; on a rule change the agent proposes a graph diff, The Algorithm returns the recheck
set, which becomes named TODO items. Children inherit the same shape and preconditions.

### D. Close

Verify at the exact revision; clear recheck or record a waiver; reviewer reads code plus
assignment, TODO and memory; QA handoff for Feature; human accepts and merges.

**Acceptance gate (deterministic):** conflicts 0, duplicates 0, drift 0, feature and
regression tests pass, and the computed score is at least 0.90. The score is code-computed
from counts, never judged by an agent. Formula and counts: `docs/GRAPH_MODEL.md` section 7.

**Knowledge close:** append at most five observations, propose kernel or Order changes as an
amendment, and leave canonical knowledge unchanged until approval.

### E. Learn

Repeated findings become dated observations; approved ones bump the revision; flows changed
without a graph diff fails the next gate.

## 6. TODO syntax

| Flow | Head (fixed) | Middle (free) | Tail (fixed) |
| --- | --- | --- | --- |
| Quick | read the Order section, read the code | implement | verify |
| Bounded | read, contract check | implement | verify, self-review |
| Feature | gate, contract card | slice, verify, slice, verify | recheck set, review, QA handoff |

## 7. Problems and mitigations

| # | Problem | Mitigation |
| --- | --- | --- |
| 1 | Agent-written Order or graph can be wrong | Human approval at the review surface; agent flags doubtful flows |
| 2 | Human review load | Review diffs, small increments, revision hashes |
| 3 | Knowledge goes stale | Revisions pinned per task; drift gate; dated observations |
| 4 | Parallel spaces clash on the same repo | Canonical plus Amendment; structural conflict report; explicit promotion |
| 5 | Context bloat | Digest plus working set; full documents on request |
| 6 | Consistency versus exceptions | Exceptions live in amendments with owner and reason |
| 7 | Multi-agent code collisions | Contracts first; worktrees later; one worktree for the first pilot |
| 8 | Cross-client lock-in | Documents are the interface; MCP and CLI are adapters |
| 9 | Performance | Rust; in-memory graph; SQLite only for registry |
| 10 | Benchmarks tied on output | Measure reuse, style drift, hallucinations caught, rework |

## 8. Pilot

One repo, one client, two sequential agents, no worktrees.

1. Agent A drafts The Order and graph; human approves at the review surface.
2. Agent A completes a small task.
3. Agent B starts with digest + working set + generated TODO only.
4. Measure: time to first correct change, files B opened, style conformance, findings the
   reviewer catches using memory and TODO.

Pass: B reads materially less and matches the Order. Fail: no reuse, or the Order misleads.

## 9. TODO

### Done

| ID | Item |
| --- | --- |
| D1 | Rust tracker: spaces, tasks, agents, approvals, MCP, TUI |
| D2 | Instruction set: PACT, WORKFLOW, DOCS, ENGINEERING, roles |
| D3 | Graph command with deterministic revisions and tests |
| D4 | Benchmark kit, two verified comparisons |
| D5 | V2 architecture spec archived |
| D6 | Ten document templates with front matter, fixed headings and enforced budgets; std-only validator with tests |
| D7 | Knowledge pilot run, with a qualified black-box acceptance gate and a reference-similarity gate |
| D8 | First knowledge-pilot result recorded ([PILOT_RESULTS.md](PILOT_RESULTS.md)) |

### Now 1: templates (blocking everything else)

Every document gets a template with the same front matter (`id`, `type`, `owner`,
`created`, `revision`, `status`, links) and fixed headings: `order.md`, `amendment.md`,
`task.md`, `flows.md`, `assignment.md`, `todo.md`, `memory.md`, `handoff.md`,
`findings.md`, `evidence.md`. Plus the structure validator that fails a document missing a
required heading.

### Now 2: registry and knowledge

1. Registry tables for repos, Order/graph revisions, space amendments, stack packs.
2. Repository key normalization and stack detection from manifests.
3. `knowledge` lookup: given a repo, return L0/L1 packs, L2 revision, or "absent".
4. Kernel schema (entity, invariants, error taxonomy) and its approval command.
5. Graph score computation (coverage, conformance, convergence, adherence, drift).

### Now 3: generation and review

1. Inventory command (deterministic facts).
2. Triage-to-TODO generator.
3. Working-set selector (≤9 nodes).
4. Review surface: show draft diff, approve or reject, freeze revision.

### Next

1. **Knowledge update experiment:** extend the Order to cover the row-key subsystem, then run
   one agent with it and one without on the same follow-up task. This tests whether updating
   knowledge is what produces convergence.
2. Drift gate: flows changed without a graph change fails the next gate.
3. Reviewer prompt that consumes assignment, TODO and memory.

### Later

MCP workflow tools; The Vault and worktrees; acceptance and merge records; multi-repo.

## 10. Naming

| Concept | Name |
| --- | --- |
| Repo bible | **The Order** |
| Space-level overlay | **The Amendment** |
| Graph and recheck | **The Algorithm** |
| Canonical contracts | **The Vault** |
| Instruction templates | **The Founders** |
| Language and framework knowledge packs (L0, L1) | **The Manuals** |
| Evidence and transcripts | **The Archive** |
| Constitution | The Pact |
| Control plane | Bernard |
