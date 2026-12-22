---
id: handoff-<task>-<from>-<to>
type: handoff
owner: <from-agent>
created: <YYYY-MM-DD>
revision: 1
status: draft
links: <memory, todo, evidence>
---

# Handoff: <task>
<!-- Agent prompt: Enable a new writer to resume without the transcript. Give the exact commit or patch, branch and any uncommitted paths first. Mark completed work only with evidence.
Prioritize the remaining blocker, its owner and the consequence of proceeding. End with one command or action, where to run it, what success looks like and when to stop.
Review: Can the next agent safely take that first step without repeating work or overwriting someone else? Remove chronology. Maximum 28 body lines. -->

State that survives a context reset. Link evidence; do not summarise it twice.

## State

- Status: <ready | blocked | needs review>
- Working tree or branch: <revision>

## Completed

- <Completed item and its evidence link>

## Remaining

- <Remaining item, owner, and dependency>

## Verification

- `<command>` — <result and the revision it ran at>

## Revisions

- <Document or code> — <sha>

## Risks

- <Risk, impact, and mitigation; or "None">

## First action

- <where to start and action → expected signal, stop if unsafe>
