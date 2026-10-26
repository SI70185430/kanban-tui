# kanban_tui

Kanban terminology for individuals managing their work by project.

## Language

**Task (タスク)**:
A unit of work whose progress the user tracks. Distinct from a ticket used to develop the product.
_Avoid_: TODO (as a name for the task as a whole), development ticket

**Board (ボード)**:
A unit for managing one project's tasks, arranged in columns by progress.
_Avoid_: Project (as a name for the board itself)

**Column (列)**:
A section of a board containing tasks with the same task status. The three columns are Not Started (未着手), In Progress (作業中), and Done (完了).
_Avoid_: Lane

**Task Status (タスクの状態)**:
A task's progress category: Not Started (未着手), In Progress (作業中), or Done (完了), matching the column it belongs to. Distinct from a development ticket's triage status.
_Avoid_: Approval status, triage status

**Priority (優先度)**:
A task's importance category: High (高), Medium (中), or Low (低). Distinct from its manual ordering within a column.
_Avoid_: Rank

**Checklist (チェックリスト)**:
A single-level list of items to check, belonging to one task. Item checked states are independent of task status.
_Avoid_: Subtask

**Checklist Item (チェック項目)**:
One item in a checklist, with label text and a checked state. Not a task with its own task status or priority.
_Avoid_: Child task
