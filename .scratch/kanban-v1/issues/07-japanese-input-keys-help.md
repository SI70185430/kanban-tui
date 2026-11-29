# 07: Japanese input, paste, all keys, and help

**What to build:** Verify Japanese input, implemented keys, and Japanese help for the existing lean 1.0 operations, with only minimal safeguards required by AC05 in [the spec](../spec.md). Checklist UI and search are deferred and are not verification prerequisites.

**Blocked by:** 03: Moving tasks between columns and manual ordering; 04: Task priority and card display.

**Status:** ready-for-agent

- [ ] Support Japanese input, paste, editing, and display in titles and descriptions. Save and redisplay multiline descriptions. Human IME behavior must be distinguished from PTY input evidence.
- [ ] Treat hjkl and similar keys as characters during input, and Enter as a newline in the description field. Do not misinterpret pasted content as operations such as moving, deleting, or exiting.
- [ ] Support arrows/hjkl, n/e/d, Enter/o, m, ?, and q/Ctrl-C on the board as specified. In move preview, arrows/hjkl move, Enter/m confirms, and Esc cancels; J/K and / are not 1.0 controls. Use Tab/Shift-Tab for field navigation and Ctrl+s to save the whole creation/editing form. Title Enter does not save; description Enter inserts a newline. Esc must follow the current discard/exit policy.
- [ ] Confirm discarding when cancelling unsaved changes. Keys such as q in input mode must not cause an unintended exit.
- [ ] Use ? to display Japanese help describing current operations and matching the implemented keys.
- [ ] Observe Japanese input, paste, newlines, and keys in all modes in the real TUI/PTY. Also check saved contents after restart, and record the results in Comments. Tests of stored strings alone are not evidence of the input UI.

## Comments

### Approved lean 1.0 scope cutoff

- Limit this ticket to minimal safeguards and verification of implemented creation, editing, priority, details, deletion, movement, manual order, and persistence. Checklist UI/search and exhaustive environment coverage are not blockers. No runtime criteria or status were marked complete by this scope decision.
