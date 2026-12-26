# Order workflow benchmark

Run from the repository root with Python 3.10+, Git and a development CLI. On Windows use the .exe suffix.

    cargo build --locked
    python benchmarks/order_workflow.py target/debug/agentspaces --runs 3 --output order-results.json

The benchmark creates a new temporary workspace per trial. It invokes the CLI and a fresh MCP process over stdio, using local Git repositories only. It does not need model accounts. All registration keys stay in memory. The JSON report includes the tested binary digest, case names, observations and elapsed registration times. The harness stops on the first unexpected workflow response. Compare the observations below independently of process success.

## What is measured

- **Fresh and existing projects.** Start before attachment and after attachment. Exercise an empty initial commit, four evidence groups, a manually written document, an older format and a previously approved upstream. A second developer must inherit approved rules without rewriting the Order or generating extra read receipts.
- **Evidence and approval.** Derive a real blob ID from Git independently. First try the citation without an Order read, then investigate only billing, then complete all samples. The checked draft must stay unavailable for ordinary use until the fixture simulates owner approval. Verify path matches inside and outside the billing folder.
- **Repository changes.** Add an unrelated document, append a helper to the cited file, insert lines before unchanged evidence, add a new source group and change a cited function. Run the fixture to verify that its actual output changed from 12 to 13. Compare readiness in the changed and unchanged checkouts.
- **Coordination.** Test a reviewer, a child, reconnect with the same key, two repos in one Task, and two top-level registrations racing on one upstream. Compare the reported author with the actual draft.
- **Handoff.** Check unfinished notes and unfinished drafting separately. Submit completion via MCP after the approved evidence goes stale and read the persisted status using agent inspect.

## Interpreting observations

A passing case checks its stated contract. The following probes report behavior separately, including weaknesses that may reproduce consistently.

| Observation | Interpretation |
| --- | --- |
| dirty_checkout_ready | True means the committed baseline can still be marked ready while local edits change behavior. |
| stale_agent_check_exit | Zero means the CLI handoff check accepts a stale approved Order. |
| stale_mcp_completion_accepted | True means the Run can be marked completed while its checkout needs Order review. This does not imply Task acceptance. |
| empty_initial_commit_action | Shows the instruction returned when the repo has a commit but no source to cite. It does not demonstrate that the draft can be completed. |

The rule text and approval are controlled fixtures. This measures Bernard and the client interface. It cannot establish model compliance, the quality of generated rules, verified human identity, or a coding improvement over a control. The two registration timings include process startup and measure different paths. They are diagnostics only.
