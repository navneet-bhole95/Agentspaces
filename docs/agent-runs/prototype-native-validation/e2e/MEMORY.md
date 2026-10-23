# e2e — operational memory

Initialized by supervisor. Scope: actual native prototype validation, Codex-only live inference, separate prototype branch. Read `../HANDOFF.md` before continuing. No production security or cross-platform claims.

## Final observations (2026-10-23)

- The final Linux x86_64 Tauri E2E run completed **14 passed, 0 blocked, 0 failed**. It used the optimized release binary, a real native Tauri/WebKit window, a host-native coherent Debian rootfs under bubblewrap, and fresh isolated test data, fixture repositories and worktrees under `artifacts/private/host-native/e2e-proxy4-*`.
- The isolated authenticated Codex home was selected through `CODEX_HOME`; credential files were never read or copied. Codex CLI 0.163.0 was detected. The app launched real Codex with `--sandbox read-only`; the CLI read fixture `README.md` and returned marker `AGENTSPACES_NATIVE_SMOKE_20261023` in a structured `command_execution` event with exit code zero.
- A second app-launched `touch agentspaces-readonly-denial-probe.txt` attempt completed with the CLI message `Read-only file system`; the probe file was absent. The CLI emits an `agent_message` rather than a `command_execution` event when OS sandbox setup rejects a command before execution. The test therefore asserts the explicit OS denial and independent file absence.
- Real Codex cancellation, duplicate active launch rejection, repeat cancel rejection, and close/reopen workspace/session/approval persistence passed.
- The final host-native rootfs did not include the Claude executable. Its launch was explicitly rejected as unavailable; no Claude authentication or inference result is claimed for this final run.
- The first host-rootfs attempt failed backend routing because bwrap omitted the host proxy environment. That run is preserved as `artifacts/native-e2e-host-proxy-failure.*`; implementation added conditional proxy/CA forwarding. The initial nested Docker attempt was blocked at bubblewrap `/proc` mount despite namespace experiments; it is historical and is separately preserved under `artifacts/native-e2e-container.json` and `artifacts/screenshots-container/`.
- Final machine results are `artifacts/native-e2e.json`; exact runner output is `artifacts/native-e2e-host-final.log`. The app's exact read and denied-write session records are under `artifacts/codex-session.json` and `artifacts/codex-readonly-denial.json`. Screenshots from the actual window are under `artifacts/screenshots/`.
- Selected final evidence is packaged in `artifacts/native-validation-evidence.zip`. Its member list was checked and excludes private credentials, databases, fixture repositories and worktrees. The Linux binary archive is `artifacts/downloads/agentspaces-linux-x86_64.tar.gz`; its SHA-256 is recorded in `VALIDATION.md`.
- The current prototype UI remains a dashboard-like runtime view rejected by the user as the target design. Screenshots establish runtime behavior only, not UX approval. No claim is made for the complete code-first IDE, macOS/Windows, installers, production containment, Claude inference, background continuation or scale.
- New supervisor assignment: independently review the forthcoming `SCREEN_MAP.md` against `UX_PRODUCT_SPEC.md` and architecture core flows, emphasizing hierarchy, governance vs native CLI prompts, cross-repository review/verification/integration, onboarding/recovery, settings and search. This is read-only; no UI implementation or alteration of prior runtime evidence is in scope.
- Reviewed `design/ide-model/SCREEN_MAP.md` read-only after ui-model announced it was ready. Dedicated Agent Tree/sidebar model, settings/search, approval-channel distinction, and per-repo review/verification/integration are covered. Sent five gaps/clarifications: explicit Create Space + global Repository Registry journeys; compiled-context provenance/preview and stale context; actionable agent clarification/external dependency states; distinct close/quit/crash/handoff recovery; explicit dual authorization where both CLI permission and policy approval are required. Sent to ui-model and root; made no changes to the map or UI.

## Historical nested-container evidence

- An earlier successful no-tools Codex probe confirmed provider authentication. Actual app reads in nested Docker initially failed before command execution because the container could not permit bubblewrap's namespace/proc operations. User namespaces worked in capability-adjusted variants, but proc mounts remained denied. The CLI sandbox stayed read-only and no bypass was used.
- In that nested-container run, UI/worktree/approval/diff/diagnostics checks, cancellation and close/reopen persistence passed. The actual file read and subsequent write-denial proof were blocked because the shell never ran. These historical results must not override the final host-native run above.

## Source-of-truth notes

- Directly reviewed `UX_PRODUCT_SPEC.md`, `PACT.md`, `MODULE_DESIGN.md`, `ARCHITECTURE.md`, `CODEX_START_HERE.md`, `IMPLEMENTATION_PLAN.md`, and `native-prototype/README.md` before reporting.
- The isolated login home is `/workspace/agentspaces-dev/artifacts/private/codex-login`; never inspect, print, copy, archive, or transfer its contents.
