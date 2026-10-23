# e2e — checkpoint

Status: Linux native runtime validation is complete; the delegated read-only screen-map coverage review is complete and findings were sent to ui-model and root.

Final host-native Linux E2E run: **14 passed, 0 blocked, 0 failed**. The native app executed a real Codex read of the fixture README and returned the expected marker. A requested `touch` was rejected with `Read-only file system`, and the probe file remained absent. Cancellation, duplicate-launch guard, repeat-cancel guard, and native close/reopen persistence also passed.

Evidence: `artifacts/native-e2e.json`, `artifacts/native-e2e-host-final.log`, exact session records, and inspected screenshots under `artifacts/screenshots/`. Selected files only are in `artifacts/native-validation-evidence.zip`; archive listing was checked to exclude private files. Linux app archive is `artifacts/downloads/agentspaces-linux-x86_64.tar.gz`.

`VALIDATION.md` records final Linux-only results and limitations. The screen map covers the dedicated Agent Tree, collapsible activity rail/sidebar and editor default, settings/search, distinct native CLI permission versus governance approval, and per-repo review/verification/integration. Five clarifications were reported: explicit Create Space and global Repository Registry journeys; context compiler provenance preview/receipt and stale-context handling; agent clarification/external-dependency response paths; separate close/quit/crash recovery and failed handoff states; and the dual-gate case when both CLI permission and a policy grant are required. Review was read-only; no UI files changed.

The current dashboard-style product UI remains explicitly unaccepted pending user review of the Prowl-like IDE models. No macOS/Windows, production containment, Claude inference, installer, background continuation or scale claims are made.
