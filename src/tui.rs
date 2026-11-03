use std::io;
use std::path::Path;

use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
    KeyModifiers,
};
use kanban_tui::model::{
    Board, Column, Priority, TITLE_MAX_CHARS, Task, TaskDraft, TaskId, TaskValidationError,
    TitleError,
};
use kanban_tui::store::Store;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{
    Block, BorderType, HighlightSpacing, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::{DefaultTerminal, Frame};
use ratatui_textarea::{CursorMove, TextArea, WrapMode};

const COLUMNS: [(Column, &str); 3] = [
    (Column::Todo, "未着手"),
    (Column::InProgress, "作業中"),
    (Column::Done, "完了"),
];

const SAVE_FAILURE_GUIDANCE: &str = "DB操作を停止しました。保存済みの場合もあるため、そのまま再試行しないでください。\n\
     入力はこの画面にだけ残っています。終了すると失われます。\n\
     1. 終了前に、必要な入力をアプリ外へ控えてください。\n\
        Ctrl-Cは内部コピーのみで、終了後には使えません。\n\
     2. Escで終了し、同じプロジェクトで起動し直してください。\n\
     3. 対象タスクの保存結果を確認してから、必要な変更だけ入力してください。";

const DELETE_FAILURE_GUIDANCE: &str = "DB操作を停止しました。削除済みの場合もあるため、そのまま再試行しないでください。\n\
     q / Ctrl-Cで終了し、同じプロジェクトで起動し直してください。\n\
     対象タスクの保存結果を確認してください。この画面は削除前の表示です。";

pub(super) fn run(project: &Path, board: Board, store: &mut Store) -> io::Result<()> {
    let mut view = BoardView::new(project, board);
    let result = ratatui::try_init().and_then(|mut terminal| {
        // Ratatui 0.30 does not manage bracketed paste. Chain its restoring hook.
        let restore_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = crossterm::execute!(io::stdout(), DisableBracketedPaste);
            restore_hook(info);
        }));
        crossterm::execute!(io::stdout(), EnableBracketedPaste)?;
        let result = event_loop(&mut terminal, &mut view, store);
        let cursor = terminal.show_cursor();
        result.and(cursor)
    });
    // Attempt cleanup even when initialization or the event loop failed.
    // Ratatui's initialization also installs its terminal-restoring panic hook.
    let paste_restored = crossterm::execute!(io::stdout(), DisableBracketedPaste);
    let restored = ratatui::try_restore();
    result.and(paste_restored).and(restored)
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    view: &mut BoardView,
    store: &mut Store,
) -> io::Result<()> {
    loop {
        let area = terminal.draw(|frame| view.draw(frame))?.area;
        match event::read()? {
            Event::Key(key) if view.handle_key(key, area, store) => return Ok(()),
            Event::Paste(text) => view.handle_paste(&text, area),
            _ => {}
        }
    }
}

struct BoardView {
    header: String,
    board: Board,
    lists: [List<'static>; 3],
    states: [ListState; 3],
    lengths: [usize; 3],
    column: usize,
    help: bool,
    form: Option<TaskForm>,
    details: Option<TextArea<'static>>,
    deletion: Option<TaskDeletion>,
    db_operations_stopped: bool,
    clipboard: String,
}

struct TaskForm {
    id: Option<TaskId>,
    title: TextArea<'static>,
    description: TextArea<'static>,
    description_focused: bool,
    discard_confirmation: bool,
    error: Option<String>,
}

struct TaskDeletion {
    id: TaskId,
    description: TextArea<'static>,
    error: Option<TextArea<'static>>,
}

fn read_only_text(text: &str, heading: &'static str) -> TextArea<'static> {
    let mut viewer = TextArea::new(text.split('\n').map(String::from).collect());
    viewer.set_block(Block::bordered().title(heading));
    viewer.set_cursor_line_style(Style::default());
    viewer
}

fn move_read_only_cursor(viewer: &mut TextArea<'_>, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') => viewer.move_cursor(CursorMove::Up),
        KeyCode::Down | KeyCode::Char('j') => viewer.move_cursor(CursorMove::Down),
        KeyCode::Left | KeyCode::Char('h') => viewer.move_cursor(CursorMove::Back),
        KeyCode::Right | KeyCode::Char('l') => viewer.move_cursor(CursorMove::Forward),
        KeyCode::Home => viewer.move_cursor(CursorMove::Head),
        KeyCode::End => viewer.move_cursor(CursorMove::End),
        _ => {}
    }
}

impl TaskForm {
    fn new(task: Option<&Task>) -> Self {
        let fields = task.map(|task| task.content().fields());
        let mut title = TextArea::from([fields.map_or("", |fields| fields.title.as_str())]);
        title.set_wrap_mode(WrapMode::None);
        title.set_cursor_line_style(Style::default());
        let mut description = TextArea::new(
            fields
                .map_or("", |fields| fields.description.as_str())
                .split('\n')
                .map(String::from)
                .collect(),
        );
        description.set_cursor_line_style(Style::default());
        let mut form = Self {
            id: task.map(Task::id),
            title,
            description,
            description_focused: false,
            discard_confirmation: false,
            error: None,
        };
        form.update_focus();
        form
    }

    fn editor(&self) -> &TextArea<'static> {
        if self.description_focused {
            &self.description
        } else {
            &self.title
        }
    }

    fn editor_mut(&mut self) -> &mut TextArea<'static> {
        if self.description_focused {
            &mut self.description
        } else {
            &mut self.title
        }
    }

    fn update_focus(&mut self) {
        for (editor, label, active) in [
            (
                &mut self.title,
                "タイトル（単一行）",
                !self.description_focused,
            ),
            (
                &mut self.description,
                "説明（複数行）",
                self.description_focused,
            ),
        ] {
            editor.set_block(Block::bordered().title(label).border_type(if active {
                BorderType::Double
            } else {
                BorderType::Plain
            }));
            editor.set_cursor_style(if active {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            });
        }
    }

    fn is_dirty(&self, original: Option<&TaskDraft>) -> bool {
        self.title.lines()[0] != original.map_or("", |fields| fields.title.as_str())
            || self
                .description
                .lines()
                .iter()
                .map(String::as_str)
                .ne(original
                    .map_or("", |fields| fields.description.as_str())
                    .split('\n'))
    }

    fn selected_text(&self) -> Option<String> {
        let ((start_row, start_col), (end_row, end_col)) = self.editor().selection_range()?;
        if (start_row, start_col) == (end_row, end_col) {
            return None;
        }
        let mut selected = String::new();
        for row in start_row..=end_row {
            if row > start_row {
                selected.push('\n');
            }
            let start = if row == start_row { start_col } else { 0 };
            let end = if row == end_row { end_col } else { usize::MAX };
            selected.extend(
                self.editor().lines()[row]
                    .chars()
                    .skip(start)
                    .take(end - start),
            );
        }
        Some(selected)
    }

    fn move_cursor(&mut self, movement: CursorMove, selecting: bool) {
        let editor = self.editor_mut();
        if selecting {
            if !editor.is_selecting() {
                editor.start_selection();
            }
        } else {
            editor.cancel_selection();
        }
        editor.move_cursor(movement);
    }

    fn insert_text(&mut self, text: &str) {
        if !self.description_focused && (text.contains('\r') || text.contains('\n')) {
            self.error = Some("改行を含む貼り付けは受け付けません。タイトルは単一行です。".into());
        } else if !text.is_empty() && self.editor_mut().insert_str(text) {
            self.error = None;
        }
    }
}

impl BoardView {
    fn new(project: &Path, board: Board) -> Self {
        let lengths = COLUMNS.map(|(column, _)| board.column(column).len());
        Self {
            header: format!("project: {}", project.display()),
            lists: Self::cards(&board),
            board,
            states: lengths
                .map(|length| ListState::default().with_selected((length > 0).then_some(0))),
            lengths,
            column: 0,
            help: false,
            form: None,
            details: None,
            deletion: None,
            db_operations_stopped: false,
            clipboard: String::new(),
        }
    }

    fn cards(board: &Board) -> [List<'static>; 3] {
        // Own card text so a committed snapshot can replace it without self-borrows.
        COLUMNS.map(|(column, _)| {
            let items = board.column(column).iter().map(|task| {
                let fields = task.content().fields();
                let priority = match fields.priority {
                    Priority::High => "高",
                    Priority::Medium => "中",
                    Priority::Low => "低",
                };
                let checked = fields.checklist.iter().filter(|item| item.checked).count();
                ListItem::new(vec![
                    Line::from(fields.title.clone()),
                    Line::from(format!(
                        "優先度:{priority} チェック:{checked}/{}",
                        fields.checklist.len()
                    )),
                ])
            });
            List::new(items)
                .highlight_symbol("> ")
                .highlight_spacing(HighlightSpacing::Always)
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        })
    }

    fn selected_task(&self) -> Option<&Task> {
        self.states[self.column]
            .selected()
            .and_then(|index| self.board.column(COLUMNS[self.column].0).get(index))
    }

    fn handle_key(&mut self, key: KeyEvent, area: Rect, store: &mut Store) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
        }
        if self.form.is_some() {
            return self.handle_form_key(key, area, store);
        }
        if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c') {
            return true;
        }
        if !key.modifiers.is_empty() && key.modifiers != KeyModifiers::SHIFT {
            return false;
        }
        if key.code == KeyCode::Char('q') {
            return true;
        }
        if area.width < 80 || area.height < 24 {
            return false;
        }
        if self.deletion.is_some() {
            if !self.db_operations_stopped {
                match key.code {
                    KeyCode::Char('y') => self.confirm_deletion(store),
                    KeyCode::Char('n') | KeyCode::Esc => self.deletion = None,
                    _ => {
                        let deletion = self.deletion.as_mut().unwrap();
                        move_read_only_cursor(&mut deletion.description, key.code);
                    }
                }
            } else {
                let deletion = self.deletion.as_mut().unwrap();
                if let Some(error) = &mut deletion.error {
                    move_read_only_cursor(error, key.code);
                }
            }
            return false;
        }
        if self.help {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                self.help = false;
            }
            return false;
        }
        if let Some(details) = &mut self.details {
            match key.code {
                KeyCode::Esc => self.details = None,
                _ => move_read_only_cursor(details, key.code),
            }
            return false;
        }
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.column = self.column.saturating_sub(1),
            KeyCode::Right | KeyCode::Char('l') => self.column = (self.column + 1).min(2),
            KeyCode::Up | KeyCode::Char('k') => {
                if let Some(selected) = self.states[self.column].selected() {
                    self.states[self.column].select(Some(selected.saturating_sub(1)));
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if let Some(selected) = self.states[self.column].selected() {
                    self.states[self.column]
                        .select(Some((selected + 1).min(self.lengths[self.column] - 1)));
                }
            }
            KeyCode::Char('?') => self.help = true,
            KeyCode::Char('n') if !self.db_operations_stopped => {
                self.form = Some(TaskForm::new(None))
            }
            KeyCode::Char('e') if !self.db_operations_stopped => {
                if let Some(task) = self.selected_task() {
                    self.form = Some(TaskForm::new(Some(task)));
                }
            }
            KeyCode::Char('d') if !self.db_operations_stopped => {
                if let Some(task) = self.selected_task() {
                    self.deletion = Some(TaskDeletion {
                        id: task.id(),
                        description: read_only_text(
                            &task.content().fields().description,
                            "説明（読取専用）",
                        ),
                        error: None,
                    });
                }
            }
            KeyCode::Enter | KeyCode::Char('o') => {
                if let Some(task) = self.selected_task() {
                    self.details = Some(read_only_text(
                        &task.content().fields().description,
                        "説明（読取専用）",
                    ));
                }
            }
            _ => {}
        }
        false
    }

    fn cancel_form(&mut self) {
        let form = self.form.as_ref().expect("task form is open");
        if form.discard_confirmation {
            self.form.as_mut().unwrap().discard_confirmation = false;
        } else {
            let original = form
                .id
                .and_then(|_| self.selected_task())
                .map(|task| task.content().fields());
            if form.is_dirty(original) {
                self.form.as_mut().unwrap().discard_confirmation = true;
            } else {
                self.form = None;
            }
        }
    }

    fn handle_form_key(&mut self, key: KeyEvent, area: Rect, store: &mut Store) -> bool {
        if key.modifiers.is_empty() && key.code == KeyCode::Esc {
            if self.db_operations_stopped {
                return true;
            }
            self.cancel_form();
            return false;
        }
        if area.width < 80 || area.height < 24 {
            return false;
        }
        let form = self.form.as_mut().expect("task form is open");
        if form.discard_confirmation {
            if key.modifiers.is_empty() {
                match key.code {
                    KeyCode::Char('y') => self.form = None,
                    KeyCode::Char('n') => form.discard_confirmation = false,
                    _ => {}
                }
            }
            return false;
        }
        if key.modifiers == KeyModifiers::CONTROL {
            match key.code {
                KeyCode::Char('c') => {
                    if let Some(selected) = form.selected_text() {
                        self.clipboard = selected;
                    }
                    return false;
                }
                KeyCode::Char('a') => {
                    // Avoid the native u16 Jump limit, including multi-line selections.
                    let editor = form.editor_mut();
                    editor.cancel_selection();
                    editor.move_cursor(CursorMove::Top);
                    editor.move_cursor(CursorMove::Head);
                    editor.start_selection();
                    editor.move_cursor(CursorMove::Bottom);
                    editor.move_cursor(CursorMove::End);
                    return false;
                }
                _ => {}
            }
        } else if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT {
            if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
                form.description_focused = !form.description_focused;
                form.update_focus();
                return false;
            }
            let movement = match key.code {
                KeyCode::Left => Some(CursorMove::Back),
                KeyCode::Right => Some(CursorMove::Forward),
                KeyCode::Up => Some(CursorMove::Up),
                KeyCode::Down => Some(CursorMove::Down),
                KeyCode::Home => Some(CursorMove::Head),
                KeyCode::End => Some(CursorMove::End),
                _ => None,
            };
            if let Some(movement) = movement {
                form.move_cursor(movement, key.modifiers == KeyModifiers::SHIFT);
                return false;
            }
        }
        // Failed saves freeze both fields and their histories, not navigation/copy.
        if self.db_operations_stopped {
            return false;
        }
        let modified = if key.modifiers == KeyModifiers::CONTROL {
            match key.code {
                KeyCode::Char('s') => {
                    self.save_form(store);
                    return false;
                }
                KeyCode::Char('x') => {
                    if let Some(selected) = form.selected_text() {
                        self.clipboard = selected;
                        form.editor_mut().delete_char()
                    } else {
                        false
                    }
                }
                KeyCode::Char('v') => {
                    form.insert_text(&self.clipboard);
                    return false;
                }
                KeyCode::Char('z') => form.editor_mut().undo(),
                KeyCode::Char('y') => form.editor_mut().redo(),
                _ => false,
            }
        } else if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT {
            match key.code {
                KeyCode::Enter if form.description_focused => {
                    form.description.insert_newline();
                    true
                }
                KeyCode::Backspace => form.editor_mut().delete_char(),
                KeyCode::Delete => form.editor_mut().delete_next_char(),
                KeyCode::Char(character) if !character.is_control() => {
                    form.editor_mut().insert_char(character);
                    true
                }
                _ => false,
            }
        } else {
            false
        };
        if modified {
            form.error = None;
        }
        false
    }

    fn handle_paste(&mut self, text: &str, area: Rect) {
        if self.db_operations_stopped || area.width < 80 || area.height < 24 {
            return;
        }
        if let Some(form) = &mut self.form
            && !form.discard_confirmation
        {
            form.insert_text(text);
        }
    }

    fn save_form(&mut self, store: &mut Store) {
        let form = self.form.as_ref().expect("task form is open");
        let id = form.id;
        let original = id
            .and_then(|_| self.selected_task())
            .map(|task| task.content().fields());
        let content = match (TaskDraft {
            title: form.title.lines()[0].clone(),
            description: form.description.lines().join("\n"),
            priority: original.map_or(Priority::default(), |fields| fields.priority),
            checklist: original.map_or_else(Vec::new, |fields| fields.checklist.clone()),
        })
        .validate()
        {
            Ok(content) => content,
            Err(invalid) => {
                self.form.as_mut().unwrap().error = Some(match invalid.error {
                    TaskValidationError::Title(TitleError::TooLong) => {
                        format!("タイトルは{TITLE_MAX_CHARS}文字まで")
                    }
                    _ => "タイトルは空・空白だけにできません。単一行で入力してください。".into(),
                });
                return;
            }
        };
        // Keep the input until both commit and the new display snapshot succeed.
        let result = match id {
            Some(id) => store.edit_task(id, &content),
            None => store
                .create_task(COLUMNS[self.column].0, &content)
                .map(|_| ()),
        }
        .and_then(|()| store.load());
        match result {
            Ok(board) => {
                self.lists = Self::cards(&board);
                self.lengths = COLUMNS.map(|(column, _)| board.column(column).len());
                self.board = board;
                if id.is_none() {
                    self.states[self.column].select(Some(self.lengths[self.column] - 1));
                }
                self.form = None;
            }
            Err(error) => {
                self.form.as_mut().unwrap().error =
                    Some(format!("{error}\n{SAVE_FAILURE_GUIDANCE}"));
                self.db_operations_stopped = true;
            }
        }
    }

    fn confirm_deletion(&mut self, store: &mut Store) {
        let id = self.deletion.as_ref().expect("deletion is open").id;
        // A successful commit alone cannot establish the new display snapshot.
        match store.delete_task(id).and_then(|()| store.load()) {
            Ok(board) => {
                let selected = self.states[self.column].selected().unwrap();
                self.lists = Self::cards(&board);
                self.lengths = COLUMNS.map(|(column, _)| board.column(column).len());
                self.board = board;
                self.states[self.column].select(
                    self.lengths[self.column]
                        .checked_sub(1)
                        .map(|last| selected.min(last)),
                );
                self.deletion = None;
            }
            Err(error) => {
                self.deletion.as_mut().unwrap().error = Some(read_only_text(
                    &format!("{error}\n{DELETE_FAILURE_GUIDANCE}"),
                    "エラー詳細（読取専用）",
                ));
                self.db_operations_stopped = true;
            }
        }
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        let area = frame.area();
        if area.width < 80 || area.height < 24 {
            if self.form.is_some() && self.db_operations_stopped {
                frame.render_widget(
                    Paragraph::new(format!(
                        "端末を80列×24行以上に広げると入力を確認できます。\n{SAVE_FAILURE_GUIDANCE}"
                    ))
                    .wrap(Wrap { trim: false }),
                    area,
                );
                return;
            }
            let notice = if self.deletion.is_some() && self.db_operations_stopped {
                "端末を80列×24行以上に広げるとエラー詳細を確認できます。\nDB操作を停止しました。この画面は削除前の表示です。\nq / Ctrl-Cで終了し、同じプロジェクトで起動し直して削除結果を確認してください。"
            } else if self.form.is_some() {
                "端末を80列×24行以上に広げてください。\n入力は保持しています。Esc: 取消を要求／破棄確認から戻る\n未保存の変更を破棄するには、画面を広げて確認してください。"
            } else {
                "端末を80列×24行以上に広げてください。\nq / Ctrl-C: 終了（内部クリップボードは失われます）"
            };
            frame.render_widget(Paragraph::new(notice), area);
            return;
        }
        if let Some(form) = &self.form {
            let [heading, title, description, message, footer] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(3),
                Constraint::Length(if self.db_operations_stopped { 12 } else { 2 }),
                Constraint::Length(3),
            ])
            .areas(area);
            frame.render_widget(
                Paragraph::new(if form.id.is_some() {
                    "タスク編集（優先度・チェック項目は変更しません）"
                } else {
                    "タスク作成（選択列の末尾 / 優先度:中・チェック項目なし）"
                }),
                heading,
            );
            frame.render_widget(&form.title, title);
            frame.render_widget(&form.description, description);
            frame.render_widget(
                Paragraph::new(if form.discard_confirmation {
                    "未保存の変更を破棄しますか？ y: 破棄 / n・Esc: 入力に戻る"
                } else {
                    form.error.as_deref().unwrap_or("")
                })
                .wrap(Wrap { trim: false }),
                message,
            );
            frame.render_widget(Paragraph::new(if self.db_operations_stopped {
                "入力は読み取り専用。Tab: 欄切替  矢印 Home/End・Shift: 移動・選択\nCtrl-A: 欄の全選択  Ctrl-C: 内部コピー（OS連携なし）\nEsc: 終了（入力と内部クリップボードは失われます）"
            } else {
                "Tab: 欄切替  Ctrl-S: 保存  Esc: 取消（変更時は破棄確認）\n説明でEnter: 改行  矢印 Home/End・Shift: 移動・選択  Ctrl-A: 欄の全選択\nCtrl-C/X/V: 内部コピー/切取/貼付  Ctrl-Z/Y: 戻す/やり直す  qなども文字入力"
            }), footer);
            return;
        }
        if let Some(deletion) = &self.deletion {
            let [warning, title, description, error_area, footer] = Layout::vertical([
                Constraint::Length(2),
                Constraint::Length(3),
                if deletion.error.is_some() {
                    Constraint::Length(4)
                } else {
                    Constraint::Min(0)
                },
                if deletion.error.is_some() {
                    Constraint::Min(0)
                } else {
                    Constraint::Length(0)
                },
                Constraint::Length(3),
            ])
            .areas(area);
            let target = self
                .board
                .column(COLUMNS[self.column].0)
                .iter()
                .find(|task| task.id() == deletion.id)
                .expect("deletion target remains in the confirmed snapshot");
            frame.render_widget(
                Paragraph::new("このタスクとチェックリストを削除します。削除は取り消せません。"),
                warning,
            );
            frame.render_widget(
                Paragraph::new(target.content().fields().title.as_str())
                    .block(Block::bordered().title("タスク削除確認")),
                title,
            );
            frame.render_widget(&deletion.description, description);
            if let Some(error) = &deletion.error {
                frame.render_widget(error, error_area);
            }
            frame.render_widget(
                Paragraph::new(if self.db_operations_stopped {
                    "矢印/hjkl Home/End: エラー詳細を移動\nq / Ctrl-C: 終了（再起動後に削除結果を確認してください）"
                } else {
                    "矢印/hjkl Home/End: 説明を移動\ny: 削除 / n・Esc: 取消\nq / Ctrl-C: 削除せず終了"
                }),
                footer,
            );
            return;
        }
        if let Some(details) = &self.details {
            let [title, description, footer] = Layout::vertical([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .areas(area);
            frame.render_widget(
                Paragraph::new(
                    self.selected_task()
                        .unwrap()
                        .content()
                        .fields()
                        .title
                        .as_str(),
                )
                .block(Block::bordered().title("タスク詳細")),
                title,
            );
            frame.render_widget(details, description);
            frame.render_widget(
                Paragraph::new("矢印/hjkl Home/End: 説明を移動  Esc: ボードへ戻る  q: 終了"),
                footer,
            );
            return;
        }
        if self.help {
            frame.render_widget(
                Paragraph::new(
                    "←/→ または h/l: 列を選択\n\
                     ↑/↓ または k/j: タスクを選択（端で停止）\n\
                     二重枠の列が操作対象。その列だけ > と反転で選択タスクを示します。\n\
                     カード: タイトル・優先度・チェック完了数/総数\n\
                     長いタイトルは列幅で省略表示します。\n\n\
                     n: 選択列の末尾にタスク作成 / e: 選択タスクを編集\n\
                     d: 選択タスクの削除確認（yで削除、n/Escで取消。取り消せません）\n\
                     Enter / o: 詳細（説明内は矢印/hjklで移動、Escで戻る）\n\
                     フォーム: Tabでタイトル・説明を切替 / Ctrl-Sで保存\n\
                     タイトルでEnterは保存せず、説明でEnterは改行します。\n\
                     Esc: 取消（変更時は破棄確認。yで破棄、n/Escで入力に戻る）\n\
                     矢印 Home/End: 移動 / Shift: 選択 / Ctrl-A: 欄の全選択\n\
                     Backspace/Delete: 削除 / Ctrl-Z/Y: 元に戻す/やり直す\n\
                     フォーム中のCtrl-C/X/V: 内部コピー/切取/貼付（OS連携なし）\n\
                     Ctrl-Cは選択なしなら何もしません。フォーム中は終了しません。\n\
                     ?: helpを表示 / ?・Esc: helpから戻る\n\
                     q / Ctrl-C: フォーム外で終了（内部クリップボードは失われます）\n\
                     タスクの検索・列移動・並べ替えは未対応です。\n\
                     80列×24行未満では入力欄を隠し、通常操作を停止します。\n\
                     フォーム中のEscも未保存入力を即時破棄しません。確認には画面を広げてください。\n\
                     DBエラー後は操作停止。フォームはEsc、削除確認はq / Ctrl-Cで終了。",
                )
                .block(Block::bordered().title("操作help")),
                area,
            );
            return;
        }
        let [header, columns, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(self.header.as_str()), header);
        let areas = Layout::horizontal([Constraint::Ratio(1, 3); 3]).split(columns);
        for (index, (_, name)) in COLUMNS.iter().enumerate() {
            let block = Block::bordered()
                .title(format!("{name} ({})", self.lengths[index]))
                .border_type(if self.column == index {
                    BorderType::Double
                } else {
                    BorderType::Plain
                });
            let inner = block.inner(areas[index]);
            frame.render_widget(block, areas[index]);
            if self.lengths[index] == 0 {
                frame.render_widget(Paragraph::new("タスクはありません"), inner);
            } else if self.column == index {
                frame.render_stateful_widget(&self.lists[index], inner, &mut self.states[index]);
            } else {
                // Hide inactive selection without losing its remembered position or scroll.
                let mut inactive = ListState::default().with_offset(self.states[index].offset());
                frame.render_stateful_widget(&self.lists[index], inner, &mut inactive);
            }
        }
        frame.render_widget(
            Paragraph::new(
                "矢印/hjkl: 選択  n: 作成  e: 編集  d: 削除  Enter/o: 詳細  ?: help  q: 終了",
            ),
            footer,
        );
    }
}

#[cfg(test)]
mod tests;
