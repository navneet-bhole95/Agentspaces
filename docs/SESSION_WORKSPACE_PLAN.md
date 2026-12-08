# Session workspace

## Corrected product flow

The user rejected the first layout because it presented the session dashboard as the product. The current design follows ownership and starts at the Space.

1. Open or select a Space and see its Tasks. Open an existing Task or create one here.
2. In a Task, see its repositories and agents. Choose existing repositories or register a local Git checkout from the Task flow. Attaching a repository creates a worktree for that Task. An existing empty Task, including the default Pilot Task, can use the same flow.
3. Add a root agent or delegate a child within the Task. Launch a session against a repository attached to that Task.
4. Open the Task's session view for output and messages. Keep submitted results and their parent QA statuses inside that Task. Return to the Space's Task list through the breadcrumb.

The frontend changes belong in `main.tsx` and `style.css`. `api.ts` and the existing Tauri task commands in `lib.rs` expose repository attachment, reusing the task worktree lifecycle.

Acceptance follows the journey above. Verify that Space selection opens a Task list, a Task can acquire repositories after creation, and switching Tasks resets session selection and message drafts. Check the native build, then record which interactions were tested against the real backend and which used fixtures.

### Verification

- The Windows release built and opened with isolated test data. All 24 Rust tests passed, including real Git worktree attachment to an existing Pilot Task, duplicate rejection, and rollback when a database insert fails.
- The browser fixture exercised the production bundle through Space selection, Task creation and repository registration, repository attachment, root and child agent creation, and Task and Space switches. It confirmed that switching Tasks clears the previous session and message draft. The fixture checked 1024px and 1440px widths without horizontal overflow.
- Browser interactions used mocked Tauri commands. Native click-through and live CLI messaging were outside this verification. [Fixture results](../artifacts/session-hierarchy-browser-fixture-results.json)

## Earlier layout exploration

The user selected the Session workspace direction on November 11, 2026. Use the native Windows prototype's agent sessions view as the first implementation slice.

## Layout and behavior

- Keep the Space and Task in a compact header and expose each task view through one navigation row.
- Put the task's parent and child assignments in a quiet left column. Use indentation and explicit status text to show hierarchy and state. Keep launch and delegate accessible beside the relevant assignment.
- Give the selected session the widest pane. Use Output and Messages tabs, with stop in the session header and the existing control-message composer in Messages. Preserve the selected session while polling and clear stale selections and message drafts when changing tasks.
- Show submitted results in a right-hand review pane. Display the result revision and its separate parent QA status. Review decisions continue through the existing MCP operation.
- Let columns reflow as the window narrows. Keep labels, keyboard focus, empty states, and error feedback legible.

Linear informs the quieter navigation and compact header. Conductor informs the agent roster. Nova informs the continuous work pane.

## File and change order

1. This plan originally targeted `prototype/native-desktop/src/main.tsx`; that Tauri interface is no longer part of the current application tree. Revisit the task/workspace hierarchy in the terminal UI before implementing it.
2. The original style reference was `prototype/native-desktop/src/style.css`, also excluded from the current tree. Keep this document as design history, not a current implementation instruction.
3. Run frontend type checking and bundling, review the diff for task and session behavior, then build the Windows executable and inspect the real app with isolated data.
4. Record the observed native states and screenshots here or in the existing validation records. Track runtime failures separately from visual acceptance.

## Acceptance

- A user can pick a task, distinguish parent and child assignments, and select a session without hunting through repeated navigation.
- A user can find output, send a control message to the intended assignment, and reach the existing launch, delegate, and stop actions.
- A submitted child result and its parent QA status are visible together without implying task completion.
- The layout remains usable at the app's minimum window size and at a typical desktop width. Confirm empty and populated views through the native app when fixtures permit.

## First implementation pass

- The compact header, single navigation, assignment tree, Output and Messages views, and parent review pane are implemented in the two frontend files above. Terra reviewed the final interaction changes.
- Frontend type checking and bundling passed. The Windows release built from the frozen source and opened with isolated fixture data.
- Windows Graphics Capture returned `0x80070057`. Window activation and coordinate input also failed after a refreshed retry. Native interaction and screenshot checks remain open.
- The same frontend bundle rendered in Edge with synthetic records at 1440 × 900 and 850 × 650. At the narrower width, parent review moves below the session pane. The captures illustrate the layout and use fixture session and result data.
  - [Wide preview](../artifacts/session-workspace-preview.png)
  - [Narrow preview](../artifacts/session-workspace-narrow-preview.png)
