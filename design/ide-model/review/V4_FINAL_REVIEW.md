# V4 native-terminal model review

**Review status:** independent visual-model and interaction checks pass. This is a read-only review of a static design prototype, not acceptance of production UI or proof of a runtime terminal.

## Actual-served browser checks

The model was served from a temporary loopback HTTP server and opened by Chromium at its authored URLs. `workspace.html` and `gallery.html` returned HTTP 200; linked CSS and JavaScript loaded. The final source hashes match the frozen set:

| File | SHA-256 |
|---|---|
| `workspace.html` | `b397e671cf41a450007347e4e190296ef9bf5e51a40e8569cf1d41bfc0aa7436` |
| `workspace.css` | `ce79f1228065d6de70707a71a61d1c8b194689796e56cb26394787b4c4999079` |
| `workspace.js` | `b5d79999cca679285f86f7ab5a8ec4cc6d19133b77af21b6656010524171f0ce` |
| `gallery.html` | `ed83eb7d9b7c59e6e97931e706209b63388cab9b9a9c4e1feaddea9600124630` |

All ten left-rail routes opened non-empty screens: Explorer, Search, Source Control, Tasks, Agent Tree, Inbox, Verification, Product & Architecture, Activity, and Settings. All ten matching gallery images loaded at 1600px natural width and linked to the corresponding view.

| Destination | Screenshot |
|---|---|
| Explorer | [01-explorer.png](../screenshots/v4/01-explorer.png) |
| Search | [02-search.png](../screenshots/v4/02-search.png) |
| Source Control | [03-source-control.png](../screenshots/v4/03-source-control.png) |
| Tasks | [04-tasks.png](../screenshots/v4/04-tasks.png) |
| Agent Tree | [05-agent-tree.png](../screenshots/v4/05-agent-tree.png) |
| Inbox | [06-inbox.png](../screenshots/v4/06-inbox.png) |
| Verification | [07-verification.png](../screenshots/v4/07-verification.png) |
| Product & Architecture | [08-product-architecture.png](../screenshots/v4/08-product-architecture.png) |
| Activity | [09-activity.png](../screenshots/v4/09-activity.png) |
| Settings | [10-settings.png](../screenshots/v4/10-settings.png) |

Seven interaction groups passed: the selected Task scopes the agent selector; switching Tasks selects the matching agent and restores the prior Task's selection; an unassigned Task disables the selector and shows explicit empty states; the fixed Space badge is static and labeled on Explorer and Product; the agent/session remains selected across all ten destinations; Agent Tree collapse/expand changes 5→3→5 rows and selection synchronizes with the right terminal; and hiding/showing the right dock preserves agent/session selection.

The right side contains exactly one terminal-shaped panel. The bottom output drawer contains no duplicate native terminal. There is no chat composer or textarea. The terminal notice states “no PTY connected,” local typing only, and that no command is sent. The static Space indicator is a noninteractive element with accessible text “Fixed Space for this window: Northstar”; no Space-switch button or action is present.

All ten route layouts were checked at 1600×1000 and 1280×820: **20/20 passed** global-width, center-pane, dock-width, and screen-overflow checks. There were no browser exceptions. The final Explorer image was recaptured with the pointer away from the rail so the full fixed-Space label is unobscured. Gallery and route evidence is in [`http_review_v4.json`](http_review_v4.json); the executable probe is [`http_review_v4.py`](http_review_v4.py). The final gallery screenshot set is under [`screenshots/v4`](../screenshots/v4/), with an overview at [`contact-sheet-v4-final.jpg`](contact-sheet-v4-final.jpg).

The page makes remote Google Fonts requests. That is a presentation dependency only; no app backend or runtime API was contacted. Sample content is illustrative and the model correctly disclaims PTY and command execution.

## Collaboration proposal review

The proposal correctly describes three logical responsibilities—Space UI, app-wide embedded Control Plane/global agent registry, and message/QA routing inside that Control Plane—with a local CLI bridge as a runtime adapter candidate rather than a separate daemon. It defines a default empty Pilot Task per Space, Task-bound agent creation, stable app-wide agent identity, Task-scoped terminal selection, and explicit Task switching. Its parent-child QA example covers report, parent request, child reply and separate review/integration states. The QA decision is now an explicit `record_qa_decision` operation restricted to the exact assigning parent and bound to one child assignment/report/revision, with rationale/evidence and an expected revision. The CP appends a separate QA decision record/event, rejects self-review and unrelated/stale scope, and does not conflate QA with message completion, Task acceptance, protected approval or integration. Human decisions use a separately attributed Control Plane action.

The proposal explicitly scopes `record_qa_decision` in the launch capability, separates its QA record/event from the message lifecycle, and lists adversarial tests for self-review, unrelated parent, stale report, invalid evidence and separation from Task acceptance. Other implementation gates remain explicit rather than blockers to this proposal review: the capability needs a tested secrecy/replay boundary from the untrusted CLI workload; automatic next-turn scheduling must remain bounded by assignment/budget/stop policy and pause on uncertain state; and actual CLI bridge feasibility is unproven. See [`AGENT_COLLABORATION_REVIEW.md`](AGENT_COLLABORATION_REVIEW.md) for PACT/architecture cross-checks and remaining gates.
