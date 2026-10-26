# 07: Japanese input, paste, all keys, and help

**What to build:** Provide a consistent TUI and Japanese help so that every operation screen is usable in Japanese and input characters are not confused with operation keys. Covers AC05 in [the spec](../spec.md). Do not defer Japanese display needed by earlier tickets; verify integration across all modes here.

**Blocked by:** 03: Moving tasks between columns and manual ordering; 04: Task priority and card display; 05: All checklist operations; 06: Search and actions while filtered.

**Status:** ready-for-agent

- [ ] Support Japanese input, paste, editing, and display in titles, descriptions, checklist items, and search. Save and redisplay multiline descriptions.
- [ ] Treat hjkl and similar keys as characters during input, and Enter as a newline in the description field. Do not misinterpret pasted content as operations such as moving, deleting, or exiting.
- [ ] Support arrows/hjkl, n/e/d, Enter/o, m, J/K, /, ?, and q on the board. Use Enter to save the current title-only creation form, and Tab for field navigation and Ctrl+s for saving multi-field creation and editing forms. Enter in the description field remains a newline. Esc on each screen must behave as specified.
- [ ] Confirm discarding when cancelling unsaved changes. Keys such as q in input mode must not cause an unintended exit.
- [ ] Use ? to display Japanese help describing current operations and matching the implemented keys.
- [ ] Observe Japanese input, paste, newlines, and keys in all modes in the real TUI/PTY. Also check saved contents after restart, and record the results in Comments. Tests of stored strings alone are not evidence of the input UI.
