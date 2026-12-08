# e2e — checkpoint

Status: native Linux runtime validation, screen-map coverage review, final v4 visual-model review, and bounded collaboration-proposal review are complete.

## Native runtime proof

Final host-native Linux E2E run: **14 passed, 0 blocked, 0 failed**. The real Tauri app executed a Codex read-only fixture-file read and returned the expected marker. A requested write was denied with `Read-only file system`, and the file remained absent. Cancellation, duplicate-launch guard, repeat-cancel guard, and native close/reopen persistence passed. Details and limitations are recorded in `VALIDATION.md`; selected evidence is under `artifacts/`.

## Current visual-model review

The current v4 static model matches the latest requested shape: fixed Space per window, Tasks within it, editor-centered work surface, and one right native-CLI-shaped terminal with a Task-scoped agent/session selector. It has no chat composer and no duplicate bottom terminal. The label says the sample has no PTY and sends no command. This is a design model, not actual terminal behavior or design approval.

Independent actual-HTTP browser checks: all **10/10 destinations** rendered; all **10/10 screenshot assets** loaded; **7/7 interaction groups** passed; and **20/20** route/viewport layout checks passed at 1600×1000 and 1280×820 with no global/screen overflow or JavaScript errors. Checks covered fixed-space copy, per-Task selector persistence, unassigned-Task empty state, Agent Tree collapse/expand and selector synchronization, right-dock hide/show retention, and terminal capability honesty. The Explorer screenshot was refreshed with the full fixed-Space label unobscured. Evidence: `design/ide-model/review/V4_FINAL_REVIEW.md`, `http_review_v4.py`, `http_review_v4.json`, and `contact-sheet-v4-final.jpg`. Current-only package: `design/ide-model/ide-model-review-v4.zip`, containing ten v4 screenshots.

Targeted Source Control recheck: all three Tasks × Changes/Reviews/Integration passed. Repo status/outcomes and review context stay Task-scoped; selecting a file updates its row and unified diff; the persistent branch/repo-count footer follows the selected Task; worktree details stay collapsed as secondary context. Right agent selector and session remain tied to the selected Task. Both viewports pass. Evidence: `design/ide-model/review/source_control_review.py` and `source_control_review.json`; screenshot: `design/ide-model/screenshots/v4/03-source-control.png`.

The v2 dashboard and v3 custom-chat model are superseded and not accepted. Do not present their review or screenshots as the current design result.

## Collaboration proposal review

The latest `design/ide-model/AGENT_COLLABORATION.md` passes the bounded proposal review. It defines three logical parts (UI, embedded app-wide Control Plane/global registry, and communication/QA inside the Control Plane), a default empty Pilot Task per Space, Task-bound agent creation/global identity, Task-scoped terminal selection, parent-child report/request/reply, explicit persistence/recovery, and honest proposal-only status.

The QA decision gap was closed with parent-only `record_qa_decision`, scoped to the exact child assignment/report/revision and expected review revision, requiring rationale/evidence, rejecting self-review/unrelated/stale scope, and appending a separate QA decision record/event. QA outcome, child-message completion, Task acceptance, protected approval, and integration remain distinct. The bridge/scheduler/context compiler are still unimplemented; per-CLI bridge, capability secrecy/replay protection, and bounded scheduling are implementation gates. Full review: `design/ide-model/review/AGENT_COLLABORATION_REVIEW.md` and `V4_FINAL_REVIEW.md`.

No macOS/Windows, production containment, Claude inference, installer, background continuation, or scale claims are made.

## Windows continuation audit (2026-10-31)

Status: Windows prerequisite setup and frontend baseline checks are complete; native build/test awaits implementation source freeze.

The official Bun/Rust/MSVC prerequisites are provisioned. Windows `bun run check` and `bun run build:ui` passed. Locked Cargo dependencies were fetched into the isolated workspace cache. A Windows release build completed exit 0 from the first frozen Rust source; it emitted four dead-code warnings and is to be repeated once after implementation's formatting cleanup and final frontend bundle refresh. Supervisor's frozen suite passed 21/21. The matching EdgeDriver endpoint fails DNS even in network-enabled execution, and no Python runtime/tauri-driver is available; root will use the authorized Computer Use workflow for native UI inspection. No final rebuilt app launch/screenshot exists yet. See `MEMORY.md` for exact evidence. The supervisor-referenced cloud patch `/workspace/agentspaces-prototype-wip.patch` remains unavailable in this checkout and was not found by repository/docs/history search; no reconstruction attempted.

## Windows native continuation (2026-10-31, final-source pass)

Status: Windows frontend checks/build and frozen Rust suite passed; final release binary launched in the actual Tauri/WebView2 desktop window. The rebuilt UI correctly disables Launch for the empty Pilot Task and explains that a repository must be connected first. Screenshot: `artifacts/windows-native-empty-pilot-final.png`.

Final source verification reported by implementation: `cargo fmt --all -- --check` passed and `cargo test --locked` passed 22/22. E2E rebuilt the release binary after the final UI/runtime changes with `cargo build --locked --release --features tauri/custom-protocol` (exit 0; incremental 11.57s). `bun run check` and `bun run build:ui` passed after the empty-Task readiness change. Build log: `artifacts/windows-cargo-build-release-final.log`.

Actual native app launch and fixture repo/worktree/task/agent creation were exercised. A prior Codex session connected and began a turn; its PowerShell shell-snapshot warning and a blocked repository read were observed. An older binary showed a blank console popup (`artifacts/windows-native-cli-console-popup.png`). On the final build, no separate console window was visible in app inventory during session startup, but a real Windows modal appeared: `git.exe - Application Error`, “The application was unable to start correctly (0xc000012d. Click OK to close the application.” Evidence: `artifacts/windows-native-git-launch-error.png`. The latest session remained at “Process started. Waiting for runtime output…” and UI status Running; `Get-Process codex` found no Codex process. Treat runtime/MCP result as blocked before tool proof, not as a pass. A final UI MCP `poll_messages` attempt after per-server config did not return a tool result. Do not change approval/sandbox policy to force it.

The earlier MCP attempt before the per-server explicit allowlist did connect and advertise tools, but the CLI blocked `poll_messages` because it required approval while approval policy was `never`; no inbox contents or acknowledgement were produced. Provider readiness is separate and was proved by the supervisor's isolated no-tool probe. EdgeDriver/tauri-driver/Python were not installed: the official EdgeDriver endpoint failed DNS even after network escalation; manual native UI was used instead. No credentials were read or copied, and no product source was edited by E2E.

The shared cloud patch `/workspace/agentspaces-prototype-wip.patch` remains unavailable locally; no reconstruction was attempted.

## Session workspace desktop verification (2026-11-11)

Frontend owner froze the Session workspace UI and reported `bun run check`/`bun run build:ui` passed. Frozen bundle SHA-256: `157CCFEE44C3AB4204776A8F1D56F11F12FF7A618D4D13796609979D9B20F233` (2026-11-11 12:25:40 UTC). The implementation reports a three-column Sessions view with parent-first assignment tree, center Output/Messages, separate Submitted results/Parent QA rail, and stacking below 1200px. Messages remain available before sessions launch.

Windows release build from `native-prototype/src-tauri` succeeded: `cargo build --locked --release --features tauri/custom-protocol`, using `CARGO_NET_OFFLINE=true` and the previously populated root `artifacts/private/cargo-home`; final output was `Finished release profile [optimized] target(s) in 1m 42s`, exit 0. An initial invocation pointed at the nested `src-tauri/artifacts` cache and stalled updating the crates.io index; it was stopped and rerun with the correct isolated root cache. The release exe launched successfully (PID 29108) with the prior isolated data/worktrees.

The app accessibility tree was readable and showed the persisted Windows MCP integration Task and two agent assignments, but was on Overview. The native screenshot attempt failed with `IGraphicsCaptureItemInterop.CreateForMonitor failed: Could not capture the given monitor. (0x80070057)`. `sky.activate_window` failed with `failed to activate captured window`, and a click attempt failed with `coordinate input geometry is unavailable`. After refreshing app/window selection and retrying capture once, Computer Use recovery guidance required stopping. No Session workspace screenshot, visual inspection, responsive check, or native interaction test was completed in this pass. Do not substitute prior October screenshots or static design screenshots as current native acceptance evidence. Root is preparing a browser fixture preview fallback.

## Space → Task → Agent hierarchy fixture QA (2026-11-11)

Frontend owner froze the corrected hierarchy UI and refreshed `dist`. E2E reran `bun run check` (exit 0) and `bun run build:ui` (exit 0; 36 modules, 0.47 MB main bundle). Native capture remains unavailable from the earlier `0x80070057` host monitor error; this check used a browser fixture loading the current production bundle with a mocked Tauri IPC API. It is browser interaction evidence, not native desktop or backend integration proof.

The Playwright fixture passed the Space/Task journey: the Space task list showed Tasks without agent rows; selecting a Task showed only its repository and parent/child agents; inline repository registration preserved the Task title and selected the new repo; `create_task` received Workbench, Task Gamma and two selected repo IDs; `attach_task_repositories` received the created Task ID and a third repo ID; `create_agent` and `delegate_agent` stayed scoped to Task Gamma and its parent. A fixture launch displayed output and allowed a Task-specific message draft. Switching Tasks hid Gamma’s repos/agents and cleared its session/draft view; switching Space reset Task selection and showed only that Space’s Tasks; returning restored Gamma’s three repos and agent tree. No browser/page errors occurred.

Responsive layout assertions passed without horizontal overflow at 1440×900 (three-column session workspace) and 1024×768 (two-column workspace, review rail below). Results and screenshots: `artifacts/session-hierarchy-browser-fixture-results.json`; `artifacts/session-hierarchy-space-task-list-browser-fixture.png`; `artifacts/session-hierarchy-task-detail-browser-fixture.png`; `artifacts/session-hierarchy-created-task-browser-fixture.png`; `artifacts/session-hierarchy-operations-space-browser-fixture.png`; `artifacts/session-hierarchy-task-detail-laptop-browser-fixture.png`. Harness: ignored `artifacts/private/session-workspace-flow/flow-test.mjs`, which uses mocked Tauri state and does not alter product files.
