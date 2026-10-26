use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use kanban_tui::model::{ChecklistItemDraft, Column, Priority, TaskContent, TaskDraft};
use kanban_tui::store::{Error, Store};
use rusqlite::Connection;

struct Project {
    path: PathBuf,
    _isolation: MutexGuard<'static, ()>,
}

impl Project {
    fn new() -> Self {
        // A concurrent fork can briefly inherit another fixture's flock until
        // exec. Isolate fixture lifetimes from the process-death test's spawn.
        static ISOLATION: Mutex<()> = Mutex::new(());
        let isolation = ISOLATION.lock().unwrap();
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "kanban-store-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self {
            path,
            _isolation: isolation,
        }
    }
    fn path(&self) -> &Path {
        &self.path
    }
    fn db(&self) -> PathBuf {
        self.path.join(".kanban-tui/board.sqlite3")
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap();
    }
}

fn form(title: &str, priority: Priority) -> TaskContent {
    TaskDraft {
        title: title.to_owned(),
        description: "\n説明\r\n詳細\0".to_owned(),
        priority,
        checklist: vec![
            ChecklistItemDraft {
                text: "　確認\n補足　".to_owned(),
                checked: true,
            },
            ChecklistItemDraft {
                text: "未確認".to_owned(),
                checked: false,
            },
        ],
    }
    .validate()
    .unwrap()
}

#[test]
fn store_errors_preserve_typed_causes_through_uncertain_results() {
    use std::error::Error as _;

    let io_error: Error = std::io::Error::from(std::io::ErrorKind::PermissionDenied).into();
    let uncertain = Error::Uncertain(Box::new(io_error));
    let nested = uncertain
        .source()
        .unwrap()
        .downcast_ref::<Box<Error>>()
        .unwrap();
    assert_eq!(
        nested
            .source()
            .unwrap()
            .downcast_ref::<std::io::Error>()
            .unwrap()
            .kind(),
        std::io::ErrorKind::PermissionDenied
    );

    let sql_error: Error = rusqlite::Error::InvalidQuery.into();
    assert!(matches!(
        sql_error
            .source()
            .unwrap()
            .downcast_ref::<rusqlite::Error>(),
        Some(rusqlite::Error::InvalidQuery)
    ));
    assert!(Error::Stopped.source().is_none());
}

#[test]
fn title_boundary_survives_reopen_and_overlong_stored_titles_are_not_truncated() {
    let project = Project::new();
    let title = "日".repeat(39);
    let mut store = Store::create(project.path()).unwrap();
    store
        .create_task(Column::Todo, &form(&title, Priority::Medium))
        .unwrap();
    drop(store);
    let mut store = Store::open(project.path()).unwrap();
    assert_eq!(
        store.load().unwrap().column(Column::Todo)[0]
            .content()
            .as_draft()
            .title,
        title
    );
    drop(store);

    let overlong = format!("{title}追");
    let connection = Connection::open(project.db()).unwrap();
    connection
        .execute("UPDATE tasks SET title = ?1", [&overlong])
        .unwrap();
    drop(connection);
    let mut store = Store::open(project.path()).unwrap();
    assert!(matches!(store.load(), Err(Error::InvalidData(_))));
    drop(store);
    let connection = Connection::open(project.db()).unwrap();
    let stored: String = connection
        .query_row("SELECT title FROM tasks", [], |row| row.get(0))
        .unwrap();
    assert_eq!(stored, overlong);
}

#[test]
fn saves_whole_forms_and_manual_order_across_reopen_without_reusing_ids() {
    let project = Project::new();
    let mut store = Store::create(project.path()).unwrap();
    let a = store
        .create_task(Column::Todo, &form("　作業A \t", Priority::Low))
        .unwrap();
    let b = store
        .create_task(Column::Todo, &form("作業B", Priority::High))
        .unwrap();
    let c = store
        .create_task(Column::Done, &form("作業C", Priority::Medium))
        .unwrap();
    store.move_task(b, Column::Todo, 0).unwrap();
    let mut edited = form("作業Bの編集", Priority::Low).into_draft();
    edited.checklist.swap(0, 1);
    edited.checklist[0].checked = true;
    edited.checklist.remove(1);
    let edited = edited.validate().unwrap();
    store.edit_task(b, &edited).unwrap();
    store.move_task(a, Column::Done, 0).unwrap();
    store.delete_task(c).unwrap();
    let d = store
        .create_task(Column::InProgress, &form("作業D", Priority::Medium))
        .unwrap();
    assert!(d.get() > c.get());
    let before = store.load().unwrap();
    assert_eq!(before.column(Column::Todo)[0].id(), b);
    assert_eq!(before.column(Column::Todo)[0].content(), &edited);
    assert_eq!(before.column(Column::Done)[0].id(), a);
    assert_eq!(before.column(Column::Done)[0].column(), Column::Done);
    assert_eq!(
        before.column(Column::Done)[0].content(),
        &form("　作業A \t", Priority::Low)
    );
    assert_eq!(before.column(Column::InProgress)[0].id(), d);
    drop(store);
    let mut reopened = Store::open(project.path()).unwrap();
    assert_eq!(reopened.load().unwrap(), before);
    drop(reopened);
    let sql = Connection::open(project.db()).unwrap();
    assert_eq!(
        sql.query_row(
            "SELECT count(*) FROM checklist_items WHERE task_id=?",
            [c.get()],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert!(
        !sql.prepare("PRAGMA foreign_key_check")
            .unwrap()
            .exists([])
            .unwrap()
    );
}

#[test]
fn rejects_unknown_versions_on_open_and_invalid_forms_on_load_without_app_writes() {
    let changes = [
        "PRAGMA user_version=2",
        "PRAGMA application_id=0",
        "UPDATE tasks SET title='　\t'",
        "UPDATE checklist_items SET text='　'",
        "UPDATE tasks SET position=4",
        "UPDATE checklist_items SET position=9 WHERE position=1",
        "PRAGMA ignore_check_constraints=ON; UPDATE tasks SET priority='unknown'",
    ];
    for change in changes {
        let project = Project::new();
        let mut store = Store::create(project.path()).unwrap();
        store
            .create_task(Column::Todo, &form("保持する作業", Priority::Medium))
            .unwrap();
        drop(store);
        let sql = Connection::open(project.db()).unwrap();
        sql.execute_batch(change).unwrap();
        drop(sql);
        let bytes = fs::read(project.db()).unwrap();
        assert!(
            matches!(
                Store::open(project.path()).and_then(|mut store| store.load()),
                Err(Error::Unsupported(_) | Error::InvalidData(_))
            ),
            "{change}"
        );
        assert_eq!(fs::read(project.db()).unwrap(), bytes, "{change}");
    }
}

#[test]
fn locks_for_the_entire_session_and_never_unlinks_the_lock_file() {
    let project = Project::new();
    let store = Store::create(project.path()).unwrap();
    assert!(matches!(Store::open(project.path()), Err(Error::Locked)));
    drop(store);
    assert!(project.path().join(".kanban-tui/board.lock").is_file());
    let mut store = Store::open(project.path()).unwrap();
    let id = store
        .create_task(Column::Done, &form("lock解放後の作業", Priority::Medium))
        .unwrap();
    assert_eq!(store.load().unwrap().column(Column::Done)[0].id(), id);
}

#[test]
fn busy_commit_rolls_back_and_stops_until_the_board_is_reopened() {
    let project = Project::new();
    let mut store = Store::create(project.path()).unwrap();
    let old = form("元の作業", Priority::Medium);
    let id = store.create_task(Column::Todo, &old).unwrap();
    let reader = Connection::open(project.db()).unwrap();
    reader.execute_batch("BEGIN; SELECT * FROM tasks;").unwrap();
    let mut input = form("保存できなかった入力", Priority::High).into_draft();
    input.checklist.reverse();
    input.checklist[0].text = "入力を保持する".to_owned();
    let input = input.validate().unwrap();
    // A second reader is fault injection for a failed COMMIT, not supported
    // external-tool use. SQL failures retain SQLite's original diagnostics.
    assert!(
        matches!(store.edit_task(id, &input), Err(Error::Sql(rusqlite::Error::SqliteFailure(e, _))) if e.code == rusqlite::ErrorCode::DatabaseBusy)
    );
    assert!(matches!(store.load(), Err(Error::Stopped)));
    assert!(matches!(store.edit_task(id, &input), Err(Error::Stopped)));
    reader.execute_batch("COMMIT").unwrap();
    drop(reader);
    drop(store);
    let mut store = Store::open(project.path()).unwrap();
    assert_eq!(
        store.load().unwrap().column(Column::Todo)[0].content(),
        &old
    );
    store.edit_task(id, &input).unwrap();
    assert_eq!(
        store.load().unwrap().column(Column::Todo)[0].content(),
        &input
    );
}

#[test]
fn failed_begin_stops_the_store_without_changing_the_saved_form() {
    let project = Project::new();
    let mut store = Store::create(project.path()).unwrap();
    let old = form("確定済み", Priority::Medium);
    let id = store.create_task(Column::Todo, &old).unwrap();
    let before = store.load().unwrap();
    // Fault injection: deny BEGIN IMMEDIATE before any application writes.
    let writer = Connection::open(project.db()).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    let input = form("未保存の入力", Priority::High);
    assert!(
        matches!(store.edit_task(id, &input), Err(Error::Sql(rusqlite::Error::SqliteFailure(e, _))) if e.code == rusqlite::ErrorCode::DatabaseBusy)
    );
    writer.execute_batch("ROLLBACK").unwrap();
    drop(writer);
    assert!(matches!(store.edit_task(id, &input), Err(Error::Stopped)));
    assert!(matches!(store.load(), Err(Error::Stopped)));
    drop(store);
    assert_eq!(Store::open(project.path()).unwrap().load().unwrap(), before);
    assert_eq!(input, form("未保存の入力", Priority::High));
}

#[test]
fn rejected_moves_and_missing_tasks_leave_existing_order_and_content_unchanged() {
    let project = Project::new();
    let mut store = Store::create(project.path()).unwrap();
    let a = store
        .create_task(Column::Todo, &form("A", Priority::High))
        .unwrap();
    let b = store
        .create_task(Column::Todo, &form("B", Priority::Low))
        .unwrap();
    let before = store.load().unwrap();
    assert!(matches!(
        store.move_task(a, Column::Done, 1),
        Err(Error::InvalidPosition)
    ));
    assert!(matches!(store.load(), Err(Error::Stopped)));
    drop(store);
    let mut store = Store::open(project.path()).unwrap();
    assert_eq!(store.load().unwrap(), before);
    assert!(matches!(
        store.move_task(b, Column::Todo, 2),
        Err(Error::InvalidPosition)
    ));
    assert!(matches!(store.load(), Err(Error::Stopped)));
    drop(store);
    let mut store = Store::open(project.path()).unwrap();
    assert_eq!(store.load().unwrap(), before);
    store.delete_task(b).unwrap();
    assert!(
        matches!(store.edit_task(b, &form("存在しない作業", Priority::Medium)), Err(Error::MissingTask(id)) if id == b)
    );
    assert!(matches!(store.load(), Err(Error::Stopped)));
    drop(store);
    let mut store = Store::open(project.path()).unwrap();
    assert_eq!(
        store.load().unwrap().column(Column::Todo)[0].content(),
        before.column(Column::Todo)[0].content()
    );
}

#[test]
fn open_never_creates_and_create_never_overwrites_an_existing_database() {
    let project = Project::new();
    assert!(matches!(Store::open(project.path()), Err(Error::Io(_))));
    assert!(!project.path().join(".kanban-tui").exists());
    let mut store = Store::create(project.path()).unwrap();
    let id = store
        .create_task(Column::Todo, &form("既存DB", Priority::Medium))
        .unwrap();
    drop(store);
    let bytes = fs::read(project.db()).unwrap();
    assert!(
        matches!(Store::create(project.path()), Err(Error::Io(e)) if e.kind() == std::io::ErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read(project.db()).unwrap(), bytes);
    let mut reopened = Store::open(project.path()).unwrap();
    assert_eq!(reopened.load().unwrap().column(Column::Todo)[0].id(), id);
}

#[test]
fn native_rollback_after_process_death_restores_the_committed_form() {
    const CHILD_PROJECT: &str = "KANBAN_TEST_CRASH_PROJECT";
    if let Some(path) = std::env::var_os(CHILD_PROJECT) {
        use std::io::Write;
        let project = PathBuf::from(path);
        let connection = Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
        connection
            .execute_batch("PRAGMA cache_size=1; PRAGMA cache_spill=ON; PRAGMA synchronous=EXTRA; BEGIN IMMEDIATE")
            .unwrap();
        connection
            .execute(
                "UPDATE tasks SET title='未確定', description=?",
                ["x".repeat(200_000)],
            )
            .unwrap();
        connection
            .execute_batch("DELETE FROM checklist_items")
            .unwrap();
        println!("UNCOMMITTED_WRITE_READY");
        std::io::stdout().flush().unwrap();
        loop {
            std::thread::park();
        }
    }

    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let project = Project::new();
    let mut store = Store::create(project.path()).unwrap();
    store
        .create_task(Column::Todo, &form("確定済み", Priority::High))
        .unwrap();
    let before = store.load().unwrap();
    drop(store);
    let bytes = fs::read(project.db()).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "native_rollback_after_process_death_restores_the_committed_form",
            "--nocapture",
        ])
        .env(CHILD_PROJECT, project.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let output = BufReader::new(child.stdout.take().unwrap());
    let mut ready = false;
    for line in output.lines() {
        if line.unwrap().ends_with("UNCOMMITTED_WRITE_READY") {
            ready = true;
            break;
        }
    }
    // Kill before assertions so failed checks cannot leave a worker behind.
    child.kill().unwrap();
    let status = child.wait().unwrap();
    assert!(ready, "child did not reach an uncommitted write");
    assert!(!status.success());
    let journal = project.path().join(".kanban-tui/board.sqlite3-journal");
    assert!(fs::metadata(&journal).unwrap().len() > 512);
    assert_ne!(
        fs::read(project.db()).unwrap(),
        bytes,
        "dirty pages must reach disk"
    );
    let mut reopened = Store::open(project.path()).unwrap();
    assert_eq!(reopened.load().unwrap(), before);
    assert!(!journal.exists());
    let new_id = reopened
        .create_task(Column::Done, &form("再開後", Priority::Low))
        .unwrap();
    let after = reopened.load().unwrap();
    assert_eq!(after.column(Column::Done)[0].id(), new_id);
    drop(reopened);
    assert_eq!(Store::open(project.path()).unwrap().load().unwrap(), after);
}
