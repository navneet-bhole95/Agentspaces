---
id: order-agentspaces
type: order
format: layered-v2
owner: AgentSpaces maintainer
created: 2026-12-18
revision: 1
status: draft
links: ../instructions/ORDER-LIFECYCLE.md
---

# AgentSpaces Order example

Historical draft for commit `14fa620`. The citations refer to that commit. The local evidence database is excluded. Recheck the current checkout before adopting any rule.

## Language

- L1 | rust | expression | src/
  Require: Use ? to propagate fallible operations on user input. Provide the failing path at the I/O boundary.
  Avoid: Unwrapping a file read or discarding the underlying error.
  Evidence: src/agentspaces/commands.rs:268-290@2419753beff590d447bc40b28fad7e580fff1b0b
  Check: Read a missing graph file. The CLI exits unsuccessfully and names the path without a panic.

- L2 | rust | function | src/bernard/
  Require: Return Result from fallible functions. Preserve the caller's error when a callback fails.
  Avoid: Returning an empty collection on a storage failure.
  Evidence: src/bernard/store/browser.rs:22-41@11e9723b3db5f1c638819669a0cb44b82182ac43
  Check: Return an error from a browse callback. The caller receives that error.

## Framework

- F1 | clap | file | src/agentspaces/commands.rs
  Require: Declare command arguments and nested subcommands with Clap derive and keep global flags on Cli.
  Avoid: Parsing the same arguments a second time with env::args.
  Evidence: src/agentspaces/commands.rs:12-30@2419753beff590d447bc40b28fad7e580fff1b0b
  Check: Run the subcommand with --help. Its positional arguments and global flags appear.

- F2 | ratatui | function | src/agentspaces/terminal/
  Require: Derive layout constraints from the current frame area on each draw.
  Avoid: Reusing fixed terminal dimensions across resizes.
  Evidence: src/agentspaces/terminal/overview.rs:315-333@13108dd37af7336c6203658371ef024d7a8bef89
  Check: Render at 80 and 120 columns. The selected row and navigation remain visible.

- F3 | ratatui | component | src/agentspaces/terminal/overview.rs
  Require: Render the visible slice with TableState using a viewport-relative selection.
  Avoid: Passing the absolute index into a scrolled slice.
  Evidence: src/agentspaces/terminal/overview.rs:427-440@13108dd37af7336c6203658371ef024d7a8bef89
  Check: Scroll beyond the first screen. The highlight follows the selected row.

## Repository

- R1 | Bernard API | architecture | src/
  Require: Keep persistence behind the Bernard library. Expose a narrow operation or result through its public API.
  Avoid: Exposing the internal store or workflow module to the CLI.
  Evidence: src/bernard/lib.rs:1-22@e5847dccffde63098bce44f37831e91e4317990c
  Check: Build the CLI and inspect the library exports. Store and workflow remain private.

- R2 | Task attachment | flow | src/agentspaces/commands.rs
  Require: Route URL and local attachments through Bernard's attach_remote and attach_repository methods.
  Avoid: Creating checkouts or inserting repository records inside the CLI.
  Evidence: src/agentspaces/commands.rs:332-354@2419753beff590d447bc40b28fad7e580fff1b0b
  Check: Run the repositories integration tests. Separate Tasks keep independent checkouts.

- R3 | Terminal data access | dependency | src/agentspaces/terminal/
  Require: Read the workspace tree through Bernard::browse in a single snapshot per refresh.
  Avoid: Opening SQLite directly from a widget or using a flat list to construct the tree.
  Evidence: src/agentspaces/terminal/overview.rs:68-91@13108dd37af7336c6203658371ef024d7a8bef89
  Check: Run the workspace_browser test. Older agents remain reachable beyond the first page.

- R4 | Registration | file | src/bernard/workflow/registration.rs
  Require: Reserve identity before provisioning files and publish readiness only after provisioning succeeds.
  Avoid: Showing a partially initialized agent as ready.
  Evidence: src/bernard/workflow/registration.rs:256-296@5b981444395667cbf2b809358b641fc75c4a20d2
  Check: Interrupt provisioning and retry. The same Run resumes and existing notes survive.

## Observations

- This example has no owner approval.
- Sampling covers all required groups. Design fixtures and benchmark scripts do not establish production Rust conventions.
