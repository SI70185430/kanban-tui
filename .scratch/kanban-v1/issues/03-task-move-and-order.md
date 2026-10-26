# 03: Moving tasks between columns and manual ordering

**What to build:** Move tasks to any column and persist manual ordering within each column. Retain completed tasks until the user deletes them. Covers AC02 and AC07 in [the spec](../spec.md).

**Blocked by:** 01: First launch, task creation, and restart.

**Status:** ready-for-agent

- [ ] Use m to choose a destination and move freely between Not Started, In Progress, and Done. Cancelling a move must not change task status or ordering.
- [ ] Use J/K to move tasks up and down within a column, without losing or duplicating other tasks at the beginning or end of the column.
- [ ] After a move, each task still appears exactly once in exactly one column, and its task status matches that column.
- [ ] Do not automatically delete or archive tasks moved to Done. Retain each column's task statuses and manual ordering after restart.
- [ ] Exercise moves in both directions, reordering, and cancellation with multiple tasks in the real TUI. Check real SQLite contents and the display after restart, and record the results in Comments.
