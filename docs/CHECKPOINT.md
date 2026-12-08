# AgentSpaces — Planning Checkpoint

Last updated: 2026-10-22

## Current state
Architecture and product planning only. No application code has been implemented. The conversation's established decisions have been consolidated into ARCHITECTURE.md, PACT.md, and DECISIONS.md.

## Most recently finalized
Human approval of initial folder/module structure; scoped approval for protected entrypoints and material architectural changes; space/repository architecture ownership; full-depth human observability; evidence-backed verification; centralized review queue and activity history.

## Current proposal awaiting human review
Source-of-truth and knowledge architecture is now drafted in ARCHITECTURE.md, with P-001 through P-005 tracked in DECISIONS.md as **proposed, not locked**. It defines authority by scope, contract pinning and invalidation, reviewed knowledge promotion, shared-repository consistency, and crash reconciliation.

## Current folder-architecture proposal
The user explicitly requires a clean, modular AgentSpaces codebase. ARCHITECTURE.md now contains a **proposed**, language-neutral modular-monolith folder tree and strict dependency/ownership rules; DECISIONS.md tracks P-006 and P-007. The exact layout and stack are NOT approved. No code has been written.

## Next design topic
Review the proposed module boundaries and settle canonical contract storage (Git vs database vs hybrid), including version/approval semantics and cross-space conflicts. Do not silently promote P-001 through P-007 to locked decisions.

## Instructions for any continuing planning agent
1. Read ARCHITECTURE.md, DECISIONS.md, and PACT.md before suggesting architecture changes.
2. Preserve locked decisions; label new proposals and open questions explicitly.
3. Prioritize product intent and system design over implementation details.
4. Do not generate application code. A proposed folder structure is now explicitly requested; keep the exact tree provisional until human approval.
5. Update the existing canonical documents and this checkpoint when a decision is confirmed.
6. Never claim documents were saved unless their paths are verified.

## Current engineering design: controlling terminal-based agents
User asked how AgentSpaces will control Codex and other terminal CLIs. ARCHITECTURE.md now contains a proposed process topology (daemon → supervisor → runtime adapter → managed CLI), structured event preference, PTY fallback, session lifecycle, isolation vs adapter responsibilities, approvals, process-group termination, recovery, and a first design-validation scenario. P-008 through P-010 remain **proposals**. Next: verify actual Codex runtime integration capabilities and agree on target host OS/threat model before locking adapter API or sandbox backend.

## Latest confirmed requirement: all three operating systems
The human explicitly confirmed **macOS, Linux and Windows** as first-class targets. D-023 and D-024 are locked. ARCHITECTURE.md documents platform-neutral control plane, host-specific supervision/isolation adapters, capability honesty, and no silent security downgrade. Backend selection and threat model remain open; do not present candidate OS primitives as selected implementations. Next design step: threat model and minimum cross-platform enforcement contract.

## Latest planning progress: sandbox threat model
User asked how to handle sandbox enforcement across macOS, Linux and Windows. ARCHITECTURE.md now includes proposed threat boundaries, layered execution and integration, capability reporting/fail-closed policy, candidate OS mechanisms, credential/network handling, unmanaged agent containment, recovery and security validation scenarios. DECISIONS.md records P-011–P-015 as **proposals, not approved**. Next: settle trust assumptions and minimum security guarantees, then compare candidate backends empirically. No implementation code created.

## Latest checkpoint — agent-native IDE (2026-10-22)
User affirmed that AgentSpaces should center on code browsing, editing and diffs, integrating agent control in the same workspace (Prowl-like inspiration). Recorded this as confirmed product direction in ARCHITECTURE.md and DECISIONS.md. Do not mistake a standalone desktop app for approved yet: it was recommended, but user did not explicitly choose it over a VS Code extension. Next: decide client packaging and detail the editor-to-daemon boundary, worktree/diff review workflow, and human/agent edit concurrency. Continue architecture planning; no application code.


## Latest confirmed decision — standalone desktop app (2026-10-22)
The human explicitly rejected VS Code extension packaging because AgentSpaces needs its own multi-repository and task/worktree model. **D-025 is locked**: standalone desktop application for macOS, Linux and Windows, with an independent local daemon. ARCHITECTURE.md now reflects this. Next: design workspace navigation and task/worktree editing semantics, then evaluate desktop framework and embedded editor/diff/terminal components. No application code yet.

## Latest checkpoint — task-owned repository workspaces and collaboration (2026-10-22)
Human clarified and affirmed **Space → Tasks → Repository Workspaces → Agents**, with one canonical global repository identity and task-owned worktrees; recorded as D-026. Added proposed shared-versus-isolated worktree strategy, edit coordination, human edits, independent review, and controlled integration to ARCHITECTURE.md. P-016–P-018 remain proposals, not human-approved. Next: decide if agents may write directly to task integration worktrees or must integrate exclusively through a broker, and design concurrency/conflict UX. No application code created.

## Latest confirmed requirement — existing coding-agent CLIs (2026-10-22)
User explicitly confirmed AgentSpaces must work with CLI coding agents such as **Claude Code and Codex CLI**, and asked to move forward. Added D-027 to DECISIONS.md and compatibility requirements to ARCHITECTURE.md. Adapter protocol, capabilities and cross-vendor continuation are proposals (P-019/P-020), not locked. Next: specify a concrete CLI session lifecycle and the IDE-to-daemon events for a multi-repository task, then validate against actual vendor-supported interfaces on all three host platforms. Continue planning only; no application code.

## Latest checkpoint — Prowl-style agent attention (2026-10-22)
User specifically wants Prowl-like visibility into coding CLI agents needing approval. Reviewed Prowl Active Agents, detection and release documentation. ARCHITECTURE.md now contains a proposal for a task-aware global attention rail, click-through to terminal/diff, explicit distinction between native CLI permission prompts and control-plane protected-change approval, structured event priority over heuristic detection, and separate completion/verification states. DECISIONS.md tracks P-021/P-022 and O-023. The product intent is confirmed; implementation details remain proposals. Next: specify normalized agent session state and approval-request protocol with adapter capability matrix; no application code.

## Latest checkpoint — session state and approvals (2026-10-22)
Following user confirmation to proceed, ARCHITECTURE.md now specifies a **proposed** four-level lifecycle (agent/session/turn/task), canonical session and turn states, evidence-backed task review states, typed version-bound approval requests, distinct CLI-native versus AgentSpaces policy approvals, reconnectable event semantics, attention prioritization and crash reconciliation. DECISIONS.md tracks P-023–P-026 and O-024–O-025. None of these detailed protocols are yet human-approved. Next: validate actual Codex/Claude supported session and approval interfaces, then design event transport and process supervision implementation boundaries. No application code created.

## Latest checkpoint — context pollution concern and event transport (2026-10-22)
User raised a nonblocking concern that Codex/Claude have their own system prompts and AgentSpaces documentation may pollute or conflict with runtime context. Recorded proposed Context Compiler and non-prompt enforcement, with vendor-specific verification open. Advanced the next engineering topic: desktop-to-daemon IPC, normalized durable events, terminal backpressure, snapshot/cursor reconnect, authoritative approval handling, and crash reconciliation. Detailed transport is proposed, not locked. Continue engineering design and CLI capability validation; no implementation code yet.

## Latest checkpoint — one lightweight desktop app and remaining work (2026-10-22)
User confirmed IDE and Control Plane should ship together as **one extremely lightweight desktop application**. Embedded native Control Plane replaces mandatory independently installed daemon; optional bundled headless supervisor is proposed for agents surviving full app exit. Older daemon-first sections are historical and superseded on packaging only. Updated ARCHITECTURE.md and DECISIONS.md (D-028/D-029, P-031/P-032). Stack remains unselected. Seven remaining engineering work packages: desktop module boundaries; CLI proof of concept; multi-repo worktrees; orchestration/events; security/approvals; Context Compiler; IDE/performance. Next: present proposed clean modular folder tree and prototype acceptance criteria; get human approval before implementation. No code has been implemented.

## Latest checkpoint — Phase 1 module consolidation (2026-10-22)
Following the user's instruction to proceed, created `MODULE_DESIGN.md` with a concrete **proposed** source tree, module responsibilities and dependency rules, API contract sketches, lightweightness measurement criteria, and a Codex/Claude two-repository vertical prototype acceptance plan. Added P-033/P-034 and O-032/O-033 to DECISIONS.md and a pointer in ARCHITECTURE.md. **No application code has been created, and the exact source tree and stack still require human approval.** The next step is human review of the proposed tree, then targeted CLI/desktop feasibility validation.

## Latest checkpoint — chosen stack and detailed blueprint (2026-10-22)
The human chose Tauri 2, Rust/Tokio, React/TypeScript and **Bun** (replacing Vite/Rspack). Updated `MODULE_DESIGN.md` with module dependency direction, conceptual command/event contracts, six core acceptance categories, cross-platform validation and unresolved risks. Updated `DECISIONS.md` (D-030/D-031, P-035, O-034/O-035) and `ARCHITECTURE.md`. **No application code created.** Next: verify actual Codex/Claude supported integration surfaces, then implement only a narrow prototype after approved implementation scope; do not imply Bun/Monaco integration or OS sandbox guarantees have been tested.

## 2026-10-22 — Runnable vertical prototype created
- User authorized proceeding with a working, cohesive prototype centered on primary flows.
- Built `/mnt/data/agentspaces-prototype/`: lightweight local browser UI + Python stdlib SQLite/Git backend as a **temporary runnable proof**, not a Tauri/Rust/Bun desktop implementation.
- Implemented: spaces, canonical repository registry, task-owned multi-repository worktrees, task views, agent planning records, revision-specific approval requests/decisions, tracked-file Git diffs, persisted event timeline.
- Automated integration tests cover multi-repo worktree creation, registry deduplication, approvals, and refusal to claim unverified integration.
- **Not implemented/validated:** Codex or Claude Code CLI execution, Tauri/Bun packaging, process supervision, sandboxing, context compiler, verified integration, headless continuation. Neither Bun nor Rust nor the coding CLIs are installed in this environment.
- Next: run real Codex/Claude adapter contract tests on a machine with those CLIs; build Rust/Tauri/Bun shell and migrate prototype domain contracts; enforce approvals and sandbox before allowing agent execution.
