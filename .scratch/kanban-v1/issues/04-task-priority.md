# 04: Task priority and card display

**What to build:** Display and edit task priority as High, Medium, or Low, and persist it independently of manual ordering. Covers AC03 and AC07 in [the spec](../spec.md).

**Blocked by:** 02: Task details, editing, and confirmed deletion.

**Status:** ready-for-agent

- [x] Default new tasks to Medium priority and allow changing it to High, Medium, or Low in the form.
- [x] Display saved priority on cards and in task details.
- [x] Changing priority must not change the task's column or manual ordering, and must not introduce automatic sorting.
- [x] Cancelling a form that includes priority must not change saved values. Retain confirmed changes after restart.
- [x] Change and cancel priority edits for multiple tasks with different manual ordering in the real TUI. Check priorities and ordering after restart, and record the results in Comments.

## Comments

- Scope: implement form priority selection and details display on `ticket-04/task-priority`, based on the user-approved Issue 03 revision now identified as `494584e`. No schema, dependency, checklist editor, sorting, quick board priority keys, or file splitting changes.
- Agreed keys: Tab cycles Title → Description → Priority → Title; Shift-Tab reverses. Only the priority selector interprets unmodified Left/h and Right/l as selection toward High and Low, respectively, stopping at both ends. Text fields retain normal h/l input and cursor movement. Ctrl-S saves all three fields; Esc uses existing dirty/discard handling, including priority-only changes.
- Implementation: `TaskForm` owns the draft priority and explicit focus; the board snapshot remains confirmed data until Store save and reload both succeed. Existing checklists, task identity, column, and manual order are preserved. Cards and details show saved priority; priority selection and focus are distinguishable without color. Save/reload failure retains priority and text, freezes edits and retries, and keeps exit/restart guidance.
- Automated verification: `mise exec -- cargo fmt`, `cargo test` through mise (60 tests passed), `cargo clippy --all-targets -- -D warnings` through mise, and `cargo build` through mise succeeded. Added behavioral coverage for selector bounds and key isolation, dirty cancellation and undersized suspension, unchanged identity/order/content, and write failure versus committed-save/reload failure.
- Real-TUI verification: exercised the compiled binary in an 80×24 PTY, created Low/Medium/High tasks, edited title/description/priority together, used arrows and h/l at both selector ends, cancelled priority-only changes, and checked unchanged checklist rows and task IDs/columns/positions directly in SQLite. After additional edits and cancellation across multiple tasks, restart preserved the deliberately unsorted Low/High/Medium sequence and all three details displays. Both 79×24 and 80×23 suspended editing/saving and retained the draft until size recovery.
- Failure verification: an injected SQLite writer lock retained the draft and displayed the complete diagnostics, read-only state, and exit/restart guidance at 80×24. Releasing the lock did not enable priority changes or retry. A separate invalid stored title caused reload failure after a successful priority commit; the draft remained visible without false success, and restart showed the actual committed value after repairing the injected invalid fixture. Exercised exits restored terminal attributes; SQLite integrity and foreign-key checks passed.
- Harness notes: two earlier PTY runs stopped on harness assumptions, not a product assertion: exact spaces in incrementally decoded output, then adjacent Esc/y bytes interpreted as an Alt sequence. Their artifacts are retained under `tmp/issue04-priority.AEZqOwXU/` and `tmp/issue04-priority.WnN94LzU/`. The corrected run and multi-task extension passed; their successful-run fixtures were removed afterward.
- Review boundary: agent implementation and verification are complete; human code review and real-terminal/IME confirmation remain pending. No Issue 04 commit has been made.
