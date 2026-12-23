use super::*;
use kanban_tui::model::TaskDraft;
use kanban_tui::store::Store;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

const AREA: Rect = Rect::new(0, 0, 80, 24);
const SMALL: Rect = Rect::new(0, 0, 79, 24);

fn with_view(test: impl FnOnce(&mut BoardView, &mut Store)) {
    let project = std::env::temp_dir().join(format!(
        "kanban-editor-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let mut view = BoardView::new(&project, store.load().unwrap());
    test(&mut view, &mut store);
    drop(store);
    fs::remove_dir_all(project).unwrap();
}

fn press(view: &mut BoardView, store: &mut Store, code: KeyCode, modifiers: KeyModifiers) -> bool {
    view.handle_key(KeyEvent::new(code, modifiers), AREA, store)
}

#[test]
fn midline_edits_keep_app_clipboard_across_cancel_and_save() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        press(view, store, KeyCode::Char('n'), none);
        view.handle_paste("ab日d", AREA);
        press(view, store, KeyCode::Home, none);
        press(view, store, KeyCode::Right, none);
        press(view, store, KeyCode::Delete, none);
        press(view, store, KeyCode::Char('b'), none);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["ab日d"]);
        press(view, store, KeyCode::Right, KeyModifiers::SHIFT);
        let selection = view.form.as_ref().unwrap().title.selection_range();
        assert!(!press(view, store, KeyCode::Char('c'), ctrl));
        assert_eq!(view.clipboard, "日");
        assert_eq!(
            view.form.as_ref().unwrap().title.selection_range(),
            selection
        );
        press(view, store, KeyCode::Char('x'), ctrl);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["abd"]);
        press(view, store, KeyCode::Backspace, none);
        press(view, store, KeyCode::Delete, none);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["a"]);
        assert_eq!(view.clipboard, "日");
        // No selection: copy and cut must preserve the existing clipboard.
        assert!(!press(view, store, KeyCode::Char('c'), ctrl));
        press(view, store, KeyCode::Char('x'), ctrl);
        assert_eq!(view.clipboard, "日");
        press(view, store, KeyCode::Esc, none);
        press(view, store, KeyCode::Char('y'), none);
        press(view, store, KeyCode::Char('n'), none);
        press(view, store, KeyCode::Char('v'), ctrl);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["日"]);
        press(view, store, KeyCode::Char('s'), ctrl);
        assert!(view.form.is_none());
        assert_eq!(store.load().unwrap().column(Column::Todo).len(), 1);
        press(view, store, KeyCode::Char('n'), none);
        press(view, store, KeyCode::Char('v'), ctrl);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["日"]);
        // Histories belong to the new form, not the canceled or saved form.
        press(view, store, KeyCode::Char('z'), ctrl);
        assert!(view.form.as_ref().unwrap().title.is_empty());
        for character in ['b', 'd', 'e', 'f', 'h', 'k', 'u', 'w'] {
            press(view, store, KeyCode::Char(character), ctrl);
        }
        assert!(view.form.as_ref().unwrap().title.is_empty());
        assert_eq!(view.clipboard, "日");
    });
}

#[test]
fn validation_retains_cursor_selection_and_undo_redo_history() {
    with_view(|view, store| {
        press(view, store, KeyCode::Char('n'), KeyModifiers::NONE);
        let overlong = "日".repeat(40);
        view.handle_paste(&overlong, AREA);
        press(view, store, KeyCode::Home, KeyModifiers::SHIFT);
        let editor = &view.form.as_ref().unwrap().title;
        let cursor = editor.cursor();
        let selection = editor.selection_range();
        press(view, store, KeyCode::Char('s'), KeyModifiers::CONTROL);
        let creation = view.form.as_ref().unwrap();
        assert!(creation.error.is_some());
        assert_eq!(creation.title.lines(), [overlong.as_str()]);
        assert_eq!(creation.title.cursor(), cursor);
        assert_eq!(creation.title.selection_range(), selection);
        assert!(!view.db_operations_stopped);
        press(view, store, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert!(view.form.as_ref().unwrap().title.is_empty());
        press(view, store, KeyCode::Char('y'), KeyModifiers::CONTROL);
        assert_eq!(
            view.form.as_ref().unwrap().title.lines(),
            [overlong.as_str()]
        );
        assert!(store.load().unwrap().column(Column::Todo).is_empty());
    });
}

#[test]
fn multiline_paste_rejects_entire_event_without_changing_editor_history() {
    with_view(|view, store| {
        view.handle_paste("outside", AREA);
        assert!(view.form.is_none());
        press(view, store, KeyCode::Char('n'), KeyModifiers::NONE);
        view.handle_paste("abc", AREA);
        press(view, store, KeyCode::Home, KeyModifiers::NONE);
        press(view, store, KeyCode::Right, KeyModifiers::NONE);
        press(view, store, KeyCode::Right, KeyModifiers::SHIFT);
        let editor = &view.form.as_ref().unwrap().title;
        let cursor = editor.cursor();
        let selection = editor.selection_range();
        for rejected in ["x\ny", "\r", "\r\n"] {
            view.handle_paste(rejected, AREA);
            let creation = view.form.as_ref().unwrap();
            assert!(creation.error.is_some());
            assert_eq!(creation.title.lines(), ["abc"]);
            assert_eq!(creation.title.cursor(), cursor);
            assert_eq!(creation.title.selection_range(), selection);
        }
        press(view, store, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert!(view.form.as_ref().unwrap().title.is_empty());
        press(view, store, KeyCode::Char('y'), KeyModifiers::CONTROL);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["abc"]);
    });
}

#[test]
fn small_forms_hide_input_and_preserve_editing_state_until_recovery_or_cancel() {
    for small in [
        Rect::new(0, 0, 79, 24),
        Rect::new(0, 0, 80, 23),
        Rect::new(0, 0, 1, 1),
    ] {
        with_view(|view, store| {
            press(view, store, KeyCode::Char('n'), KeyModifiers::NONE);
            view.handle_paste("hidden-draft", AREA);
            press(view, store, KeyCode::Home, KeyModifiers::NONE);
            press(view, store, KeyCode::Right, KeyModifiers::SHIFT);
            view.clipboard = "clipboard".into();
            let cursor = view.form.as_ref().unwrap().title.cursor();
            let selection = view.form.as_ref().unwrap().title.selection_range();
            for modifiers in [
                KeyModifiers::NONE,
                KeyModifiers::SHIFT,
                KeyModifiers::CONTROL,
            ] {
                for code in [
                    KeyCode::Home,
                    KeyCode::End,
                    KeyCode::Left,
                    KeyCode::Right,
                    KeyCode::Char('a'),
                    KeyCode::Char('c'),
                    KeyCode::Char('x'),
                    KeyCode::Char('v'),
                    KeyCode::Char('z'),
                    KeyCode::Char('y'),
                    KeyCode::Char('s'),
                    KeyCode::Tab,
                    KeyCode::Char('q'),
                    KeyCode::Char('?'),
                    KeyCode::Backspace,
                    KeyCode::Delete,
                    KeyCode::Enter,
                ] {
                    assert!(!view.handle_key(KeyEvent::new(code, modifiers), small, store));
                }
            }
            view.handle_paste("ignored", small);
            let creation = view.form.as_ref().unwrap();
            assert_eq!(creation.title.lines(), ["hidden-draft"]);
            assert_eq!(creation.title.cursor(), cursor);
            assert_eq!(creation.title.selection_range(), selection);
            assert_eq!(view.clipboard, "clipboard");
            assert!(store.load().unwrap().column(Column::Todo).is_empty());

            let mut terminal = Terminal::new(TestBackend::new(small.width, small.height)).unwrap();
            terminal.draw(|frame| view.draw(frame)).unwrap();
            let screen = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(!screen.contains("hidden-draft"));

            terminal.backend_mut().resize(80, 24);
            terminal.draw(|frame| view.draw(frame)).unwrap();
            let screen = terminal
                .backend()
                .buffer()
                .content
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(screen.contains("hidden-draft"));
            assert_eq!(view.form.as_ref().unwrap().title.cursor(), cursor);
            assert_eq!(
                view.form.as_ref().unwrap().title.selection_range(),
                selection
            );
            press(view, store, KeyCode::Char('z'), KeyModifiers::CONTROL);
            assert!(view.form.as_ref().unwrap().title.is_empty());
            press(view, store, KeyCode::Char('y'), KeyModifiers::CONTROL);
            assert_eq!(view.form.as_ref().unwrap().title.lines(), ["hidden-draft"]);
            assert!(!view.handle_key(
                KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
                small,
                store
            ));
            assert!(view.form.as_ref().unwrap().discard_confirmation);
            assert_eq!(view.form.as_ref().unwrap().title.lines(), ["hidden-draft"]);
            // Destructive confirmation remains blocked until the terminal recovers.
            view.handle_key(
                KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
                small,
                store,
            );
            assert!(view.form.is_some());
            press(view, store, KeyCode::Char('y'), KeyModifiers::NONE);
            assert!(view.form.is_none());
            assert_eq!(view.clipboard, "clipboard");
            assert!(store.load().unwrap().column(Column::Todo).is_empty());
            assert!(view.handle_key(
                KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
                small,
                store
            ));
            assert!(view.handle_key(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                small,
                store
            ));
        });
    }
}

#[test]
fn select_all_includes_editable_text_beyond_native_jump_limit() {
    with_view(|view, store| {
        press(view, store, KeyCode::Char('n'), KeyModifiers::NONE);
        let title = "a".repeat(usize::from(u16::MAX) + 1);
        view.handle_paste(&title, AREA);
        press(view, store, KeyCode::Char('a'), KeyModifiers::CONTROL);
        press(view, store, KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(view.clipboard, title);
    });
}

#[test]
fn only_active_column_highlights_while_other_columns_remember_selection_and_scroll() {
    let project = std::env::temp_dir().join(format!(
        "kanban-highlight-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    for (column, _) in COLUMNS {
        for index in 0..14 {
            let content = TaskDraft {
                title: format!("task-{index:02}"),
                ..TaskDraft::default()
            }
            .validate()
            .unwrap();
            store.create_task(column, &content).unwrap();
        }
    }
    let mut view = BoardView::new(&project, store.load().unwrap());
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let area = Rect::new(0, 0, 80, 24);
    let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
    let assert_highlight = |terminal: &Terminal<TestBackend>, active: usize| {
        let columns =
            Layout::horizontal([Constraint::Ratio(1, 3); 3]).split(Rect::new(0, 1, 80, 22));
        let buffer = terminal.backend().buffer();
        for (index, column) in columns.iter().enumerate() {
            let cells = (column.y..column.bottom())
                .flat_map(|y| (column.x..column.right()).map(move |x| &buffer[(x, y)]));
            assert_eq!(
                cells
                    .clone()
                    .any(|cell| cell.modifier.contains(Modifier::REVERSED)),
                index == active,
                "column {index} reversed highlight"
            );
            assert_eq!(
                cells.filter(|cell| cell.symbol() == ">").count(),
                usize::from(index == active),
                "column {index} selection marker"
            );
        }
    };
    terminal.draw(|frame| view.draw(frame)).unwrap();
    assert_highlight(&terminal, 0);
    for _ in 0..13 {
        view.handle_key(key(KeyCode::Down), area, &mut store);
    }
    terminal.draw(|frame| view.draw(frame)).unwrap();
    let offset = view.states[0].offset();
    assert!(offset > 0);
    view.handle_key(key(KeyCode::Right), area, &mut store);
    terminal.draw(|frame| view.draw(frame)).unwrap();
    assert_highlight(&terminal, 1);
    assert_eq!(view.states[0].selected(), Some(13));
    assert_eq!(view.states[0].offset(), offset);
    view.handle_key(key(KeyCode::Left), area, &mut store);
    terminal.draw(|frame| view.draw(frame)).unwrap();
    assert_highlight(&terminal, 0);
    assert_eq!(view.states[0].selected(), Some(13));
    assert_eq!(view.states[0].offset(), offset);
    drop(store);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn selection_scrolls_and_survives_small_windows_help_and_empty_columns() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let project = std::env::temp_dir().join(format!("kanban-view-{}-{stamp}", std::process::id()));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    for index in 0..14 {
        let content = TaskDraft {
            title: format!("日本語タスク{index:02}"),
            ..TaskDraft::default()
        }
        .validate()
        .unwrap();
        store.create_task(Column::Todo, &content).unwrap();
    }
    let board = store.load().unwrap();
    // Keep a real store available to the shared input handler.
    let mut view = BoardView::new(&project, board);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let area = Rect::new(0, 0, 80, 24);
    let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
    for _ in 0..30 {
        assert!(!view.handle_key(key(KeyCode::Down), area, &mut store));
    }
    terminal.draw(|frame| view.draw(frame)).unwrap();
    assert_eq!(view.states[0].selected(), Some(13));
    let screen = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        // Ignore padding cells, including the second cell of Japanese glyphs.
        .filter(|symbol| *symbol != " ")
        .collect::<String>();
    assert!(screen.contains("日本語タスク13"));
    assert!(!screen.contains("日本語タスク00"));

    let small = Rect::new(0, 0, 79, 24);
    view.handle_key(key(KeyCode::Up), small, &mut store);
    view.handle_key(key(KeyCode::Right), small, &mut store);
    view.handle_key(key(KeyCode::Char('?')), small, &mut store);
    assert_eq!(view.column, 0);
    assert_eq!(view.states[0].selected(), Some(13));
    assert!(!view.help);

    view.handle_key(key(KeyCode::Char('?')), area, &mut store);
    view.handle_key(key(KeyCode::Up), area, &mut store);
    view.handle_key(key(KeyCode::Right), area, &mut store);
    assert_eq!(view.column, 0);
    assert_eq!(view.states[0].selected(), Some(13));
    view.handle_key(key(KeyCode::Esc), area, &mut store);
    view.handle_key(key(KeyCode::Right), area, &mut store);
    view.handle_key(key(KeyCode::Down), area, &mut store);
    assert_eq!(view.column, 1);
    assert_eq!(view.states[1].selected(), None);
    view.handle_key(key(KeyCode::Left), area, &mut store);
    view.handle_key(key(KeyCode::Up), area, &mut store);
    assert_eq!(view.states[0].selected(), Some(12));
    assert!(view.handle_key(key(KeyCode::Char('q')), small, &mut store));
    drop(store);
    fs::remove_dir_all(&project).unwrap();
}

#[test]
fn creation_preserves_invalid_input_cancels_and_reopens_committed_titles() {
    let project = std::env::temp_dir().join(format!(
        "kanban-create-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let mut view = BoardView::new(&project, store.load().unwrap());
    let area = Rect::new(0, 0, 80, 24);
    let mut press = |view: &mut BoardView, code| {
        let modifiers = if code == KeyCode::Char('s') {
            KeyModifiers::CONTROL
        } else {
            KeyModifiers::NONE
        };
        view.handle_key(KeyEvent::new(code, modifiers), area, &mut store)
    };
    press(&mut view, KeyCode::Right);
    press(&mut view, KeyCode::Char('n'));
    press(&mut view, KeyCode::Char('　'));
    press(&mut view, KeyCode::Char('s'));
    assert_eq!(view.form.as_ref().unwrap().title.lines(), ["　"]);
    assert!(view.form.as_ref().unwrap().error.is_some());
    press(&mut view, KeyCode::Esc);
    press(&mut view, KeyCode::Char('y'));
    press(&mut view, KeyCode::Char('n'));
    for character in " 日本語q? ".chars() {
        assert!(!press(&mut view, KeyCode::Char(character)));
    }
    press(&mut view, KeyCode::Char('s'));
    assert!(view.form.is_none());
    assert_eq!(view.states[1].selected(), Some(0));
    press(&mut view, KeyCode::Char('n'));
    press(&mut view, KeyCode::Char('消'));
    press(&mut view, KeyCode::Esc);
    press(&mut view, KeyCode::Char('y'));
    drop(store);
    let mut store = Store::open(&project).unwrap();
    let board = store.load().unwrap();
    assert!(board.column(Column::Todo).is_empty());
    assert!(board.column(Column::Done).is_empty());
    let tasks = board.column(Column::InProgress);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].content().fields().title, " 日本語q? ");
    drop(store);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn creation_validates_title_length_on_save_and_allows_correction() {
    let project = std::env::temp_dir().join(format!(
        "kanban-title-limit-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let mut view = BoardView::new(&project, store.load().unwrap());
    let area = Rect::new(0, 0, 80, 24);
    let press = |view: &mut BoardView, store: &mut Store, code| {
        let modifiers = if code == KeyCode::Char('s') {
            KeyModifiers::CONTROL
        } else {
            KeyModifiers::NONE
        };
        view.handle_key(KeyEvent::new(code, modifiers), area, store)
    };
    press(&mut view, &mut store, KeyCode::Char('n'));
    let expected = "日".repeat(39);
    for character in expected.chars() {
        press(&mut view, &mut store, KeyCode::Char(character));
    }
    press(&mut view, &mut store, KeyCode::Char('追'));
    let overlong = format!("{expected}追");
    assert_eq!(
        view.form.as_ref().unwrap().title.lines(),
        [overlong.as_str()]
    );
    assert!(view.form.as_ref().unwrap().error.is_none());
    press(&mut view, &mut store, KeyCode::Char('s'));
    assert_eq!(
        view.form.as_ref().unwrap().title.lines(),
        [overlong.as_str()]
    );
    assert!(view.form.as_ref().unwrap().error.is_some());
    assert!(!view.db_operations_stopped);
    assert!(store.load().unwrap().column(Column::Todo).is_empty());
    press(&mut view, &mut store, KeyCode::Backspace);
    assert_eq!(
        view.form.as_ref().unwrap().title.lines(),
        [expected.as_str()]
    );
    assert!(view.form.as_ref().unwrap().error.is_none());
    press(&mut view, &mut store, KeyCode::Char('s'));
    assert!(view.form.is_none());
    drop(store);
    let mut store = Store::open(&project).unwrap();
    assert_eq!(
        store.load().unwrap().column(Column::Todo)[0]
            .content()
            .fields()
            .title,
        expected
    );
    drop(store);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn failed_save_retains_draft_and_prevents_retry_or_false_success() {
    let project = std::env::temp_dir().join(format!(
        "kanban-failed-create-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let mut view = BoardView::new(&project, store.load().unwrap());
    let blocker = rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
    let area = Rect::new(0, 0, 80, 24);
    for code in [KeyCode::Char('n'), KeyCode::Char('残')] {
        view.handle_key(KeyEvent::new(code, KeyModifiers::NONE), area, &mut store);
    }
    view.handle_key(
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
        area,
        &mut store,
    );
    let cursor = view.form.as_ref().unwrap().title.cursor();
    let selection = view.form.as_ref().unwrap().title.selection_range();
    view.handle_key(
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
        area,
        &mut store,
    );
    assert!(view.db_operations_stopped);
    assert_eq!(view.form.as_ref().unwrap().title.lines(), ["残"]);
    assert_eq!(view.lengths, [0, 0, 0]);
    blocker.execute_batch("ROLLBACK").unwrap();
    view.handle_key(
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
        area,
        &mut store,
    );
    assert!(view.form.as_ref().unwrap().error.is_some());
    assert_eq!(view.form.as_ref().unwrap().title.lines(), ["残"]);
    assert_eq!(view.form.as_ref().unwrap().title.cursor(), cursor);
    assert_eq!(
        view.form.as_ref().unwrap().title.selection_range(),
        selection
    );
    view.clipboard = "unchanged".into();
    for character in ['x', 'v', 'z', 'y'] {
        view.handle_key(
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL),
            area,
            &mut store,
        );
    }
    for code in [
        KeyCode::Char('!'),
        KeyCode::Backspace,
        KeyCode::Delete,
        KeyCode::Enter,
    ] {
        view.handle_key(KeyEvent::new(code, KeyModifiers::NONE), area, &mut store);
    }
    view.handle_paste("ignored", area);
    assert_eq!(view.form.as_ref().unwrap().title.lines(), ["残"]);
    assert_eq!(view.form.as_ref().unwrap().title.cursor(), cursor);
    assert_eq!(
        view.form.as_ref().unwrap().title.selection_range(),
        selection
    );
    assert_eq!(view.clipboard, "unchanged");
    assert!(!view.handle_key(
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
        SMALL,
        &mut store
    ));
    assert_eq!(view.clipboard, "unchanged");
    view.handle_key(
        KeyEvent::new(KeyCode::Home, KeyModifiers::NONE),
        SMALL,
        &mut store,
    );
    assert_eq!(view.form.as_ref().unwrap().title.cursor(), cursor);
    assert!(view.handle_key(
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
        SMALL,
        &mut store
    ));
    drop(blocker);
    drop(store);
    let mut store = Store::open(&project).unwrap();
    assert!(store.load().unwrap().column(Column::Todo).is_empty());
    drop(store);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn form_save_and_discard_keep_multiline_drafts_separate_from_saved_content() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        press(view, store, KeyCode::Char('n'), none);
        view.handle_paste("作成", AREA);
        press(view, store, KeyCode::Enter, none);
        assert!(view.form.is_some());
        assert!(store.load().unwrap().column(Column::Todo).is_empty());
        press(view, store, KeyCode::Tab, none);
        view.handle_paste("一行\r\n二行", AREA);
        press(view, store, KeyCode::Enter, none);
        view.handle_paste("末尾", AREA);
        press(view, store, KeyCode::Char('s'), ctrl);
        assert_eq!(
            store.load().unwrap().column(Column::Todo)[0]
                .content()
                .fields()
                .description,
            "一行\n二行\n末尾"
        );

        press(view, store, KeyCode::Char('e'), none);
        press(view, store, KeyCode::Tab, none);
        press(view, store, KeyCode::Char('a'), ctrl);
        view.handle_paste("変更中\n未保存", AREA);
        press(view, store, KeyCode::Home, KeyModifiers::SHIFT);
        let editor = &view.form.as_ref().unwrap().description;
        let cursor = editor.cursor();
        let selection = editor.selection_range();
        press(view, store, KeyCode::Esc, none);
        press(view, store, KeyCode::Char('s'), ctrl);
        view.handle_paste("ignored", AREA);
        press(view, store, KeyCode::Char('n'), none);
        let editor = &view.form.as_ref().unwrap().description;
        assert_eq!(editor.lines(), ["変更中", "未保存"]);
        assert_eq!(editor.cursor(), cursor);
        assert_eq!(editor.selection_range(), selection);
        press(view, store, KeyCode::Esc, none);
        press(view, store, KeyCode::Esc, none);
        assert!(!view.form.as_ref().unwrap().discard_confirmation);
        press(view, store, KeyCode::Esc, none);
        press(view, store, KeyCode::Char('y'), none);
        assert!(view.form.is_none());
        assert_eq!(
            view.selected_task().unwrap().content().fields().description,
            "一行\n二行\n末尾"
        );
        assert_eq!(
            store.load().unwrap().column(Column::Todo)[0]
                .content()
                .fields()
                .description,
            "一行\n二行\n末尾"
        );
    });
}

#[test]
fn editing_keeps_task_identity_order_and_fields_outside_the_form() {
    use kanban_tui::model::ChecklistItemDraft;

    with_view(|view, store| {
        let original = TaskDraft {
            title: "編集対象".into(),
            description: "元の\n説明".into(),
            priority: Priority::High,
            checklist: vec![
                ChecklistItemDraft {
                    text: "完了".into(),
                    checked: true,
                },
                ChecklistItemDraft {
                    text: "未完了\n続き".into(),
                    checked: false,
                },
            ],
        }
        .validate()
        .unwrap();
        let before = store
            .create_task(
                Column::InProgress,
                &TaskDraft {
                    title: "前".into(),
                    ..TaskDraft::default()
                }
                .validate()
                .unwrap(),
            )
            .unwrap();
        let id = store.create_task(Column::InProgress, &original).unwrap();
        let after = store
            .create_task(
                Column::InProgress,
                &TaskDraft {
                    title: "後".into(),
                    ..TaskDraft::default()
                }
                .validate()
                .unwrap(),
            )
            .unwrap();
        *view = BoardView::new(Path::new("."), store.load().unwrap());
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        press(view, store, KeyCode::Right, none);
        press(view, store, KeyCode::Down, none);
        press(view, store, KeyCode::Char('e'), none);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["編集対象"]);
        assert_eq!(
            view.form.as_ref().unwrap().description.lines(),
            ["元の", "説明"]
        );
        // An unchanged edit needs no discard confirmation.
        press(view, store, KeyCode::Esc, none);
        assert!(view.form.is_none());
        press(view, store, KeyCode::Char('e'), none);
        press(view, store, KeyCode::Char('a'), ctrl);
        view.handle_paste("更新", AREA);
        press(view, store, KeyCode::Tab, none);
        press(view, store, KeyCode::Char('a'), ctrl);
        view.handle_paste("\n更新した説明\n", AREA);
        press(view, store, KeyCode::Char('s'), ctrl);
        assert!(view.form.is_none());
        assert_eq!(view.states[1].selected(), Some(1));
        let board = store.load().unwrap();
        let tasks = board.column(Column::InProgress);
        assert_eq!(
            tasks.iter().map(Task::id).collect::<Vec<_>>(),
            [before, id, after]
        );
        assert_eq!(
            tasks[1].content().fields(),
            &TaskDraft {
                title: "更新".into(),
                description: "\n更新した説明\n".into(),
                ..original.into_draft()
            }
        );
        for key in [KeyCode::Enter, KeyCode::Char('o')] {
            press(view, store, key, none);
            assert_eq!(
                view.details.as_ref().unwrap().lines(),
                ["", "更新した説明", ""]
            );
            press(view, store, KeyCode::Char('n'), none);
            assert!(view.form.is_none());
            press(view, store, KeyCode::Esc, none);
        }
    });
}

#[test]
fn multiline_clipboard_paste_cannot_replace_a_single_line_title() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        press(view, store, KeyCode::Char('n'), none);
        view.handle_paste("保持", AREA);
        press(view, store, KeyCode::Tab, none);
        view.handle_paste("一\r\n二\n", AREA);
        press(view, store, KeyCode::Char('a'), ctrl);
        press(view, store, KeyCode::Char('c'), ctrl);
        assert_eq!(view.clipboard, "一\n二\n");
        press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
        press(view, store, KeyCode::Char('a'), ctrl);
        let selection = view.form.as_ref().unwrap().title.selection_range();
        press(view, store, KeyCode::Char('v'), ctrl);
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["保持"]);
        assert_eq!(
            view.form.as_ref().unwrap().title.selection_range(),
            selection
        );
        press(view, store, KeyCode::Char('z'), ctrl);
        assert!(view.form.as_ref().unwrap().title.is_empty());
        press(view, store, KeyCode::Char('y'), ctrl);
        press(view, store, KeyCode::Char('s'), ctrl);
        let board = store.load().unwrap();
        let fields = board.column(Column::Todo)[0].content().fields();
        assert_eq!(fields.title, "保持");
        assert_eq!(fields.description, "一\n二\n");
    });
}
#[test]
fn priority_changes_keep_wide_labels_fixed_and_gaps_highlighted() {
    with_view(|view, store| {
        let mut terminal = Terminal::new(TestBackend::new(AREA.width, AREA.height)).unwrap();
        for key in [KeyCode::Char('n'), KeyCode::Tab, KeyCode::Tab] {
            press(view, store, key, KeyModifiers::NONE);
        }
        for (key, selected) in [('h', "高"), ('l', "中"), ('l', "低"), ('h', "中")] {
            press(view, store, KeyCode::Char(key), KeyModifiers::NONE);
            terminal.draw(|frame| view.draw(frame)).unwrap();
            let buffer = terminal.backend().buffer();
            for (x, label) in [(9, "高"), (14, "中"), (19, "低")] {
                assert_eq!(buffer[(x, 18)].symbol(), label);
                let (left, right) = if label == selected {
                    ("[", "]")
                } else {
                    (" ", " ")
                };
                assert_eq!(buffer[(x - 1, 18)].symbol(), left);
                assert_eq!(buffer[(x + 2, 18)].symbol(), right);
                for col in [x - 1, x, x + 2, x + 3] {
                    assert!(buffer[(col, 18)].modifier.contains(Modifier::REVERSED));
                }
            }
        }
    });
}

#[test]
fn priority_keys_are_scoped_to_the_selector_and_stop_at_both_edges() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let ctrl = KeyModifiers::CONTROL;
        press(view, store, KeyCode::Char('n'), none);
        for code in [KeyCode::Char('h'), KeyCode::Char('l')] {
            press(view, store, code, none);
        }
        press(view, store, KeyCode::Tab, none);
        for code in [KeyCode::Char('h'), KeyCode::Char('l'), KeyCode::Enter] {
            press(view, store, code, none);
        }
        press(view, store, KeyCode::Tab, none);
        view.clipboard = "keep".into();
        for (code, modifiers) in [
            (KeyCode::Char('a'), ctrl),
            (KeyCode::Char('c'), ctrl),
            (KeyCode::Char('x'), ctrl),
            (KeyCode::Char('v'), ctrl),
            (KeyCode::Char('z'), ctrl),
            (KeyCode::Char('y'), ctrl),
            (KeyCode::Enter, none),
            (KeyCode::Backspace, none),
            (KeyCode::Delete, none),
            (KeyCode::Char('q'), none),
        ] {
            assert!(!press(view, store, code, modifiers));
        }
        view.handle_paste("ignored\npaste", AREA);
        assert_eq!(view.clipboard, "keep");
        assert_eq!(view.form.as_ref().unwrap().title.lines(), ["hl"]);
        assert_eq!(view.form.as_ref().unwrap().description.lines(), ["hl", ""]);
        assert_eq!(view.form.as_ref().unwrap().priority, Priority::Medium);
        for (code, expected) in [
            (KeyCode::Char('h'), Priority::High),
            (KeyCode::Left, Priority::High),
            (KeyCode::Right, Priority::Medium),
            (KeyCode::Char('l'), Priority::Low),
            (KeyCode::Right, Priority::Low),
            (KeyCode::Left, Priority::Medium),
        ] {
            press(view, store, code, none);
            assert_eq!(view.form.as_ref().unwrap().priority, expected);
        }
        // Both focus directions wrap without writing into another field.
        press(view, store, KeyCode::Tab, none);
        press(view, store, KeyCode::Char('!'), none);
        press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
        press(view, store, KeyCode::Char('s'), ctrl);
        let board = store.load().unwrap();
        let saved = board.column(Column::Todo)[0].content().fields();
        assert_eq!(saved.title, "hl!");
        assert_eq!(saved.description, "hl\n");
        assert_eq!(saved.priority, Priority::Medium);
    });
}

#[test]
fn priority_only_edits_cancel_cleanly_and_preserve_identity_contents_and_order() {
    with_view(|view, store| {
        let (_, ids) = movement_fixture(view, store, [3, 1, 1]);
        let none = KeyModifiers::NONE;
        let original = store.load().unwrap();
        press(view, store, KeyCode::Down, none);
        press(view, store, KeyCode::Char('e'), none);
        press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
        press(view, store, KeyCode::Char('h'), none);
        for small in [SMALL, Rect::new(0, 0, 80, 23)] {
            for code in [KeyCode::Right, KeyCode::Char('l'), KeyCode::Tab] {
                view.handle_key(KeyEvent::new(code, none), small, store);
            }
            view.handle_key(
                KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
                small,
                store,
            );
            assert_eq!(view.form.as_ref().unwrap().priority, Priority::High);
            assert_eq!(store.load().unwrap(), original);
        }
        press(view, store, KeyCode::Esc, none);
        assert!(view.form.as_ref().unwrap().discard_confirmation);
        press(view, store, KeyCode::Char('n'), none);
        press(view, store, KeyCode::Char('l'), none);
        // Returning priority to its saved value removes the only dirty change.
        press(view, store, KeyCode::Esc, none);
        assert!(view.form.is_none());
        assert_eq!(store.load().unwrap(), original);
        press(view, store, KeyCode::Char('e'), none);
        press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
        press(view, store, KeyCode::Char('l'), none);
        press(view, store, KeyCode::Esc, none);
        press(view, store, KeyCode::Char('y'), none);
        assert_eq!(store.load().unwrap(), original);
        press(view, store, KeyCode::Char('e'), none);
        press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
        press(view, store, KeyCode::Char('h'), none);
        press(view, store, KeyCode::Char('s'), KeyModifiers::CONTROL);
        let saved = store.load().unwrap();
        assert_eq!(board_order(&saved), ids);
        assert_eq!(view.selected_task().map(Task::id), Some(ids[0][1]));
        for (column, _) in COLUMNS {
            for (before, after) in original.column(column).iter().zip(saved.column(column)) {
                let mut expected = before.content().fields().clone();
                if before.id() == ids[0][1] {
                    expected.priority = Priority::High;
                }
                assert_eq!(after.content().fields(), &expected);
            }
        }
    });
}

#[test]
fn priority_save_failures_keep_the_draft_and_freeze_the_selector() {
    for committed in [false, true] {
        with_view(|view, store| {
            let (project, _) = movement_fixture(view, store, [1, 0, 0]);
            let none = KeyModifiers::NONE;
            let original = store.load().unwrap();
            let fault =
                rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
            if committed {
                fault
                    .execute_batch(
                        "CREATE TRIGGER fail_priority_reload AFTER UPDATE OF priority ON tasks
                     BEGIN UPDATE tasks SET title=' ' WHERE id=NEW.id; END;",
                    )
                    .unwrap();
            } else {
                fault.execute_batch("BEGIN IMMEDIATE").unwrap();
            }
            press(view, store, KeyCode::Char('e'), none);
            press(view, store, KeyCode::BackTab, KeyModifiers::SHIFT);
            press(view, store, KeyCode::Char('h'), none);
            press(view, store, KeyCode::Char('s'), KeyModifiers::CONTROL);
            assert!(view.db_operations_stopped);
            assert_eq!(view.board, original);
            assert_eq!(view.form.as_ref().unwrap().priority, Priority::High);
            for code in [KeyCode::Right, KeyCode::Char('l')] {
                press(view, store, code, none);
            }
            press(view, store, KeyCode::Char('s'), KeyModifiers::CONTROL);
            assert_eq!(view.form.as_ref().unwrap().priority, Priority::High);
            let stored: String = fault
                .query_row("SELECT priority FROM tasks", [], |row| row.get(0))
                .unwrap();
            assert_eq!(stored, if committed { "high" } else { "medium" });
            if !committed {
                fault.execute_batch("ROLLBACK").unwrap();
            }
            assert!(press(view, store, KeyCode::Esc, none));
        });
    }
}

#[test]
fn deletion_cancellation_preserves_tasks_and_confirmation_deletes_only_its_target() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let ids: Vec<_> = ["前", "対象", "後"]
            .into_iter()
            .map(|title| {
                store
                    .create_task(
                        Column::Todo,
                        &TaskDraft {
                            title: title.into(),
                            ..TaskDraft::default()
                        }
                        .validate()
                        .unwrap(),
                    )
                    .unwrap()
            })
            .collect();
        let other = store
            .create_task(
                Column::Done,
                &TaskDraft {
                    title: "別の列".into(),
                    ..TaskDraft::default()
                }
                .validate()
                .unwrap(),
            )
            .unwrap();
        *view = BoardView::new(Path::new("."), store.load().unwrap());
        press(view, store, KeyCode::Down, none);
        for cancel in [KeyCode::Char('n'), KeyCode::Esc] {
            press(view, store, KeyCode::Char('d'), none);
            for code in [
                KeyCode::Down,
                KeyCode::Right,
                KeyCode::Char('e'),
                KeyCode::Char('o'),
                KeyCode::Char('?'),
                KeyCode::Char('d'),
                KeyCode::Enter,
            ] {
                press(view, store, code, none);
            }
            view.handle_paste("ignored", AREA);
            assert_eq!(view.deletion.as_ref().unwrap().id, ids[1]);
            assert_eq!(view.selected_task().map(Task::id), Some(ids[1]));
            press(view, store, cancel, none);
            assert!(view.deletion.is_none());
            assert_eq!(
                store
                    .load()
                    .unwrap()
                    .column(Column::Todo)
                    .iter()
                    .map(Task::id)
                    .collect::<Vec<_>>(),
                ids
            );
        }
        for (removed, next, remaining) in [
            (ids[1], Some(ids[2]), vec![ids[0], ids[2]]),
            (ids[2], Some(ids[0]), vec![ids[0]]),
            (ids[0], None, vec![]),
        ] {
            press(view, store, KeyCode::Char('d'), none);
            assert_eq!(view.deletion.as_ref().unwrap().id, removed);
            press(view, store, KeyCode::Char('y'), none);
            assert!(view.deletion.is_none());
            assert_eq!(view.selected_task().map(Task::id), next);
            let saved = store.load().unwrap();
            assert_eq!(
                saved
                    .column(Column::Todo)
                    .iter()
                    .map(Task::id)
                    .collect::<Vec<_>>(),
                remaining
            );
            assert_eq!(saved.column(Column::Done)[0].id(), other);
        }
        press(view, store, KeyCode::Char('d'), none);
        assert!(view.deletion.is_none());
    });
}

#[test]
fn undersized_deletion_retains_target_and_global_exit_never_confirms() {
    with_view(|view, store| {
        let none = KeyModifiers::NONE;
        let id = store
            .create_task(
                Column::Todo,
                &TaskDraft {
                    title: "保持".into(),
                    ..TaskDraft::default()
                }
                .validate()
                .unwrap(),
            )
            .unwrap();
        *view = BoardView::new(Path::new("."), store.load().unwrap());
        press(view, store, KeyCode::Char('d'), none);
        for area in [SMALL, Rect::new(0, 0, 80, 23)] {
            for code in [
                KeyCode::Char('y'),
                KeyCode::Char('n'),
                KeyCode::Esc,
                KeyCode::Down,
            ] {
                assert!(!view.handle_key(KeyEvent::new(code, none), area, store));
            }
            assert_eq!(view.deletion.as_ref().unwrap().id, id);
        }
        for area in [AREA, SMALL] {
            assert!(view.handle_key(KeyEvent::new(KeyCode::Char('q'), none), area, store));
            assert!(view.handle_key(
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
                area,
                store
            ));
            assert_eq!(store.load().unwrap().column(Column::Todo)[0].id(), id);
        }
        assert!(!view.handle_key(
            KeyEvent {
                kind: KeyEventKind::Release,
                ..KeyEvent::new(KeyCode::Char('y'), none)
            },
            AREA,
            store
        ));
        assert_eq!(store.load().unwrap().column(Column::Todo)[0].id(), id);
        press(view, store, KeyCode::Char('n'), none);
        assert!(view.deletion.is_none());
    });
}

#[test]
fn failed_deletion_stops_retries_and_preserves_the_confirmed_snapshot() {
    let project = std::env::temp_dir().join(format!(
        "kanban-failed-delete-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let id = store
        .create_task(
            Column::Todo,
            &TaskDraft {
                title: "削除失敗".into(),
                ..TaskDraft::default()
            }
            .validate()
            .unwrap(),
        )
        .unwrap();
    let mut view = BoardView::new(&project, store.load().unwrap());
    let blocker = rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
    press(
        &mut view,
        &mut store,
        KeyCode::Char('d'),
        KeyModifiers::NONE,
    );
    press(
        &mut view,
        &mut store,
        KeyCode::Char('y'),
        KeyModifiers::NONE,
    );
    assert!(view.db_operations_stopped);
    assert!(view.deletion.as_ref().unwrap().error.is_some());
    assert_eq!(view.selected_task().map(Task::id), Some(id));
    let description_cursor = view.deletion.as_ref().unwrap().description.cursor();
    let error_cursor = view
        .deletion
        .as_ref()
        .unwrap()
        .error
        .as_ref()
        .unwrap()
        .cursor();
    assert!(!view.handle_key(
        KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
        SMALL,
        &mut store,
    ));
    assert_eq!(
        view.deletion
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .cursor(),
        error_cursor
    );
    press(&mut view, &mut store, KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(
        view.deletion
            .as_ref()
            .unwrap()
            .error
            .as_ref()
            .unwrap()
            .cursor()
            .0,
        error_cursor.0 + 1
    );
    assert_eq!(
        view.deletion.as_ref().unwrap().description.cursor(),
        description_cursor
    );
    blocker.execute_batch("ROLLBACK").unwrap();
    for code in [
        KeyCode::Char('y'),
        KeyCode::Char('n'),
        KeyCode::Esc,
        KeyCode::Char('e'),
        KeyCode::Down,
    ] {
        press(&mut view, &mut store, code, KeyModifiers::NONE);
    }
    assert_eq!(view.deletion.as_ref().unwrap().id, id);
    assert!(view.form.is_none());
    assert!(view.handle_key(
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        SMALL,
        &mut store
    ));
    let saved: (i64, String) = blocker
        .query_row("SELECT id,title FROM tasks", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .unwrap();
    assert_eq!(saved, (id.get(), "削除失敗".into()));
    drop(blocker);
    drop(store);
    let mut reopened = Store::open(&project).unwrap();
    assert_eq!(reopened.load().unwrap().column(Column::Todo)[0].id(), id);
    drop(reopened);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn reload_failure_after_committed_deletion_never_reports_success_or_retries() {
    let project = std::env::temp_dir().join(format!(
        "kanban-delete-reload-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&project).unwrap();
    let mut store = Store::create(&project).unwrap();
    let ids: Vec<_> = ["削除対象", "残るタスク"]
        .into_iter()
        .map(|title| {
            store
                .create_task(
                    Column::Todo,
                    &TaskDraft {
                        title: title.into(),
                        ..TaskDraft::default()
                    }
                    .validate()
                    .unwrap(),
                )
                .unwrap()
        })
        .collect();
    let mut view = BoardView::new(&project, store.load().unwrap());
    let fault = rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
    // Make DELETE leave SQL-valid but model-invalid data for the subsequent load.
    fault.execute_batch("CREATE TRIGGER fail_delete_reload AFTER DELETE ON tasks BEGIN UPDATE tasks SET title=' '; END;").unwrap();
    press(
        &mut view,
        &mut store,
        KeyCode::Char('d'),
        KeyModifiers::NONE,
    );
    press(
        &mut view,
        &mut store,
        KeyCode::Char('y'),
        KeyModifiers::NONE,
    );
    assert!(view.db_operations_stopped);
    assert!(view.deletion.as_ref().unwrap().error.is_some());
    assert_eq!(
        view.board
            .column(Column::Todo)
            .iter()
            .map(Task::id)
            .collect::<Vec<_>>(),
        ids
    );
    let actual: Vec<i64> = fault
        .prepare("SELECT id FROM tasks")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(actual, [ids[1].get()]);
    fault
        .execute_batch("DROP TRIGGER fail_delete_reload; UPDATE tasks SET title='残るタスク';")
        .unwrap();
    press(
        &mut view,
        &mut store,
        KeyCode::Char('y'),
        KeyModifiers::NONE,
    );
    assert_eq!(view.deletion.as_ref().unwrap().id, ids[0]);
    assert_eq!(view.selected_task().map(Task::id), Some(ids[0]));
    drop(fault);
    drop(store);
    let mut reopened = Store::open(&project).unwrap();
    assert_eq!(
        reopened.load().unwrap().column(Column::Todo)[0].id(),
        ids[1]
    );
    drop(reopened);
    fs::remove_dir_all(project).unwrap();
}

#[test]
fn deletion_description_scrolls_without_editing_or_changing_the_target() {
    with_view(|view, store| {
        let description = (0..60)
            .map(|line| format!("line-{line:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let id = store
            .create_task(
                Column::Todo,
                &TaskDraft {
                    title: "対象".into(),
                    description: description.clone(),
                    ..TaskDraft::default()
                }
                .validate()
                .unwrap(),
            )
            .unwrap();
        *view = BoardView::new(Path::new("."), store.load().unwrap());
        let none = KeyModifiers::NONE;
        press(view, store, KeyCode::Char('d'), none);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| view.draw(frame)).unwrap();
        for _ in 0..59 {
            press(view, store, KeyCode::Char('j'), none);
            terminal.draw(|frame| view.draw(frame)).unwrap();
        }
        let deletion = view.deletion.as_ref().unwrap();
        assert_eq!(deletion.id, id);
        assert_eq!(deletion.description.cursor().0, 59);
        let buffer = terminal.backend().buffer();
        let visible = (0..24)
            .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(visible.contains("line-59"));
        assert!(!visible.contains("line-00"));
        view.handle_paste("変更不可", AREA);
        for code in [
            KeyCode::Char('x'),
            KeyCode::Delete,
            KeyCode::Backspace,
            KeyCode::Enter,
        ] {
            press(view, store, code, none);
        }
        assert_eq!(
            view.deletion
                .as_ref()
                .unwrap()
                .description
                .lines()
                .join("\n"),
            description
        );
        assert_eq!(view.selected_task().map(Task::id), Some(id));
        press(view, store, KeyCode::Esc, none);
        let board = store.load().unwrap();
        assert_eq!(
            board.column(Column::Todo)[0].content().fields().description,
            description
        );
    });
}

fn movement_fixture(
    view: &mut BoardView,
    store: &mut Store,
    counts: [usize; 3],
) -> (std::path::PathBuf, [Vec<TaskId>; 3]) {
    let project = std::path::PathBuf::from(view.header.strip_prefix("project: ").unwrap());
    let ids = std::array::from_fn(|column| {
        (0..counts[column])
            .map(|index| {
                store
                    .create_task(
                        COLUMNS[column].0,
                        &TaskDraft {
                            title: format!("task-{column}-{index}"),
                            description: format!("description-{column}-{index}"),
                            ..TaskDraft::default()
                        }
                        .validate()
                        .unwrap(),
                    )
                    .unwrap()
            })
            .collect()
    });
    *view = BoardView::new(&project, store.load().unwrap());
    (project, ids)
}

fn board_order(board: &Board) -> [Vec<TaskId>; 3] {
    COLUMNS.map(|(column, _)| board.column(column).iter().map(Task::id).collect())
}

fn projected_order(view: &BoardView) -> [Vec<TaskId>; 3] {
    let movement = view.movement.as_ref().unwrap();
    std::array::from_fn(|column| {
        (0..movement.column_len(&view.board, column))
            .map(|index| movement.task_at(&view.board, column, index).id())
            .collect()
    })
}

#[test]
fn movement_preview_clamps_each_hop_and_leaves_intermediate_columns_unchanged() {
    with_view(|view, store| {
        let (_, ids) = movement_fixture(view, store, [5, 1, 3]);
        let none = KeyModifiers::NONE;
        for _ in 0..4 {
            press(view, store, KeyCode::Down, none);
        }
        let confirmed = store.load().unwrap();
        press(view, store, KeyCode::Char('m'), none);
        assert_eq!(view.movement.as_ref().unwrap().id, ids[0][4]);
        press(view, store, KeyCode::Char('l'), none);
        assert_eq!((view.column, view.states[1].selected()), (1, Some(1)));
        press(view, store, KeyCode::Char('h'), none);
        assert_eq!((view.column, view.states[0].selected()), (0, Some(1)));
        let mut roundtrip = ids.clone();
        let target = roundtrip[0].remove(4);
        roundtrip[0].insert(1, target);
        assert_eq!(projected_order(view), roundtrip);
        press(view, store, KeyCode::Right, none);
        press(view, store, KeyCode::Right, none);
        assert_eq!((view.column, view.states[2].selected()), (2, Some(1)));
        assert_eq!(view.board, confirmed);
        assert_eq!(store.load().unwrap(), confirmed);
        assert_eq!(view.lengths, [4, 1, 4]);
        let mut preview = ids.clone();
        let target = preview[0].remove(4);
        preview[2].insert(1, target);
        assert_eq!(projected_order(view), preview);

        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| view.draw(frame)).unwrap();
        let buffer = terminal.backend().buffer();
        let column_text = |start, end| {
            (0..24)
                .flat_map(|y| (start..end).map(move |x| buffer[(x, y)].symbol()))
                .collect::<String>()
        };
        assert!(!column_text(0, 26).contains("task-0-4"));
        assert!(column_text(54, 80).contains("task-0-4"));

        press(view, store, KeyCode::Enter, none);
        let mut expected = ids;
        let target = expected[0].remove(4);
        expected[2].insert(1, target);
        assert_eq!(board_order(&store.load().unwrap()), expected);
        assert_eq!(view.board, store.load().unwrap());
        assert_eq!(view.selected_task().map(Task::id), Some(target));
        assert!(view.movement.is_none());
    });
}

#[test]
fn movement_enter_and_m_commit_identity_content_and_checklists_once() {
    use kanban_tui::model::ChecklistItemDraft;

    for confirm in [KeyCode::Enter, KeyCode::Char('m')] {
        with_view(|view, store| {
            let (project, mut ids) = movement_fixture(view, store, [3, 2, 2]);
            let target = ids[0][1];
            let content = TaskDraft {
                title: "移動対象".into(),
                description: "first\nsecond\n".into(),
                priority: Priority::High,
                checklist: vec![
                    ChecklistItemDraft {
                        text: "checked".into(),
                        checked: true,
                    },
                    ChecklistItemDraft {
                        text: "unchecked\ncontinuation".into(),
                        checked: false,
                    },
                ],
            }
            .validate()
            .unwrap();
            store.edit_task(target, &content).unwrap();
            *view = BoardView::new(&project, store.load().unwrap());
            let audit =
                rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
            audit
                .execute_batch(
                    "CREATE TABLE movement_audit (id INTEGER);
                     CREATE TRIGGER audit_movement AFTER UPDATE OF column_key ON tasks
                     BEGIN INSERT INTO movement_audit VALUES (NEW.id); END;",
                )
                .unwrap();
            let none = KeyModifiers::NONE;
            press(view, store, KeyCode::Down, none);
            press(view, store, KeyCode::Char('m'), none);
            for code in [
                KeyCode::Down,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Right,
                KeyCode::Left,
            ] {
                press(view, store, code, none);
            }
            assert_eq!(board_order(&store.load().unwrap()), ids);
            press(view, store, confirm, none);
            ids[0].remove(1);
            ids[1].insert(1, target);
            let saved = store.load().unwrap();
            assert_eq!(board_order(&saved), ids);
            assert_eq!(
                saved.column(Column::InProgress)[1].content().fields(),
                content.fields()
            );
            assert_eq!(view.selected_task().map(Task::id), Some(target));
            assert_eq!(view.states[1].selected(), Some(1));
            assert_eq!(view.board, saved);
            assert_eq!(
                audit
                    .query_row("SELECT count(*) FROM movement_audit", [], |row| row
                        .get::<_, i64>(0))
                    .unwrap(),
                1
            );
        });
    }
}

#[test]
fn movement_vertical_swaps_stop_at_edges_and_preserve_other_task_order() {
    with_view(|view, store| {
        let (_, mut ids) = movement_fixture(view, store, [4, 0, 0]);
        let none = KeyModifiers::NONE;
        press(view, store, KeyCode::Down, none);
        let target = ids[0][1];
        for code in [KeyCode::Char('J'), KeyCode::Char('K')] {
            press(view, store, code, KeyModifiers::SHIFT);
            assert!(view.movement.is_none());
            assert_eq!(view.selected_task().map(Task::id), Some(target));
            assert_eq!(board_order(&store.load().unwrap()), ids);
        }
        press(view, store, KeyCode::Char('m'), none);
        for _ in 0..6 {
            press(view, store, KeyCode::Char('j'), none);
        }
        assert_eq!(view.states[0].selected(), Some(3));
        assert_eq!(
            projected_order(view)[0],
            [ids[0][0], ids[0][2], ids[0][3], target]
        );
        press(view, store, KeyCode::Char('k'), none);
        assert_eq!(
            projected_order(view)[0],
            [ids[0][0], ids[0][2], target, ids[0][3]]
        );
        press(view, store, KeyCode::Enter, none);
        ids[0].remove(1);
        ids[0].insert(2, target);
        assert_eq!(board_order(&store.load().unwrap()), ids);
        assert_eq!(view.selected_task().map(Task::id), Some(target));
        press(view, store, KeyCode::Char('m'), none);
        for _ in 0..6 {
            press(view, store, KeyCode::Up, none);
        }
        assert_eq!(view.states[0].selected(), Some(0));
        press(view, store, KeyCode::Char('m'), none);
        ids[0].remove(2);
        ids[0].insert(0, target);
        assert_eq!(board_order(&store.load().unwrap()), ids);
    });
}

#[test]
fn movement_empty_columns_and_noop_confirmation_need_no_store_operation() {
    for confirm in [KeyCode::Enter, KeyCode::Char('m')] {
        with_view(|view, store| {
            let (project, ids) = movement_fixture(view, store, [1, 0, 0]);
            let none = KeyModifiers::NONE;
            press(view, store, KeyCode::Right, none);
            press(view, store, KeyCode::Char('m'), none);
            assert!(view.movement.is_none());
            press(view, store, KeyCode::Left, none);
            for code in [KeyCode::Char('J'), KeyCode::Char('K')] {
                press(view, store, code, KeyModifiers::SHIFT);
            }
            assert_eq!(view.selected_task().map(Task::id), Some(ids[0][0]));
            assert!(view.movement.is_none());
            let blocker =
                rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
            blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
            press(view, store, KeyCode::Char('m'), none);
            for code in [
                KeyCode::Left,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::Right,
                KeyCode::Right,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::Left,
                KeyCode::Left,
            ] {
                press(view, store, code, none);
            }
            assert_eq!((view.column, view.states[0].selected()), (0, Some(0)));
            press(view, store, confirm, none);
            assert!(!view.db_operations_stopped);
            assert!(view.movement.is_none());
            blocker.execute_batch("ROLLBACK").unwrap();
            assert_eq!(board_order(&store.load().unwrap()), ids);
        });
    }
}

#[test]
fn movement_cancel_restores_all_selection_and_scroll_without_persistence() {
    with_view(|view, store| {
        let (_, ids) = movement_fixture(view, store, [16, 10, 2]);
        let none = KeyModifiers::NONE;
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        for column in 0..2 {
            for _ in 0..if column == 0 { 12 } else { 8 } {
                press(view, store, KeyCode::Down, none);
            }
            terminal.draw(|frame| view.draw(frame)).unwrap();
            press(view, store, KeyCode::Right, none);
        }
        press(view, store, KeyCode::Left, none);
        press(view, store, KeyCode::Left, none);
        let states = view.states;
        let target = ids[0][12];
        assert!(states[0].offset() > 0);
        press(view, store, KeyCode::Char('m'), none);
        for code in [
            KeyCode::Right,
            KeyCode::Right,
            KeyCode::Up,
            KeyCode::Left,
            KeyCode::Up,
        ] {
            press(view, store, code, none);
            terminal.draw(|frame| view.draw(frame)).unwrap();
        }
        press(view, store, KeyCode::Esc, none);
        assert!(view.movement.is_none());
        assert_eq!(view.column, 0);
        assert_eq!(view.states, states);
        assert_eq!(view.selected_task().map(Task::id), Some(target));
        assert_eq!(board_order(&store.load().unwrap()), ids);
        assert_eq!(view.board, store.load().unwrap());
    });
}

#[test]
fn movement_blocks_other_modes_and_paste_and_resumes_after_either_small_dimension() {
    for small in [Rect::new(0, 0, 79, 24), Rect::new(0, 0, 80, 23)] {
        with_view(|view, store| {
            let (_, mut ids) = movement_fixture(view, store, [2, 1, 0]);
            let none = KeyModifiers::NONE;
            press(view, store, KeyCode::Char('m'), none);
            press(view, store, KeyCode::Right, none);
            for code in [
                KeyCode::Char('n'),
                KeyCode::Char('e'),
                KeyCode::Char('d'),
                KeyCode::Char('o'),
                KeyCode::Char('?'),
                KeyCode::Tab,
                KeyCode::Char('J'),
                KeyCode::Char('K'),
                KeyCode::Char('y'),
            ] {
                press(view, store, code, none);
            }
            view.handle_paste("ignored\npaste", AREA);
            press(view, store, KeyCode::Char('s'), KeyModifiers::CONTROL);
            assert!(view.form.is_none());
            assert!(view.details.is_none());
            assert!(view.deletion.is_none());
            assert!(!view.help);
            assert_eq!((view.column, view.states[1].selected()), (1, Some(0)));
            for code in [
                KeyCode::Esc,
                KeyCode::Enter,
                KeyCode::Char('m'),
                KeyCode::Left,
                KeyCode::Down,
                KeyCode::Char('n'),
            ] {
                assert!(!view.handle_key(KeyEvent::new(code, none), small, store));
            }
            view.handle_paste("also ignored", small);
            assert!(view.movement.is_some());
            assert_eq!((view.column, view.states[1].selected()), (1, Some(0)));
            assert_eq!(board_order(&store.load().unwrap()), ids);
            let mut terminal = Terminal::new(TestBackend::new(small.width, small.height)).unwrap();
            terminal.draw(|frame| view.draw(frame)).unwrap();
            terminal.backend_mut().resize(80, 24);
            terminal.draw(|frame| view.draw(frame)).unwrap();
            assert!(view.movement.is_some());
            press(view, store, KeyCode::Down, none);
            press(view, store, KeyCode::Enter, none);
            let target = ids[0].remove(0);
            ids[1].insert(1, target);
            assert_eq!(board_order(&store.load().unwrap()), ids);
            assert_eq!(view.selected_task().map(Task::id), Some(target));
        });
    }
}

#[test]
fn movement_global_exit_never_persists_preview_even_when_undersized() {
    for area in [AREA, SMALL, Rect::new(0, 0, 80, 23)] {
        for (code, modifiers) in [
            (KeyCode::Char('q'), KeyModifiers::NONE),
            (KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            with_view(|view, store| {
                let (_, ids) = movement_fixture(view, store, [2, 1, 0]);
                press(view, store, KeyCode::Char('m'), KeyModifiers::NONE);
                press(view, store, KeyCode::Right, KeyModifiers::NONE);
                assert!(view.handle_key(KeyEvent::new(code, modifiers), area, store));
                assert_eq!(board_order(&store.load().unwrap()), ids);
                assert_eq!(board_order(&view.board), ids);
            });
        }
    }
}

#[test]
fn movement_failures_preserve_pre_move_scroll_after_render_and_resize() {
    for committed in [false, true] {
        with_view(|view, store| {
            let (project, ids) = movement_fixture(view, store, [14, 0, 0]);
            let none = KeyModifiers::NONE;
            for _ in 0..12 {
                press(view, store, KeyCode::Down, none);
            }
            let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
            terminal.draw(|frame| view.draw(frame)).unwrap();
            let states = view.states;
            assert!(states[0].offset() > 0);
            let confirmed = store.load().unwrap();
            let fault =
                rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
            if committed {
                fault
                    .execute_batch(
                        "CREATE TRIGGER fail_move_scroll_reload AFTER UPDATE OF column_key ON tasks
                         BEGIN UPDATE tasks SET title=' ' WHERE id=NEW.id; END;",
                    )
                    .unwrap();
            } else {
                fault.execute_batch("BEGIN IMMEDIATE").unwrap();
            }
            press(view, store, KeyCode::Char('m'), none);
            terminal.draw(|frame| view.draw(frame)).unwrap();
            press(view, store, KeyCode::Right, none);
            terminal.draw(|frame| view.draw(frame)).unwrap();
            press(view, store, KeyCode::Enter, none);
            assert!(view.db_operations_stopped);
            for _ in 0..2 {
                terminal.draw(|frame| view.draw(frame)).unwrap();
                assert_eq!(view.states, states);
                assert_eq!(view.board, confirmed);
                assert_eq!(view.selected_task().map(Task::id), Some(ids[0][12]));
            }
            for (width, height) in [(79, 24), (80, 23)] {
                let mut small = Terminal::new(TestBackend::new(width, height)).unwrap();
                small.draw(|frame| view.draw(frame)).unwrap();
                terminal.draw(|frame| view.draw(frame)).unwrap();
                assert_eq!(view.states, states);
            }
            if !committed {
                fault.execute_batch("ROLLBACK").unwrap();
            }
        });
    }
}

#[test]
fn movement_save_failure_restores_confirmed_selection_and_freezes_actions() {
    with_view(|view, store| {
        let (project, ids) = movement_fixture(view, store, [3, 2, 1]);
        let none = KeyModifiers::NONE;
        press(view, store, KeyCode::Down, none);
        let states = view.states;
        let confirmed = store.load().unwrap();
        press(view, store, KeyCode::Char('m'), none);
        press(view, store, KeyCode::Right, none);
        press(view, store, KeyCode::Down, none);
        let blocker =
            rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
        blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
        press(view, store, KeyCode::Enter, none);
        assert!(view.db_operations_stopped);
        assert!(view.movement.as_ref().unwrap().error.is_some());
        assert_eq!(view.board, confirmed);
        assert_eq!(view.column, 0);
        assert_eq!(view.states, states);
        assert_eq!(view.selected_task().map(Task::id), Some(ids[0][1]));
        blocker.execute_batch("ROLLBACK").unwrap();
        for code in [
            KeyCode::Enter,
            KeyCode::Char('m'),
            KeyCode::Esc,
            KeyCode::Char('n'),
            KeyCode::Char('e'),
            KeyCode::Char('d'),
            KeyCode::Right,
            KeyCode::Char('?'),
        ] {
            press(view, store, code, none);
        }
        view.handle_paste("ignored", AREA);
        assert!(view.movement.as_ref().unwrap().error.is_some());
        assert_eq!(view.board, confirmed);
        assert_eq!(view.states, states);
        assert!(view.form.is_none());
        assert!(view.deletion.is_none());
        let actual = blocker
            .prepare("SELECT id FROM tasks ORDER BY column_key,position")
            .unwrap()
            .query_map([], |row| row.get::<_, i64>(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(actual.len(), 6);
        let unchanged: i64 = blocker
            .query_row(
                "SELECT count(*) FROM tasks WHERE id=? AND column_key=(SELECT column_key FROM tasks WHERE id=?) AND position=1",
                [ids[0][1].get(), ids[0][0].get()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(unchanged, 1);
        assert!(view.handle_key(KeyEvent::new(KeyCode::Char('q'), none), SMALL, store));
    });
}

#[test]
fn movement_reload_failure_after_commit_keeps_prior_snapshot_and_never_retries() {
    with_view(|view, store| {
        let (project, ids) = movement_fixture(view, store, [3, 2, 1]);
        let none = KeyModifiers::NONE;
        press(view, store, KeyCode::Down, none);
        let states = view.states;
        let confirmed = store.load().unwrap();
        let fault = rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
        fault
            .execute_batch(
                "CREATE TRIGGER fail_movement_reload AFTER UPDATE OF column_key ON tasks
                 BEGIN UPDATE tasks SET title=' '; END;",
            )
            .unwrap();
        press(view, store, KeyCode::Char('m'), none);
        press(view, store, KeyCode::Right, none);
        press(view, store, KeyCode::Enter, none);
        assert!(view.db_operations_stopped);
        assert!(view.movement.as_ref().unwrap().error.is_some());
        assert_eq!(view.board, confirmed);
        assert_eq!(view.column, 0);
        assert_eq!(view.states, states);
        assert_eq!(view.selected_task().map(Task::id), Some(ids[0][1]));
        let moved: i64 = fault
            .query_row(
                "SELECT count(*) FROM tasks WHERE id=? AND column_key=(SELECT column_key FROM tasks WHERE id=?) AND position=1",
                [ids[0][1].get(), ids[1][0].get()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(moved, 1);
        fault
            .execute_batch("DROP TRIGGER fail_movement_reload; UPDATE tasks SET title='repaired';")
            .unwrap();
        for code in [
            KeyCode::Enter,
            KeyCode::Char('m'),
            KeyCode::Esc,
            KeyCode::Left,
            KeyCode::Char('n'),
            KeyCode::Char('d'),
        ] {
            press(view, store, code, none);
        }
        assert_eq!(view.board, confirmed);
        assert_eq!(view.states, states);
        assert!(view.movement.as_ref().unwrap().error.is_some());
        let still_moved: i64 = fault
            .query_row(
                "SELECT count(*) FROM tasks WHERE id=? AND column_key=(SELECT column_key FROM tasks WHERE id=?) AND position=1",
                [ids[0][1].get(), ids[1][0].get()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(still_moved, 1);
        assert!(view.handle_key(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            SMALL,
            store,
        ));
    });
}

#[test]
fn movement_preview_scroll_follows_the_fixed_task_identity() {
    with_view(|view, store| {
        let (_, ids) = movement_fixture(view, store, [16, 16, 0]);
        let none = KeyModifiers::NONE;
        let target = ids[0][0];
        press(view, store, KeyCode::Char('m'), none);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        for _ in 0..14 {
            press(view, store, KeyCode::Down, none);
            terminal.draw(|frame| view.draw(frame)).unwrap();
        }
        assert_eq!(view.states[0].selected(), Some(14));
        assert!(view.states[0].offset() > 0);
        assert_eq!(projected_order(view)[0][14], target);
        press(view, store, KeyCode::Right, none);
        terminal.draw(|frame| view.draw(frame)).unwrap();
        assert_eq!(view.states[1].selected(), Some(14));
        assert!(view.states[1].offset() > 0);
        let screen = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(screen.contains("task-0-0"));
        assert_eq!(projected_order(view)[1][14], target);
        assert_eq!(board_order(&store.load().unwrap()), ids);
        press(view, store, KeyCode::Esc, none);
        assert_eq!(view.selected_task().map(Task::id), Some(target));
        assert_eq!(view.states[0].offset(), 0);
    });
}

#[test]
fn movement_cannot_start_inside_existing_modals() {
    for open in [
        KeyCode::Char('n'),
        KeyCode::Char('e'),
        KeyCode::Char('d'),
        KeyCode::Char('o'),
        KeyCode::Char('?'),
    ] {
        with_view(|view, store| {
            let (_, ids) = movement_fixture(view, store, [2, 1, 0]);
            let none = KeyModifiers::NONE;
            press(view, store, open, none);
            press(view, store, KeyCode::Char('m'), none);
            assert!(view.movement.is_none());
            assert_eq!(board_order(&store.load().unwrap()), ids);
            assert_eq!(board_order(&view.board), ids);
        });
    }
}
