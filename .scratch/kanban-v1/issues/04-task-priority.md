# 04: Task priority and card display

**What to build:** Display and edit task priority as High, Medium, or Low, and persist it independently of manual ordering. Covers AC03 and AC07 in [the spec](../spec.md).

**Blocked by:** 02: Task details, editing, and confirmed deletion.

**Status:** ready-for-agent

- [ ] Default new tasks to Medium priority and allow changing it to High, Medium, or Low in the form.
- [ ] Display saved priority on cards and in task details.
- [ ] Changing priority must not change the task's column or manual ordering, and must not introduce automatic sorting.
- [ ] Cancelling a form that includes priority must not change saved values. Retain confirmed changes after restart.
- [ ] Change and cancel priority edits for multiple tasks with different manual ordering in the real TUI. Check priorities and ordering after restart, and record the results in Comments.
