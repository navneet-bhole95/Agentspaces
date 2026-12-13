# How a developer should use AgentSpaces

This is the target V1 experience. The [current walkthrough](USING_AGENTSPACES.md) lists working commands and manual steps. The developer makes product decisions in their native coding client. AgentSpaces keeps Task context and provides a way back to work.

Verified so far: conversation capture matches native history through compaction and resume for all three clients ([evidence](CAPTURE_VALIDATION.md)), and Claude Code registers and delivers its transcript hands-off from hook delivery through Stop ([same evidence](CAPTURE_VALIDATION.md#hands-off-claude-hook-delivery-14-december-2026)). An OpenCode takeover of a Task started in Codex was exercised live on 14 December 2026 with owner authorization.

## The common path

Imagine a ticket to add “My tickets” across a web app and an API.

| Moment | Developer | What AgentSpaces should handle |
|---|---|---|
| Once per machine | Choose a private workspace and connect a client. | Verify registration and capture using a disposable conversation. Tell the developer what is stored and where. |
| Once per project | Create a Space, add the app and API, review conventions. | Identify repositories once and reuse approved rules across Tasks. |
| Start a ticket | Create a Task first. Record the ticket, desired outcome, exclusions and acceptance examples. Pick the repos. | Prepare isolated checkouts, show the base revisions and flag overlapping work. |
| Open a client | Choose Codex, Claude Code or OpenCode. | Open the right directory and register the native session. Show Space, Task, checkout, branch, short agent ID and capture status. |
| Confirm scope | Review one short read-back and answer meaningful questions in chat. | Put the shared decisions in the Task and the agent's plan in assignment and TODO. |
| Work | Give feedback, inspect changes and approve consequential decisions. | Track children, conversation text and progress. Keep activity, approvals and test evidence distinct. |
| Pause | Ask for a checkpoint before closing the client. | Save changed files, decisions, tests, remaining risks and next step. Show the last captured event and surface incomplete history. |
| Return | Select agent ID to resume. | Reopen the original checkout and native session. After compaction, retain the conversation and use the short checkpoint for context. |
| Finish | Review the diff and evidence for each criterion. | Associate the reviewed revision with its results and archive without discarding work or exposing the transcript. |

## Exceptions that matter

- **The thread compacts.** Continue normally. The compact summary belongs to the client. The original human decisions belong in the Task. Never feed the full transcript back by default.
- **A different client takes over.** Stop the previous writer. The owner runs `agent takeover <id> --client <client> --connect` and the new client registers within ten minutes. Compare the same agent’s notes against local changes before editing.
- **Two people work on one ticket.** Use one Task, separate Agent identities and separate checkouts for concurrent writers. Agree on shared interfaces first. One agent's “completed” status does not close the ticket.
- **A new ticket touches the same repository.** Create a new Task. Carry forward approved conventions and shared decisions. Leave old conversations, temporary assumptions and TODOs with their original Task.
- **Capture is partial.** Keep the original client available. Compare the last source event and native history, preserve evidence, resolve the binding or export problem, then retry. Continue with an explicit checkpoint if recovery is impossible.

## What still needs manual work

Client setup, repo selection, supplying the Task when the client lacks inherited context, authoring notes, activity reports, transferring identity, authoring and amending the Order, and closing a Task with verification evidence are not fully automated. Do not treat successful capture as proof that a change was approved or tested.
