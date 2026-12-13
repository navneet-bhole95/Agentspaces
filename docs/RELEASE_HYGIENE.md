# Release hygiene review

14 December 2026, on `release/v1` before distribution. Scope: inherited
historical artifacts, older graph-handoff material and private paths.

## Removed from the release source (59 files; git history preserves all)

| Removed | Reason |
|---|---|
| `docs/SCRATCHPAD.md` | Internal research notes containing a private machine path. |
| `docs/agent-runs/` (20+ files) | Internal agent-run transcripts and handoffs with the developer's name and machine-specific absolute paths. |
| `docs/agent_spaces_v2_deterministic_ai_workflows_chat.md` | A pasted conversation log, not product material. |
| `docs/CONVERSATION_RECORD.md`, `docs/CHECKPOINT.md`, `docs/CODEX_START_HERE.md` | Internal session working records from earlier development. |
| `prototype/` (26 files) | The abandoned Tauri desktop scaffold. The docs already stated "the historical Tauri source was removed from the current application tree"; this removes the remaining scaffold from the release source. |

References in `docs/README.md`, `docs/CONTEXT.md`,
`docs/CLI_IMPLEMENTATION_PLAN.md` and `docs/code-guide/01-architecture.md`
were updated to point at git history instead.

## Reviewed and kept, with reasons

| Kept | Reason |
|---|---|
| `artifacts/` (37 files) | Curated validation evidence referenced by `docs/VALIDATION.md`: fixture content only, no private paths, deliberately selected (the ZIP explicitly excludes `artifacts/private/`). |
| `docs/GRAPH_MODEL.md`, `GRAPH_PILOT_BENCHMARK.md`, `PILOT_RESULTS.md` | Canonical records referenced by `docs/CONTEXT.md` and `docs/README.md` for the deferred-but-implemented graph command. V1 defers the graph/learning features; the docs are clearly marked as such and stay as roadmap records. |
| `docs/ARCHITECTURE_REVIEW.md` | A historical review record that names now-removed files as its *review inputs*. Its text describes what was read at review time and is left accurate as history. |
| `design/`, `templates/`, `instructions/`, `skills/` | Product design and document-template material referenced by `AGENTS.md` and the docs index. |

## Verification

- `git grep -i` for the developer account name over the staged tree:
  **zero matches** (was 5 files).
- No tracked file links to a removed path except the intentional historical
  mention in `docs/ARCHITECTURE_REVIEW.md`.
- Rust suite unaffected (docs and prototype only); `cargo test --locked` was
  green at this branch's base and no source files changed.
