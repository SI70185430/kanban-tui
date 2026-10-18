use rusqlite::Connection;

use super::{Error, Result};
use crate::model::{Board, ChecklistItemDraft, Column, Priority, Task, TaskDraft, TaskId};

const TASKS: &str = "CREATE TABLE tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK(id > 0),
    title TEXT NOT NULL CHECK(
        title <> ''
        AND instr(title, char(13)) = 0
        AND instr(title, char(10)) = 0
    ),
    description TEXT NOT NULL,
    column_key TEXT NOT NULL CHECK(column_key IN ('todo', 'in_progress', 'done')),
    priority TEXT NOT NULL CHECK(priority IN ('high', 'medium', 'low')),
    position INTEGER NOT NULL CHECK(position >= 0),
    UNIQUE(column_key, position)
) STRICT";

const ITEMS: &str = "CREATE TABLE checklist_items (
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    position INTEGER NOT NULL CHECK(position >= 0),
    text TEXT NOT NULL CHECK(text <> ''),
    checked INTEGER NOT NULL CHECK(checked IN (0, 1)),
    PRIMARY KEY(task_id, position)
) STRICT";

pub(super) fn create(connection: &Connection) -> Result<()> {
    connection.execute_batch(TASKS)?;
    connection.execute_batch(ITEMS)?;
    connection.execute_batch("PRAGMA application_id=0x4B425455; PRAGMA user_version=1;")?;
    Ok(())
}

pub(super) fn identify(connection: &Connection) -> Result<()> {
    let application: i64 = connection.query_row("PRAGMA application_id", [], |r| r.get(0))?;
    let version: i64 = connection.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let journal: String = connection.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
    if application != 0x4B425455 || version != 1 || journal != "delete" {
        return Err(Error::Unsupported(
            "application, schema version, or journal mode differs",
        ));
    }
    Ok(())
}

pub(super) fn load(connection: &Connection) -> Result<Board> {
    let mut board = Board::default();
    visit_tasks(connection, |task| {
        board.columns[task.column.index()].push(task)
    })?;
    Ok(board)
}

fn visit_tasks(connection: &Connection, mut visit: impl FnMut(Task)) -> Result<()> {
    let mut tasks = connection.prepare(
        "SELECT id,title,description,column_key,priority,position FROM tasks
         ORDER BY CASE column_key WHEN 'todo' THEN 0 WHEN 'in_progress' THEN 1 WHEN 'done' THEN 2 ELSE 3 END,position",
    )?;
    let mut items = connection.prepare(
        "SELECT position,text,checked FROM checklist_items WHERE task_id=? ORDER BY position",
    )?;
    let mut rows = tasks.query([])?;
    let mut counts = [0_i64; 3];
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let column_value: String = row.get(3)?;
        let column = parse_column(&column_value)?;
        let priority_value: String = row.get(4)?;
        let priority = match priority_value.as_str() {
            "high" => Priority::High,
            "medium" => Priority::Medium,
            "low" => Priority::Low,
            _ => return Err(Error::InvalidData("unknown priority")),
        };
        if id <= 0 || row.get::<_, i64>(5)? != counts[column.index()] {
            return Err(Error::InvalidData(
                "invalid task ID or non-contiguous task positions",
            ));
        }
        counts[column.index()] = counts[column.index()]
            .checked_add(1)
            .ok_or(Error::InvalidPosition)?;
        let mut draft = TaskDraft {
            title: row.get(1)?,
            description: row.get(2)?,
            priority,
            checklist: Vec::new(),
        };
        let mut checklist = items.query([id])?;
        while let Some(item) = checklist.next()? {
            let checked: i64 = item.get(2)?;
            if item.get::<_, i64>(0)? != position(draft.checklist.len())?
                || !(0..=1).contains(&checked)
            {
                return Err(Error::InvalidData(
                    "invalid checklist position or checked value",
                ));
            }
            draft.checklist.push(ChecklistItemDraft {
                text: item.get(1)?,
                checked: checked == 1,
            });
        }
        let content = draft
            .validate()
            .map_err(|_| Error::InvalidData("stored form violates model rules"))?;
        visit(Task {
            id: TaskId(id),
            column,
            content,
        });
    }
    Ok(())
}

pub(super) fn column_value(column: Column) -> &'static str {
    match column {
        Column::Todo => "todo",
        Column::InProgress => "in_progress",
        Column::Done => "done",
    }
}

pub(super) fn parse_column(value: &str) -> Result<Column> {
    match value {
        "todo" => Ok(Column::Todo),
        "in_progress" => Ok(Column::InProgress),
        "done" => Ok(Column::Done),
        _ => Err(Error::InvalidData("unknown column")),
    }
}

pub(super) fn priority_value(priority: Priority) -> &'static str {
    match priority {
        Priority::High => "high",
        Priority::Medium => "medium",
        Priority::Low => "low",
    }
}

pub(super) fn position(value: usize) -> Result<i64> {
    i64::try_from(value).map_err(|_| Error::InvalidPosition)
}
