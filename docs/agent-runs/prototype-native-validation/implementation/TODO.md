# implementation — TODO

- [x] Review runtime lifecycle, atomic approval resolution, and worktree rollback paths.
- [x] Apply focused fixes in `src-tauri/src/lib.rs` and `src-tauri/src/runtime.rs`.
- [x] Run Rust unit/doc tests (5 unit tests passed) and release build with `tauri/custom-protocol`.
- [x] Apply formatting-only cleanup in `build.rs` and `main.rs`; crate-wide `cargo fmt --check`, Rust tests, and release rebuild pass.
- [x] Coordinate E2E build freeze and report tester findings; retain explicit evidence for the nested Docker sandbox limitation.
- [x] Verify an outer-host read-only Codex file read and denied hostile write in a disposable fixture.
- [x] Build and smoke-test the coherent native-rootfs wrapper; launch the Tauri release app under Xvfb without modifying host system files.
- [ ] Record tester's host-native E2E evidence and unresolved limitations, then hand back to supervisor.
- [x] Write the nonbinding agent-collaboration proposal requested by the supervisor; distinguish tested prototype capabilities from future delivery options and list human approval questions.
- [ ] Obtain and inspect `/workspace/agentspaces-prototype-wip.patch`; reconcile any transferred edits before overlapping implementation.
- [x] Relocate canonical project docs to `docs/`, update local links and provenance paths, and retain the baseline hashes.
- [ ] Implement the minimal Control Plane plus MCP messaging service after cloud patch review.
- [ ] Verify cooperative running-session polling, explicit child result submission, exact-parent QA decision separation, and session stop behavior.
