# Ticket visibility examples

## Update the document that owns the question

The Task already has `docs/product/ticket-visibility-flow.md`. The user confirms that an employee opening a coworker's ticket link should see a generic access denied message. Add the denied case to the existing flow and link it from the relevant acceptance criterion if needed. The reader who looks up ticket visibility can now find the normal path and the exception together.

Replace vague prose like “Ensure tickets are handled securely across user journeys” with the behavior the reader can check.

> An employee opening another employee's ticket link sees “Access denied.” The page shows neither the title nor the description.

## Create a distinct engineering doc

The team proposes changing a shared ticket lookup used by the web app and an export endpoint. That goes beyond the flow itself. Create `docs/engineering/ticket-access-design.md` under the Task and link the agreed product decision and scope. If the implementation is still proposed, label it accordingly.

> **Proposed change.** Apply the same visibility check before returning a ticket through the detail endpoint or export. Use the authenticated user's team memberships for supervisor access.
>
> **Verification.** Check a ticket the supervisor can see, a ticket from another team, and an employee's direct link to someone else's ticket. Capture the results against the reviewed revision.

The decision about who can see tickets belongs in Space product docs once the owner agrees to it. The design links to that decision, and review results link to the diff and test evidence.

## Choose a topic when a folder is full

The Task's engineering folder has five files. Two already cover ticket access and the new verification plan covers the same topic. If the parent has room for another subfolder and the move is in scope, group those three documents under `engineering/ticket-access/`. Update incoming links. The resulting folder name helps future readers find all the related material. If the existing documents have unrelated purposes, consider a section in the owning design or ask the owner about reorganizing. A generic overflow folder gives readers no useful clue.
