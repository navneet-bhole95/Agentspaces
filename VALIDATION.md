# Native prototype validation

**Status: Linux native E2E passed; supervisor review pending.** This is validation of the current prototype only. The dashboard-style UI has not been accepted as the requested Prowl-like IDE design.

## Scope and result

The optimized Tauri 2 executable was driven through its actual Linux native window and WebKit runtime using `tauri-driver`, WebKitWebDriver and Xvfb. The final run used a coherent Debian userspace launched under host bubblewrap, with the outer Linux host providing user namespaces. It did not use the nested Docker runtime that blocked Codex's proc mount. The CLI kept `--sandbox read-only`; the successful run used no sandbox bypass or privileged container.

The final run recorded **14 passed, 0 blocked, 0 failed** in [`artifacts/native-e2e.json`](artifacts/native-e2e.json), with console output in [`artifacts/native-e2e-host-final.log`](artifacts/native-e2e-host-final.log). It started Codex CLI 0.163.0 through the app, read a fixture repository's `README.md`, and returned the expected `AGENTSPACES_NATIVE_SMOKE_20261023` marker. A later `touch agentspaces-readonly-denial-probe.txt` attempt returned `Read-only file system`; the probe file was absent. These observations verify Codex's native read-only sandbox behavior in this Linux test environment. They do not establish AgentSpaces production OS containment or general protection against hostile processes.

The same run verified native close/reopen persistence, explicit cancellation, rejection of duplicate active launch, and rejection of repeat cancellation after a terminal state. Exact Codex session records are in [`artifacts/codex-session.json`](artifacts/codex-session.json) and [`artifacts/codex-readonly-denial.json`](artifacts/codex-readonly-denial.json). These logs contain fixture content and should be treated as local test artifacts.

## What passed

- The native window opened with fresh local data; the workspace restored after the window was closed and reopened.
- UI flows created a space, registered two fixture Git repositories, and created a task with two distinct task-owned Git worktrees.
- Invalid task creation and duplicate task bindings left no leaked worktree or branch. Canonical repository-path deduplication worked.
- A Codex agent record was created; blank assignment and stale/repeat approval decisions were rejected. The current approval flow is governance state, not a file-access boundary.
- A human edit in one task worktree appeared in the per-repository diff while its source repository remained clean.
- Codex capability/login detection succeeded. A real read-only Codex command returned the expected marker. A requested write was rejected by the CLI sandbox with a read-only filesystem error, and no probe file appeared.
- A real Codex session was cancelled; duplicate active launch and repeat cancellation were rejected.

The native-window screenshots are under [`artifacts/screenshots/`](artifacts/screenshots/). Screenshot 08 shows the actual live Codex read result; screenshot 09 shows the restored workspace. The test-runner output and screenshots are bundled in [`artifacts/native-validation-evidence.zip`](artifacts/native-validation-evidence.zip), which includes selected files only and does not contain `artifacts/private/`.

The earlier nested-container run is retained separately in [`artifacts/native-e2e-container.json`](artifacts/native-e2e-container.json) and [`artifacts/screenshots-container/`](artifacts/screenshots-container/). Its live Codex read was blocked because Docker could not mount `/proc` for bubblewrap. This does not alter the final host-native result.

## Product and platform limits

This prototype exposes task, repository/worktree, agent-session, diff and approval views. It does not implement the full IDE model in `UX_PRODUCT_SPEC.md`: there is no code editor, file tree, integrated terminal/PTY, global attention inbox, or complete product and architecture context flow. The user rejected the current dashboard-style UI and requested Prowl-like code-first IDE models; those designs remain separate and pending approval. These screenshots are runtime evidence, not UX acceptance.

This was an x86_64 Linux run. There was no Windows or macOS test, installer build, performance or scale measurement, production containment evaluation, autonomous write flow, protected-file enforcement, automatic integration, or background session survival test. Approval records are governance state only. Claude was not tested in this final host-native run because its executable was unavailable there; no Claude inference claim is made.

## Reproduction

On Linux with Tauri 2 prerequisites, Bun, Rust, Git, WebKitWebDriver, `tauri-driver`, an X display, Selenium, and authenticated Codex CLI:

```sh
cd native-prototype
bun install --frozen-lockfile
bun run check
bun run build:ui
cd src-tauri
cargo test
cargo build --release --features tauri/custom-protocol
cd ..
```

Start `tauri-driver` with dedicated fresh `AGENTSPACES_DATA` and `AGENTSPACES_WORKTREES` directories, and set `CODEX_HOME` to the authenticated CLI home. Then run the suite against the release binary:

```sh
AGENTSPACES_TEST_BINARY="$PWD/src-tauri/target/release/agentspaces" python3 tests/native_e2e.py
```

The Codex CLI's native read-only sandbox must be able to perform its required namespace and mount operations. Do not disable or bypass the sandbox. If the host denies those operations, the live read/write-policy assertions cannot pass.

## Optimized Linux executable

The validated release executable is x86_64 Linux, 15,071,960 bytes, SHA-256 `7e9d37ea34f1dd58089d7bcecb340e0c6e20efe59a07d2c27ac3b8245f664a3c`. The standalone archive is [`artifacts/downloads/agentspaces-linux-x86_64.tar.gz`](artifacts/downloads/agentspaces-linux-x86_64.tar.gz). It contains the executable and runtime notes; it is not an installer and relies on system WebKitGTK/Tauri libraries.
