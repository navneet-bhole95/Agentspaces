# implementation — assignment

Review and fix the existing native runtime within this read-only prototype scope. Own Rust source fixes and focused Rust tests. Coordinate build freeze with E2E. Report changes, exact checks, risks and blockers to supervisor; do not claim acceptance or publish.

Current assignment: inspect and implement the minimal backend-first Control Plane and parent-child MCP messaging slice after reconciling the cloud transfer patch. Running recipients may cooperatively poll messages through their authenticated MCP bridge at safe boundaries. Child `submit_result` must remain distinct from the exact assigned parent's QA acceptance/decision; sessions must be stoppable. UI work is deferred until the backend path is established. Keep changes within the existing crate unless exact patch review shows otherwise; no architecture-baseline promotion or subdelegation.

Read `../HANDOFF.md` and its direct authoritative references. Current user steering is authoritative. Scope and baseline provenance are pinned in `../context-manifest.json`.
