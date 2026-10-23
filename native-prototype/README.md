# AgentSpaces — native desktop prototype

Tauri 2 + Rust + SQLite + React/TypeScript + Bun. Prototype work lives on `prototype/native-cli-validation`; the imported handoff remains on `main`.

## Run

Install Rust, Bun, Git and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/). On Debian Linux the native build requires `build-essential pkg-config libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev`.

```sh
bun install --frozen-lockfile
bun run check
bun run desktop:dev
```

For an optimized executable with embedded frontend assets:

```sh
bun run build:ui
cd src-tauri
cargo build --release --features tauri/custom-protocol
./target/release/agentspaces
```

The built app uses the system WebView; Bun is development tooling and is not a production server. Installer bundling remains disabled. A browser-only `bun run dev:ui` preview cannot perform native commands and is not equivalent to the desktop app.

## Main flows

1. Create a space.
2. Register existing local Git repositories. Paths are canonicalized and deduplicated globally.
3. Create a task and choose one or more repositories. Each gets a separate task-owned worktree and branch.
4. Add a Codex or Claude agent. Open **Runtimes & diagnostics** to inspect installed versions and login detection.
5. Start a **read-only inspection** with an assignment and selected task repository. Watch captured runtime events under **Agent sessions**; stop an active session with **Stop session**.
6. Inspect actual per-repository Git diffs, revision-bound approval records and durable activity. Reopen the app to restore persisted records.

## CLI authentication

Install the vendor CLI on the same host, make it available on `PATH`, and authenticate independently of GitHub:

```sh
codex login
# or: codex login --device-auth
claude auth login
```

Use the vendor's supported secret configuration for API-key authentication; never commit credentials. Local login detection is not a provider connectivity test. A provider can reject expired or invalid credentials on launch; the app records this as a failed session, with the actual error.

Codex requests its native **read-only** sandbox and JSON events. Claude requires a version supporting `--restricted`, `--tools` and `--strict-mcp-config`; it runs with only `Read,Glob,Grep`, `dontAsk` permissions and no permission bypass. Unsupported or unauthenticated runtimes reject launch. Claude's real inference needs its own authenticated account; it is not tested by substituting Codex responses.

## Bounds and lifecycle

- App-owned CLI processes, at most one active session per agent, 180-second turn timeout.
- Captured stdout/stderr tail bounded to 128 KiB per session; session list limited to 30 and activity to 200 records. The console formats vendor JSON; original captured output remains persisted.
- Cancellation and normal app exit terminate the process group on Unix. Windows uses `taskkill /T /F` but has not been validated here. Stop is forced termination, not a vendor pause/resume protocol.
- In-flight persisted sessions are marked interrupted on restart; nothing is automatically resumed or relabeled as completed.
- Data defaults to `~/.agentspaces`; override with `AGENTSPACES_DATA`. Worktrees default to the OS temporary directory under `agentspaces-worktrees`; override with `AGENTSPACES_WORKTREES` for a durable location.

## Prototype limits

Read-only sessions only. No agent file writes, CLI-native interactive approval mediation, automatic commits/merges, editor, PTY, LSP, background survival, or production OS containment backend. Governance approvals are revision-bound human records; they do not enforce CLI file access. Vendor-native restrictions are not an AgentSpaces sandbox. Runtime transcripts may include repository content; use trusted repositories and protect the local data directory. Full crash containment, concurrent app instances and detached/uncooperative subprocesses are not guaranteed.

Linux native testing is documented in [../VALIDATION.md](../VALIDATION.md). macOS and Windows builds, installer packaging and performance at scale remain unverified.

## Tests

```sh
bun run check
bun run build:ui
cd src-tauri && cargo test
```

The native test in `tests/native_e2e.py` uses Selenium **only as a test driver** for the actual Tauri/WebKit process. It needs `tauri-driver`, `WebKitWebDriver`, a display (Xvfb works), `python3-selenium`, Git and the CLI binaries. Start `tauri-driver` with dedicated `AGENTSPACES_DATA` and `AGENTSPACES_WORKTREES` directories under `artifacts/private/` in the repository root. Then run:

```sh
# From native-prototype/, with tauri-driver on localhost:4444:
python3 tests/native_e2e.py
# Test a release executable:
AGENTSPACES_TEST_BINARY="$PWD/src-tauri/target/release/agentspaces" python3 tests/native_e2e.py
```

Use a fresh, dedicated test data directory for each run. `ALLOW_AUTH_FAILURE=1` allows the suite to finish lifecycle/persistence checks when the real provider returns an authentication error; live inference is then recorded as **blocked**, never passed. Test fixtures and any login credentials stay in ignored `artifacts/private/`; public evidence and screenshots are in `artifacts/`.
