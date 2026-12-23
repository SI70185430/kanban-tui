use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use kanban_tui::store::Store;

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "kanban-cli-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kb"));
        command.current_dir(&self.0).stdin(Stdio::null());
        command
    }

    fn db(&self) -> PathBuf {
        self.0.join(".kanban-tui/board.sqlite3")
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn piped_yes_cannot_create_a_board_or_change_project_files() {
    let project = Project::new();
    let root_ignore = project.0.join(".gitignore");
    fs::write(&root_ignore, b"/existing-rule/\n").unwrap();
    let mut child = project
        .command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Closing the read end before this write is legitimate: refusal does not
    // need to consume the piped confirmation.
    let _ = child.stdin.take().unwrap().write_all(b"y\n");
    assert!(!child.wait_with_output().unwrap().status.success());
    assert!(!project.0.join(".kanban-tui").exists());
    assert_eq!(fs::read(root_ignore).unwrap(), b"/existing-rule/\n");
}

#[test]
fn an_invalid_existing_database_is_not_replaced_or_given_ignore_rules() {
    let project = Project::new();
    fs::create_dir(project.0.join(".kanban-tui")).unwrap();
    let original = b"not a kanban database\0preserve these bytes";
    fs::write(project.db(), original).unwrap();
    assert!(!project.command().output().unwrap().status.success());
    assert_eq!(fs::read(project.db()).unwrap(), original);
    assert!(!project.0.join(".kanban-tui/.gitignore").exists());
}

#[test]
fn default_project_never_opens_a_parent_board() {
    let project = Project::new();
    drop(Store::create(Path::new(&project.0)).unwrap());
    let original = fs::read(project.db()).unwrap();
    let child = project.0.join("child");
    fs::create_dir(&child).unwrap();
    assert!(
        !project
            .command()
            .current_dir(&child)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!child.join(".kanban-tui").exists());
    assert_eq!(fs::read(project.db()).unwrap(), original);
}

#[test]
fn existing_board_requires_a_terminal_and_releases_its_lock_on_refusal() {
    let project = Project::new();
    drop(Store::create(&project.0).unwrap());
    let original = fs::read(project.db()).unwrap();
    let output = project.command().output().unwrap();
    assert!(!output.status.success());
    assert!(!output.stdout.contains(&0x1b));
    assert_eq!(fs::read(project.db()).unwrap(), original);
    assert!(!project.0.join(".kanban-tui/.gitignore").exists());
    let mut store = Store::open(&project.0).unwrap();
    assert_eq!(store.load().unwrap(), Default::default());
}

#[test]
fn attached_project_path_selects_the_target_without_creating_a_board() {
    let project = Project::new();
    let target = project.0.join("project with spaces");
    fs::create_dir(&target).unwrap();
    let mut argument = OsString::from("--project=");
    argument.push(&target);
    let output = project.command().arg(argument).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let database = target
        .canonicalize()
        .unwrap()
        .join(".kanban-tui/board.sqlite3");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains(database.to_str().unwrap())
    );
    assert!(!target.join(".kanban-tui").exists());
    assert!(!project.0.join(".kanban-tui").exists());
}

#[test]
fn invalid_arguments_exit_two_on_stderr_without_project_side_effects() {
    for args in [
        &["--unknown"][..],
        &["unexpected"][..],
        &["--project"][..],
        &["--project", "--help"][..],
        &["--project="][..],
        &["--project", "-missing"][..],
        &["--project", ".", "--project", "."][..],
    ] {
        let project = Project::new();
        let output = project.command().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 0, "{args:?}");
    }
}

#[test]
fn licenses_print_only_the_app_license_without_opening_a_project() {
    let project = Project::new();
    for args in [&["--licenses"][..], &["--project", "missing", "--licenses"]] {
        let output = project.command().args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}");
        assert!(output.stderr.is_empty(), "{args:?}");
        assert_eq!(output.stdout, include_bytes!("../LICENSE"));
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 0);
    }
}

#[test]
fn licenses_leave_a_locked_board_untouched() {
    let project = Project::new();
    let _store = Store::create(&project.0).unwrap();
    let before = fs::read(project.db()).unwrap();
    let output = project.command().arg("--licenses").output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read(project.db()).unwrap(), before);
}

#[test]
fn help_exits_successfully_without_project_side_effects() {
    for args in [
        &["--help"][..],
        &["-h"][..],
        &["--project", "missing", "--help"][..],
        &["--help", "--unknown"][..],
    ] {
        let project = Project::new();
        let output = project.command().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("--licenses"));
        assert!(output.stderr.is_empty(), "{args:?}");
        assert_eq!(fs::read_dir(&project.0).unwrap().count(), 0, "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn project_path_preserves_non_utf8_bytes() {
    use std::os::unix::ffi::OsStringExt;

    let project = Project::new();
    let target = project.0.join(OsString::from_vec(b"project-\xff".to_vec()));
    fs::create_dir(&target).unwrap();
    let output = project
        .command()
        .arg("--project")
        .arg(&target)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let database = target
        .canonicalize()
        .unwrap()
        .join(".kanban-tui/board.sqlite3");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains(database.to_string_lossy().as_ref())
    );
    assert!(!target.join(".kanban-tui").exists());
    assert!(!project.0.join(".kanban-tui").exists());
}
