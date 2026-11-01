# 08: Small terminals, resizing, and terminal restoration

**What to build:** Support operation at 80×24 with a display that does not depend on color. When the terminal becomes too small, hide form input and suspend all normal operations while protecting drafts and editor state. Permit only the cancellation and exit operations specified below, and allow continuation after recovery without lifting a DB-failure stop. Keep the shell usable after exit. Covers AC06 and the terminal-restoration user story in [the spec](../spec.md).

**Blocked by:** 05: All checklist operations.

**Status:** ready-for-agent

- [ ] Support the main operations on the board, in task details, in forms, and in checklists at 80 columns × 24 rows.
- [ ] Distinguish task status, priority, selection, and checked states through text or symbols as well as color, rather than relying on color alone.
- [ ] Below 80 columns or 24 rows, hide form input and suspend board selection, help switching, cursor movement, selection, copying, editing, cut/paste, Undo/Redo, and saving. Within forms, accept only unmodified Esc: cancel a normal form or exit after a DB failure. Outside forms, accept only q/Ctrl-C exit. Retain form and checklist-item drafts, cursor, selection, history, and the internal clipboard across resizing; allow the same edit to resume after size recovery unless DB operations have stopped.
- [ ] Resizing must not implicitly save, delete, or discard anything, or write unconfirmed drafts to the DB.
- [ ] Restore terminal state on normal exit and handled error exits, keeping shell input and display usable afterward.
- [ ] Observe 80×24 operation, non-color display, shrinking and recovery during editing, and the terminal after exit in the real TUI/PTY. Record results and unverified items in Comments.

## Comments

### Small-terminal interaction policy correction

- The user approved warning-only display below 80 columns or 24 rows, with only Esc cancellation in normal forms, Esc exit after a DB failure, and q/Ctrl-C exit outside forms. This supersedes the previous allowance for navigation, selection, and copying while undersized.
- The current title-creation path implements this policy. Regression tests cover 79×24, 80×23, and 1×1. Real-PTY checks cover shrinking in both dimensions, recovery and saving with preserved editor/clipboard state, cancellation without saving, DB-failure exit without another write, and terminal restoration on the exercised exits. Detailed evidence is recorded in [issue 01](01-first-run-and-persistence.md).
- This does not complete the broader task-detail, checklist, non-color, or abnormal-exit verification requirements above. Leave their checkboxes and this issue's status unchanged.
