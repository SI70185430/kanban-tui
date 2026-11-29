# 08: Small terminals, resizing, and terminal restoration

**What to build:** Support operation at 80×24 with a display that does not depend on color. When the terminal becomes too small, hide form input and suspend all normal operations while protecting drafts and editor state. Permit only the cancellation and exit operations specified below, and allow continuation after recovery without lifting a DB-failure stop. Keep the shell usable after exit. Covers AC06 and the terminal-restoration user story in [the spec](../spec.md).

**Blocked by:** 02: Task details, editing, and confirmed deletion; 03: Moving tasks between columns and manual ordering; 04: Task priority and card display. Deferred checklist UI is not a blocker.

**Status:** ready-for-agent

- [ ] Support the existing board, task details, creation/editing forms, delete confirmation, and move preview at 80 columns × 24 rows.
- [ ] Distinguish task status, priority, selection, and unconfirmed move state through text or symbols as well as color.
- [ ] Below 80 columns or 24 rows, hide form input and suspend ordinary operations, navigation, copying, editing, paste, saving, and confirmation. In forms, accept only unmodified Esc to close an unchanged form, request/cancel discard confirmation, or exit after DB failure; do not confirm discard until size recovery. Outside forms, accept only q/Ctrl-C exit. Retain drafts, cursor, selection, history, clipboard, and move/delete state across resize; size recovery never lifts a DB-failure stop.
- [ ] Resizing must not implicitly save, delete, or discard anything, or write unconfirmed drafts to the DB.
- [ ] Restore terminal state on normal exit and handled error exits, keeping shell input and display usable afterward.
- [ ] Observe 80×24 operation, non-color display, shrinking and recovery during editing, and the terminal after exit in the real TUI/PTY. Record results and unverified items in Comments.

## Comments

### Small-terminal interaction policy correction

- The user approved warning-only display below 80 columns or 24 rows, with only Esc cancellation in normal forms, Esc exit after a DB failure, and q/Ctrl-C exit outside forms. This supersedes the previous allowance for navigation, selection, and copying while undersized.
- The current title-creation path implements this policy. Regression tests cover 79×24, 80×23, and 1×1. Real-PTY checks cover shrinking in both dimensions, recovery and saving with preserved editor/clipboard state, cancellation without saving, DB-failure exit without another write, and terminal restoration on the exercised exits. Detailed evidence is recorded in [issue 01](01-first-run-and-persistence.md).
- This does not complete the broader task-detail, checklist, non-color, or abnormal-exit verification requirements above. Leave their checkboxes and this issue's status unchanged.

### Approved lean 1.0 scope cutoff

- Verify minimal size/non-color/terminal-restoration safeguards on existing features only. Checklist UI and exhaustive terminal/IME coverage are deferred or outside the agreed evidence scope. Historical Comments remain scoped observations; no criteria or status are completed by this decision.
