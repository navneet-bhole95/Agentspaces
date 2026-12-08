# AgentSpaces documentation

This is the entry point for the canonical product, architecture, decision, implementation, and validation records. The project `README.md` remains at the repository root as a short repository landing page.

If you are learning how the code works, start with the [code reading guide](code-guide/README.md). It maps the active terminal CLI to source and tests and separates it from the earlier Tauri experiment and future product proposals.

## Start here

The [terminal product specification](CLI_PRODUCT_SPEC.md) defines Bernard as a tracker for native coding clients. The [CLI architecture proposal](CLI_ARCHITECTURE.md) defines the Rust layout and SQLite schema for review before coding. The [terminal implementation plan](CLI_IMPLEMENTATION_PLAN.md) sets delivery and platform verification checkpoints. See the [terminal workflows](../design/terminal/WORKFLOWS.md) and the [runtime PACT](../instructions/PACT.md) for startup and file-writing rules. The [scratchpad](SCRATCHPAD.md) holds research and earlier proposals.

The records below describe the earlier native prototype and its evidence.

1. [Codex handoff and reading order](CODEX_START_HERE.md) for project constraints and source authority.
2. [Historical architecture review](ARCHITECTURE_REVIEW.md) of the earlier Tauri Control Plane experiment. It does not describe the active CLI implementation.
3. [Historical desktop implementation plan](IMPLEMENTATION_PLAN.md) and its Windows baseline checks.
4. [Product experience specification](UX_PRODUCT_SPEC.md), the historical product baseline, read with current user steering.
5. [Architecture specification](ARCHITECTURE.md), historical planning material rather than a statement of current implementation; use the code-reading guide for the active CLI.
6. [Decision log](DECISIONS.md).
7. [Module design](MODULE_DESIGN.md), a proposal unless a decision says otherwise.
8. [PACT](PACT.md).
9. [Planning checkpoint](CHECKPOINT.md), historical planning chronology.
10. [Conversation record](CONVERSATION_RECORD.md).
11. [Native prototype validation evidence](VALIDATION.md), limited to its documented Linux read-only scenario.

## Supporting material

- [Session workspace plan](SESSION_WORKSPACE_PLAN.md)

- [Agent run records](agent-runs/)
- [IDE design models and proposals](../design/ide-model/README.md)
- [Earlier native experiment validation](VALIDATION.md), retained as historical evidence; the Tauri implementation is not included in this tree.

The canonical documents above were moved from the repository root; historical content is preserved. `agent-runs/` contains operational records from earlier development; design proposals remain under `design/`. The historical Tauri source was removed from the current application tree.
