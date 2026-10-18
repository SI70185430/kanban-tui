//! Project-local persistence with one connection and a non-waiting lifetime lock.
//! Ordinary opens never create a database; SQLite may perform native hot rollback.
//! Call `create` only after the caller has confirmed the displayed destination.
//! External edits/replacement are unsupported. Any operation failure stops the session.

mod files;
mod schema;

use std::fmt;
use std::fs::OpenOptions;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use crate::model::{Board, Column, TaskContent, TaskId};
use files::Lease;
use schema::{column_value, position, priority_value};

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Sql(rusqlite::Error),
    ReadOnly,
    Locked,
    Stopped,
    Unsupported(&'static str),
    InvalidData(&'static str),
    MissingTask(TaskId),
    InvalidPosition,
    /// Commit/rollback was not conclusive. Do not retry automatically or tell
    /// the user that the database is unchanged.
    Uncertain(Box<Error>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "操作を続行できません。入力を破棄せず、保存結果を確認して開き直してください。詳細: ",
        )?;
        self.detail(f)
    }
}

impl Error {
    // Diagnostics vary; the caller's failure policy does not.
    fn detail(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "ファイル操作に失敗しました: {e}"),
            Self::Sql(e) => write!(f, "DB操作に失敗しました: {e}"),
            Self::ReadOnly => f.write_str("DBを書込み可能な状態で開けません"),
            Self::Locked => f.write_str("このボードは別のprocessで使用中です"),
            Self::Stopped => f.write_str("このボードの操作は停止しています"),
            Self::Unsupported(reason) => write!(f, "非対応のDB形式です: {reason}"),
            Self::InvalidData(reason) => write!(f, "DBまたはprojectの内容が不正です: {reason}"),
            Self::MissingTask(id) => write!(f, "タスク {} がありません", id.get()),
            Self::InvalidPosition => f.write_str("指定した位置が範囲外です"),
            Self::Uncertain(e) => {
                f.write_str("保存結果を確定できません: ")?;
                e.detail(f)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Sql(e) => Some(e),
            Self::Uncertain(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

/// All failed operations stop this Store. Keep the draft and reopen explicitly.
pub struct Store {
    // Declaration order closes SQLite before releasing the board lock.
    connection: Connection,
    _lease: Lease,
    stopped: bool,
}

impl Store {
    /// Creates only at `<project>/.kanban-tui/board.sqlite3`, never overwriting.
    /// The project must already exist. Failed creation is not silently removed.
    pub fn create(project: &Path) -> Result<Self> {
        let lease = Lease::acquire(project, true)?;
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lease.database)?;
        file.sync_all()?;
        drop(file);
        let connection = connect(&lease.database)?;
        configure(&connection)?;
        let mut store = Self {
            connection,
            _lease: lease,
            stopped: false,
        };
        store.transaction(true, schema::create)?;
        store._lease.sync_directory()?;
        Ok(store)
    }

    /// Opens an existing database without CREATE or migrations. SQLite's native
    /// rollback may run before identity checks. `load` validates stored forms.
    pub fn open(project: &Path) -> Result<Self> {
        let lease = Lease::acquire(project, false)?;
        if !std::fs::symlink_metadata(&lease.database)?.is_file() {
            return Err(Error::InvalidData("database is not a regular file"));
        }
        let connection = connect(&lease.database)?;
        configure(&connection)?;
        let mut store = Self {
            connection,
            _lease: lease,
            stopped: false,
        };
        store.transaction(false, schema::identify)?;
        Ok(store)
    }

    /// A fresh owned snapshot.
    pub fn load(&mut self) -> Result<Board> {
        self.transaction(false, schema::load)
    }

    /// The caller retains the validated form on every failure: it is borrowed,
    /// not consumed. An ID is returned only after commit.
    pub fn create_task(&mut self, column: Column, content: &TaskContent) -> Result<TaskId> {
        self.transaction(true, |connection| {
            let draft = content.as_draft();
            let next: i64 = connection.query_row("SELECT count(*) FROM tasks WHERE column_key=?", [column_value(column)], |r| r.get(0))?;
            connection.execute(
                "INSERT INTO tasks(title,description,column_key,priority,position) VALUES(?,?,?,?,?)",
                params![draft.title, draft.description, column_value(column), priority_value(draft.priority), next],
            )?;
            let id = TaskId(connection.last_insert_rowid());
            replace_items(connection, id, content)?;
            Ok(id)
        })
    }

    pub fn edit_task(&mut self, id: TaskId, content: &TaskContent) -> Result<()> {
        self.transaction(true, |connection| {
            let draft = content.as_draft();
            let changed = connection.execute(
                "UPDATE tasks SET title=?,description=?,priority=? WHERE id=?",
                params![
                    draft.title,
                    draft.description,
                    priority_value(draft.priority),
                    id.get()
                ],
            )?;
            if changed != 1 {
                return Err(Error::MissingTask(id));
            }
            replace_items(connection, id, content)
        })
    }

    pub fn delete_task(&mut self, id: TaskId) -> Result<()> {
        self.transaction(true, |connection| {
            let column = task_column(connection, id)?;
            connection.execute("DELETE FROM tasks WHERE id=?", [id.get()])?;
            let order = ordered_ids(connection, column)?;
            set_order(connection, column, &order)
        })
    }

    /// Moves to an absolute zero-based index in the destination's final list.
    /// Same-column moves implement reorder. Cross-column moves may append.
    pub fn move_task(&mut self, id: TaskId, destination: Column, index: usize) -> Result<()> {
        self.transaction(true, |connection| {
            let source = task_column(connection, id)?;
            let mut source_order = ordered_ids(connection, source)?;
            let old = source_order
                .iter()
                .position(|task| *task == id)
                .ok_or(Error::MissingTask(id))?;
            source_order.remove(old);
            if source == destination {
                if index > source_order.len() {
                    return Err(Error::InvalidPosition);
                }
                source_order.insert(index, id);
                return set_order(connection, source, &source_order);
            }
            let mut destination_order = ordered_ids(connection, destination)?;
            if index > destination_order.len() {
                return Err(Error::InvalidPosition);
            }
            let temporary = position(destination_order.len())?;
            connection.execute(
                "UPDATE tasks SET column_key=?,position=? WHERE id=?",
                params![column_value(destination), temporary, id.get()],
            )?;
            destination_order.insert(index, id);
            set_order(connection, source, &source_order)?;
            set_order(connection, destination, &destination_order)
        })
    }

    fn transaction<T>(
        &mut self,
        write: bool,
        operation: impl FnOnce(&Connection) -> Result<T>,
    ) -> Result<T> {
        if self.stopped {
            return Err(Error::Stopped);
        }
        let result = (|| {
            self.connection
                .execute_batch(if write { "BEGIN IMMEDIATE" } else { "BEGIN" })?;
            let value = match operation(&self.connection) {
                Ok(value) => value,
                Err(error) => return self.abort(error, false),
            };
            if let Err(error) = self.connection.execute_batch("COMMIT") {
                return self.abort(error.into(), true);
            }
            Ok(value)
        })();
        self.stopped = result.is_err();
        result
    }

    fn abort<T>(&self, error: Error, commit_attempted: bool) -> Result<T> {
        let already_ended = self.connection.is_autocommit();
        if !already_ended && let Err(rollback) = self.connection.execute_batch("ROLLBACK") {
            return Err(Error::Uncertain(Box::new(rollback.into())));
        }
        if !self.connection.is_autocommit() || (commit_attempted && already_ended) {
            return Err(Error::Uncertain(Box::new(error)));
        }
        Err(error)
    }
}

fn connect(path: &Path) -> Result<Connection> {
    // No CREATE, URI interpretation, shared cache or symbolic-link following.
    let connection = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    if connection.is_readonly("main")? {
        return Err(Error::ReadOnly);
    }
    Ok(connection)
}

fn configure(connection: &Connection) -> Result<()> {
    connection.busy_timeout(Duration::ZERO)?;
    connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=EXTRA;")?;
    let foreign_keys: i64 = connection.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    let synchronous: i64 = connection.query_row("PRAGMA synchronous", [], |r| r.get(0))?;
    let timeout: i64 = connection.query_row("PRAGMA busy_timeout", [], |r| r.get(0))?;
    let journal: String = connection.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
    if (foreign_keys, synchronous, timeout, journal.as_str()) != (1, 3, 0, "delete") {
        return Err(Error::Unsupported("SQLite settings did not take effect"));
    }
    Ok(())
}

fn task_column(connection: &Connection, id: TaskId) -> Result<Column> {
    let value: Option<String> = connection
        .query_row("SELECT column_key FROM tasks WHERE id=?", [id.get()], |r| {
            r.get(0)
        })
        .optional()?;
    schema::parse_column(value.as_deref().ok_or(Error::MissingTask(id))?)
}

fn ordered_ids(connection: &Connection, column: Column) -> Result<Vec<TaskId>> {
    let mut statement =
        connection.prepare("SELECT id FROM tasks WHERE column_key=? ORDER BY position")?;
    let rows = statement.query_map([column_value(column)], |r| r.get::<_, i64>(0).map(TaskId))?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

fn set_order(connection: &Connection, column: Column, order: &[TaskId]) -> Result<()> {
    let max: Option<i64> = connection.query_row(
        "SELECT max(position) FROM tasks WHERE column_key=?",
        [column_value(column)],
        |r| r.get(0),
    )?;
    let Some(max) = max else {
        return Ok(());
    };
    let base = max.checked_add(1).ok_or(Error::InvalidPosition)?;
    max.checked_add(base).ok_or(Error::InvalidPosition)?;
    connection.execute(
        "UPDATE tasks SET position=position+? WHERE column_key=?",
        params![base, column_value(column)],
    )?;
    let mut update = connection.prepare("UPDATE tasks SET position=? WHERE id=?")?;
    for (index, id) in order.iter().enumerate() {
        update.execute(params![position(index)?, id.get()])?;
    }
    Ok(())
}

fn replace_items(connection: &Connection, id: TaskId, content: &TaskContent) -> Result<()> {
    connection.execute("DELETE FROM checklist_items WHERE task_id=?", [id.get()])?;
    let mut insert = connection
        .prepare("INSERT INTO checklist_items(task_id,position,text,checked) VALUES(?,?,?,?)")?;
    for (index, item) in content.as_draft().checklist.iter().enumerate() {
        insert.execute(params![id.get(), position(index)?, item.text, item.checked])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ChecklistItemDraft, Priority, TaskDraft};

    #[test]
    fn sqlite_full_mid_form_preserves_the_previous_form_and_borrowed_input() {
        let path = std::env::temp_dir().join(format!(
            "kanban-full-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        let mut store = Store::create(&path).unwrap();
        let original = TaskDraft {
            title: "保存済み".into(),
            description: "元の説明".into(),
            priority: Priority::Low,
            checklist: vec![ChecklistItemDraft {
                text: "元の項目".into(),
                checked: true,
            }],
        }
        .validate()
        .unwrap();
        let id = store.create_task(Column::Todo, &original).unwrap();
        let pages: i64 = store
            .connection
            .query_row("PRAGMA page_count", [], |r| r.get(0))
            .unwrap();
        // Capacity fault injection only; the public edit operation is unchanged.
        store
            .connection
            .pragma_update(None, "max_page_count", pages)
            .unwrap();
        let input = TaskDraft {
            title: "変更後".into(),
            description: "変更後の説明".into(),
            priority: Priority::High,
            checklist: vec![ChecklistItemDraft {
                text: "大きい項目".repeat(100_000),
                checked: false,
            }],
        }
        .validate()
        .unwrap();
        assert!(
            matches!(store.edit_task(id, &input), Err(Error::Sql(rusqlite::Error::SqliteFailure(e, _))) if e.code == rusqlite::ErrorCode::DiskFull)
        );
        assert_eq!(input.as_draft().title, "変更後");
        assert_eq!(
            input.as_draft().checklist[0].text,
            "大きい項目".repeat(100_000)
        );
        assert!(matches!(store.load(), Err(Error::Stopped)));
        assert!(matches!(store.edit_task(id, &input), Err(Error::Stopped)));
        drop(store);
        let mut reopened = Store::open(&path).unwrap();
        assert_eq!(
            reopened.load().unwrap().column(Column::Todo)[0].content(),
            &original
        );
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }
}
