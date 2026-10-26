# 08: Small terminals, resizing, and terminal restoration

**What to build:** Support operation at 80×24 with a display that does not depend on color. When the terminal becomes too small, suspend board selection, help switching, input changes, and saving while protecting drafts; retain the navigation, copying, cancellation, and exit operations specified below, and allow continuation after recovery. Keep the shell usable after exit. Covers AC06 and the terminal-restoration user story in [the spec](../spec.md).

**Blocked by:** 05: All checklist operations.

**Status:** ready-for-agent

- [ ] Support the main operations on the board, in task details, in forms, and in checklists at 80 columns × 24 rows.
- [ ] Distinguish task status, priority, selection, and checked states through text or symbols as well as color, rather than relying on color alone.
- [ ] Below 80 columns or 24 rows, suspend board selection, help switching, input changes (including cut, paste, and Undo/Redo), and saving, retaining form and checklist-item drafts. Allow form cursor movement, selection, copying, and Esc under the existing cancellation and discard-confirmation rules. Outside forms, allow q/Ctrl-C exit; within forms, Ctrl-C remains copy, not exit. Allow resuming the same edit after the size recovers.
- [ ] Resizing must not implicitly save, delete, or discard anything, or write unconfirmed drafts to the DB.
- [ ] Restore terminal state on normal exit and handled error exits, keeping shell input and display usable afterward.
- [ ] Observe 80×24 operation, non-color display, shrinking and recovery during editing, and the terminal after exit in the real TUI/PTY. Record results and unverified items in Comments.
