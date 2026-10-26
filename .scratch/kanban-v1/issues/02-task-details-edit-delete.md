# 02: Task details, editing, and confirmed deletion

**What to build:** Open task details from the board, edit and confirm the title and multiline description, and delete a task with confirmation. Do not save in-progress input or cancelled changes. Covers AC02 and AC07 in [the spec](../spec.md).

**Blocked by:** 01: First launch, task creation, and restart.

**Status:** ready-for-agent

- [ ] Use Enter and o to open the same task's dedicated details screen and view its title and optional multiline description.
- [ ] In multi-field creation and editing forms, use Tab to move between fields and Ctrl+s to save as one operation; Enter in the description field inserts a newline. The current title-only creation form uses Enter to save instead. Do not confirm input that fails the required-title rule.
- [ ] Do not save edits in progress, and ask for discard confirmation when cancelling unsaved changes. Cancelling the confirmation returns to the draft; discarding must not change saved data.
- [ ] Confirm before deletion and retain the task if cancelled. Confirmed edits and deletions remain reflected after restart.
- [ ] Exercise editing, cancellation, and deletion in the real TUI, compare against real SQLite contents after exit and restart, and record results and unverified items in Comments.
