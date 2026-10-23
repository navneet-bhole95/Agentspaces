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
