# 05: All checklist operations

**What to build:** Edit a task's single-level checklist in a form, and persist and display it independently of task status. Covers AC03 and AC07 in [the spec](../spec.md).

**Blocked by:** 02: Task details, editing, and confirmed deletion.

**Status:** ready-for-agent

- [ ] Display the checklist in task details. In the form, support adding items, editing labels, toggling checked states, reordering, and deleting items.
- [ ] Confirm the checklist and other task edits as one form save operation. Do not save in-progress edits or cancelled changes.
- [ ] Preserve multiline item labels and leading and trailing whitespace. If an item is empty or consists only of Unicode whitespace, do not confirm; identify the item and retain all form input, including labels and checked states. Do not automatically omit items; allow correction or explicit deletion. Allow zero items.
- [ ] Checked states are independent of task status. Checking all items must not automatically complete the task, and completed tasks may retain unchecked items.
- [ ] Display the count of checked items on cards. Retain confirmed labels, checked states, ordering, and deletions after restart.
- [ ] Observe all operations and cancellation in the real TUI, verify independence using fixtures with different task statuses, and record the results in Comments. Do not turn fixture counts into storage limits.

## Comments

### チェック項目の入力規則の決定

- 利用者は複数行の文言を許可し、空文字・Unicode空白だけの項目は「エラーにして入力を残す」を選択した。前後の空白を保持する決定も維持する。specと上記受入条件へ反映した。modelでの検証結果は [ticket 01](01-first-run-and-persistence.md) を参照。TUI・DBでの対応は未実装で、Status・完了チェックは変更していない。
