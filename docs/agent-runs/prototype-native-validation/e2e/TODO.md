# e2e — TODO

- [x] Validate the actual Linux Tauri window through space/repository/task/worktree/approval/diff/diagnostics flows.
- [x] Inspect native-window screenshots and preserve actual artifacts.
- [x] Diagnose nested-container namespace/proc-mount limits without bypassing the Codex sandbox.
- [x] Run real Codex read-only file read through the native app and verify expected marker.
- [x] Attempt an actual write through the native app; verify explicit read-only filesystem denial and absent file.
- [x] Verify cancellation, duplicate active launch guard, repeat cancellation guard and close/reopen persistence.
- [x] Finalize `VALIDATION.md`, selected screenshot/evidence ZIP, and optimized Linux executable archive.
- [x] Send final evidence summary to root; wait for independent review and correction requests.
- [x] Review the emerging `SCREEN_MAP.md` against UX and architecture coverage; send read-only findings to ui-model and root.
- [x] Record the screen-map review and completed 14/14 runtime proof in operational checkpoint.
- [x] Inspect the complete 10-destination static visual model; verify reachability, toggles/context, tree hierarchy/filter, content labels, live asset loading and layout at both target viewports; report defects without edits.
- [x] Mark the v2/v3 visual models superseded/not accepted after user steering; do not package or claim their screenshots as final design evidence.
- [x] Review the agent-collaboration protocol proposal for lifecycle, capability honesty, authority and context boundaries.
- [x] Independently review the frozen v4 right-side native CLI terminal + agent/session selector model; verify all destinations, Task/agent state, truthful no-PTY scope, actual asset loading, screenshots, and both viewports.
- [x] Recheck the collaboration proposal's explicit parent QA-decision action, exact scope, separate durable event and authorization after the architecture owner update.
- [x] Independently recheck task-scoped Source Control views, file-to-diff selection, task-derived status footer, viewport fit and refreshed screenshot/package contents.
- [x] Audit Windows checkout, direct native build/test commands, available tools, WebView2, and referenced cloud-transfer patch presence.
- [x] Provision Bun, Rust/Cargo, Visual Studio C++ Build Tools + Windows SDK; fetch locked Rust dependencies in isolated cache.
- [x] Run Windows `bun run check` and `bun run build:ui`.
- [ ] Await implementation source freeze; then run Windows Rust tests, native build and actual desktop launch; capture and inspect native screenshots.
- [ ] Install matching Edge Driver, `tauri-driver`, and Python Selenium; run Windows native E2E and clearly label any CLI/auth blockers.
- [ ] Verify collaboration authorization boundaries in source/tests: same-Task parent→child only; forged sender and stale/revoked session rejection; bounded polling/idempotent retry; result revision + exact-parent QA; cancellation/exit races; separation from Task acceptance, protected approvals and integration.

- [x] Final Windows `bun run check` + `bun run build:ui` after empty-Task Launch guard.
- [x] Final Windows `cargo fmt --all -- --check` and `cargo test --locked` (implementation: 22/22).
- [x] Final Windows release build with `tauri/custom-protocol`; launch rebuilt native Tauri app against isolated test data.
- [x] Verify empty Pilot Task launch is disabled with explanation and save screenshot.
- [x] Attempt actual app-launched Codex/MCP poll under per-server bridge allowlist; record exact native block and do not bypass policy.
- [ ] Verify successful live MCP tool call, human-message delivery/ack, result submission and parent QA; blocked because final native `git.exe` failed startup with 0xc000012d.
- [ ] Diagnose/resolve Windows Git process startup failure and repeat native session without approval/sandbox policy weakening.
- [ ] Install matching EdgeDriver + `tauri-driver` + Python Selenium and run automated Windows E2E, if feasible after native startup issue.

- [x] Wait for Session workspace frontend freeze and record final bundle identity.
- [x] Build Windows release exe from frozen UI/source with the isolated offline Cargo cache and launch against isolated fixture data.
- [ ] Capture actual native Session workspace screenshot; blocked by Windows Computer Use monitor capture API (`0x80070057`) after one refreshed retry.
- [ ] Verify parent/child tree, selected session/output/messages, parent review/QA, and responsive layout through native UI; blocked by native input/capture API. Root preparing a separate browser fixture preview.
- [ ] Re-run visual checks and existing actions once native capture/input is available.

- [x] Verify corrected Space → Task → Agent flow in a mocked-IPC browser fixture: Task creation, inline repo registration, attach_task_repositories, Task-scoped root/child agents, task/Space switching and restored context.
- [x] Verify desktop (1440×900) and laptop (1024×768) layouts have no horizontal overflow; save labeled browser-fixture screenshots and JSON results.
- [ ] Native visual/control verification remains open; native capture error persists, and browser fixture evidence is explicitly not native.
