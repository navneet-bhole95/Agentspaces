# AgentSpaces documentation

This is the entry point for the canonical product, architecture, decision, implementation, and validation records. The project `README.md` remains at the repository root as a short repository landing page.

If you are learning how the code works, start with the [code reading guide](code-guide/README.md). It maps the active terminal CLI to source and tests and separates it from the earlier Tauri experiment and future product proposals.

## Current direction (read first)

For day-to-day use, follow [Using AgentSpaces](USING_AGENTSPACES.md). It describes the current CLI separately from the plans below.

These supersede the historical material below:

1. [CONTEXT.md](CONTEXT.md) — what AgentSpaces is for, the decisions taken, the value model,
   the shutdown rule, and where everything else lives. **Start here after any context loss.**
2. [V2_PLAN.md](V2_PLAN.md) — lifecycle, artifacts, layering, the TODO sequence.
3. [GRAPH_MODEL.md](GRAPH_MODEL.md) — the graph schema, the kernel, conflict rules, the
   deterministic score and its gates.
4. [GRAPH_PILOT_BENCHMARK.md](GRAPH_PILOT_BENCHMARK.md) — how the knowledge layer is judged.
5. [PILOT_RESULTS.md](PILOT_RESULTS.md) — what the first knowledge pilot actually showed.
6. [Document templates](../templates/README.md) — front matter, required headings, budgets.

## Start here

The [terminal product specification](CLI_PRODUCT_SPEC.md) defines Bernard as a tracker for native coding clients. The [CLI architecture proposal](CLI_ARCHITECTURE.md) defines the Rust layout and SQLite schema for review before coding. The [terminal implementation plan](CLI_IMPLEMENTATION_PLAN.md) sets delivery and platform verification checkpoints. See the [terminal workflows](../design/terminal/WORKFLOWS.md) and the [runtime PACT](../instructions/PACT.md) for startup and file-writing rules.

The records below describe the earlier native prototype and its evidence.

1. [Historical architecture review](ARCHITECTURE_REVIEW.md) of the earlier Tauri Control Plane experiment. It does not describe the active CLI implementation.
2. [Historical desktop implementation plan](IMPLEMENTATION_PLAN.md) and its Windows baseline checks.
3. [Product experience specification](UX_PRODUCT_SPEC.md), the historical product baseline, read with current user steering.
4. [Architecture specification](ARCHITECTURE.md), historical planning material rather than a statement of current implementation; use the code-reading guide for the active CLI.
5. [Decision log](DECISIONS.md).
6. [Module design](MODULE_DESIGN.md), a proposal unless a decision says otherwise.
7. [PACT](PACT.md).
8. [Native prototype validation evidence](VALIDATION.md), limited to its documented Linux read-only scenario.

## Supporting material

- [Session workspace plan](SESSION_WORKSPACE_PLAN.md)

- [IDE design models and proposals](../design/ide-model/README.md)
- [Earlier native experiment validation](VALIDATION.md), retained as historical evidence; the Tauri implementation is not included in this tree.

The canonical documents above were moved from the repository root. Internal working records (scratchpad, conversation records, agent-run transcripts, the historical chat log and the Tauri prototype scaffold) were removed from the release source; git history preserves them. Design proposals remain under `design/`, and curated validation evidence under `artifacts/`.
