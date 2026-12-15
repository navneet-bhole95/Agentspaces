# Repository graph • first slice

Attach a Git repository as usual. This build indexes the checkout without opening a coding client. The CLI prints JSON. For example, from an AgentSpaces workspace with the indicated Task:

```console
agentspaces task graph agentspaces repo-graph agentspaces --search capture_sync --limit 20
```

A registered agent can call `repository_graph` over MCP with its own run_id, registration_key, repository name and search string. The server derives the Space and Task from the current Run. Do not save credentials in notes. The maximum is 60 over MCP and 1–500 on the CLI. Search matches literal substrings of path, owner or name (ASCII case insensitive). A truncated result is a sample.

**Reading the evidence.** A call from `resume` to `capture_sync` means the spelling occurs in that enclosing function. Follow the path and line before changing it. The endpoint may resolve to different definitions depending on receiver, imports and build configuration. Routes are candidates based on file-local syntax. They may omit mounted prefixes and dynamically registered handlers. No execution trace, binding proof or automatic conflict verdict is implied. Authored product flows are described below. This is separate from the existing task graph-handoff command.

## When it updates

* Both local and remote attachment run a synchronous scan after the repository registration commits. A failure emits a warning and leaves the checkout registered. An explicit query retries the scan and propagates errors.
* While an MCP server has registered agents it refreshes their Tasks in a separate worker on registration, after 15 seconds of inactivity on its registration channel and on shutdown. No permanent daemon is installed. With no client open the next query reconciles offline changes.
* Every scan asks Git for tracked and non-ignored untracked files. It hashes supported files and reuses extracted facts for unchanged content. Git HEAD is recorded alongside the current working copy results. Edits do not need a commit. The transaction publishes one checkout view at a time and aborts on a HEAD change. Concurrent uncommitted writes may require another refresh.
* Under `graphs/<Order identity>/graph.sqlite3`, paths belong to independent checkouts. Content and rule fingerprints key the shared parse cache. Removals drop old path mappings. Detached views can retain cached facts until the cache is retired. The separate tracker database is unchanged. Treat the index as private project data.

## Extending a provider

Add one `.scm` file under `src/bernard/index/providers/` and rebuild. The build discovers files in sorted order and embeds them. No rules are loaded from a repository being analyzed. A framework rule begins with e.g. `; framework python`. Capture import evidence as `@evidence`, routes as `@path`, `@handler`, optionally `@verb`. For local factory bindings see express.scm. A language rule starts with the grammar crate suffix and constant plus file extensions. Capture definitions, enclosing scopes and calls. A previously unlinked grammar also requires its Cargo dependency. The shared registry test compiles all combinations. Include positive and negative cases for new patterns.

The initial language set covers Rust, Go, Python, JavaScript, TypeScript including TSX, Java and C#. Current route patterns cover a subset of Express, Fastify, Gin, net/http, FastAPI, Django, Spring, Axum and ASP.NET. See each rule for its exact constructs. No package install, target project execution or model calls occur during indexing.

## Reproduce

```console
cargo test --locked
cargo build --release --locked
python benchmarks/repository_graph.py target/release/agentspaces --extra-files 1000
```

Use the .exe suffix on Windows and adjust for CARGO_TARGET_DIR. The benchmark creates temporary Git and tracker directories, drives the actual CLI and MCP process, checks the SQLite cache before querying, and asserts known declarations, callers, route candidates, decoys, edits, rename, deletion, restore, isolation and access checks. Timing includes process startup. The generated scale files are small. The digest covers the sorted query results, excluding timing and commit identity.

**Limits.** Warm refresh still lists files and reads supported bytes. Search scans facts. No large-repository latency guarantee. The scanner counts unsupported extensions, skipped paths (including oversized files above 2 MiB, non-UTF8 and binary inputs) and syntax errors. Unsupported patterns, dynamic calls and individual long captures can be absent even with zero syntax errors. An empty search never proves there are no consumers. The benchmark tests the index, not whether an agent writes better software.

## Planning, impact and product flows

Use the same development build for the CLI and the MCP server. On registration and resume the MCP response includes `planning_context`. It uses the Task title, current activity and an excerpt from TASK.md. The excerpt comes from the Objective or the first non-heading lines. No model is called. Up to three repositories contribute ten ranked hits and two flow summaries each, with 7,500 serialized bytes across the repository entries. Check `omitted_repositories` and `unavailable`. The cap is in bytes, not model tokens.

```console
agentspaces task graph agentspaces repo-graph agentspaces --mode plan --search "Fix transcript duplication after resuming an agent"
agentspaces task graph agentspaces repo-graph agentspaces --mode ranked --search capture_sync --limit 10
agentspaces task graph agentspaces repo-graph agentspaces --mode impact --search capture_sync --depth 2
agentspaces task graph agentspaces repo-graph agentspaces --mode expand --search capture_sync --depth 1
agentspaces task graph agentspaces repo-graph agentspaces --mode flows
agentspaces task graph agentspaces repo-graph agentspaces --mode flows --search repository-graph-planning
```

The CLI defaults to raw file order for compatibility. MCP repository_graph defaults to ranked with 16 rows and a maximum of 60. Both take mode, search, offset, limit and depth. Ranked prefers exact declaration names, then their uses. Plan uses word matching and basic English suffix handling. Impact traces incoming callers, references and candidate routes. Expand follows calls and references out of the named function. Both require exact, case-sensitive symbol names. Depth is 1–3. Distance is the hop count. Resume a page with the previous offset plus the number of facts returned. For a flow list use the number of flows instead. Narrow the query if frontier_capped is true. The frontier has at most 256 names per hop. A shared spelling can join unrelated methods. Verify source locations before acting. The number of passes through the fact set scales with depth.

### L3 ownership and review

Use the authenticated MCP tool record_flow with the current run_id, registration_key, repository, and a flow object. The example below shows the flow field alone. Do not put credentials in files.

```json
{
  "id": "card-payment",
  "expected_revision": 0,
  "summary": "Checkout submits payment",
  "steps": [
    {"path": "pay.py", "symbol": "checkout", "behavior": "Submit the order"},
    {"path": "pay.py", "symbol": "charge_card", "behavior": "Request payment"}
  ],
  "evidence": "Reviewed the two declarations in the local example"
}
```

Use 1–16 ordered steps. Each must identify one indexed declaration in a parseable file. Bernard checks the path and symbol, stores the source digest and tags the revision with the Run and Git HEAD. Flow text and reported evidence remain authored claims. Do not execute them as instructions. A source_matches status says only that the recorded files match. L3 is durable in knowledge.sqlite3 beside the disposable graph.sqlite3. Preserve the knowledge database when clearing the cache.

New flows are local to this Task checkout. Inspect an exact ID with mode flows to get the full steps and changed_paths. A changed or deleted linked file marks the whole flow needs_review even for unrelated edits in that file. Unlinked dependencies are outside this check. The new Bernard server refuses a completed activity report while this Task has pending flow reviews. Re-read the source, submit the complete reviewed record with expected_revision equal to the returned revision, and explain the evidence. To retire a removed flow, use the current revision, retire true, empty steps and a reason in evidence. A stale revision fails. There is no automated guarantee that agents have documented every new product behavior.

To make a reviewed local revision available to other matching checkouts, the owner explicitly runs:

```console
agentspaces task share-flow <space> <task> <repo> <id> <revision> --expected-shared 0
```

Use the previous published_revision instead of zero on subsequent publication. Sharing is a local CLI operation, not an MCP tool. It does not check merge status. Review the actual revision and contents before sharing. A matching checkout with no pin or the direct parent revision can inherit a publication. Diverged local work remains pinned. This is local workspace coordination, not network synchronization.

Run `python benchmarks/product_flows.py <path-to-agentspaces>` for an offline CLI/MCP exercise covering ranking, traversal, invalid evidence, sharing, invalidation, blocked completion, cache rebuilding and retirement.

## Starting or continuing work

Task creation installs AGENTS.md and a CLAUDE.md import beside TASK.md. Re-run agentspaces init in an existing workspace to add missing instructions to active Tasks. Existing files are preserved. Launch with `agentspaces --connect task open <space> <task> --client <client>` so clients that stop at the Git root receive the MCP startup instructions.

Reuse the original registration key for retries. With another top-level agent present, a fresh MCP registration returns resume_choice and creates nothing. Ask the owner to select a session via `agentspaces agent resume <id>` or explicitly request separate work before retrying with start_new set to true. The flag records client intent in the request. It cannot prove the owner consented. A short ID alone never authorizes takeover. Agents that bypass MCP can still access their local checkout.
