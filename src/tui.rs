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
        if self.help {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?')) {
                self.help = false;
            }
            return false;
        }
        if let Some(details) = &mut self.details {
            match key.code {
                KeyCode::Esc => self.details = None,
                KeyCode::Up | KeyCode::Char('k') => details.move_cursor(CursorMove::Up),
                KeyCode::Down | KeyCode::Char('j') => details.move_cursor(CursorMove::Down),
                KeyCode::Left | KeyCode::Char('h') => details.move_cursor(CursorMove::Back),
                KeyCode::Right | KeyCode::Char('l') => details.move_cursor(CursorMove::Forward),
                KeyCode::Home => details.move_cursor(CursorMove::Head),
                KeyCode::End => details.move_cursor(CursorMove::End),
                _ => {}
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
            KeyCode::Enter | KeyCode::Char('o') => {
                if let Some(task) = self.selected_task() {
                    let mut details = TextArea::new(
                        task.content()
                            .fields()
                            .description
                            .split('\n')
                            .map(String::from)
                            .collect(),
                    );
                    details.set_block(Block::bordered().title("説明（読取専用）"));
                    details.set_cursor_line_style(Style::default());
                    self.details = Some(details);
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
            let notice = if self.form.is_some() {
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
                     タスクの削除・検索は未対応です。\n\
                     80列×24行未満では入力欄を隠し、通常操作を停止します。\n\
                     フォーム中のEscも未保存入力を即時破棄しません。確認には画面を広げてください。\n\
                     DBエラー後は読み取り専用。Escで終了すると入力も失われます。",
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
            Paragraph::new("矢印/hjkl: 選択  n: 作成  e: 編集  Enter/o: 詳細  ?: help  q: 終了"),
            footer,
        );
    }
}

#[cfg(test)]
mod tests {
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

    fn press(
        view: &mut BoardView,
        store: &mut Store,
        code: KeyCode,
        modifiers: KeyModifiers,
    ) -> bool {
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

                let mut terminal =
                    Terminal::new(TestBackend::new(small.width, small.height)).unwrap();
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
        let project =
            std::env::temp_dir().join(format!("kanban-view-{}-{stamp}", std::process::id()));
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
        let blocker =
            rusqlite::Connection::open(project.join(".kanban-tui/board.sqlite3")).unwrap();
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
            press(view, store, KeyCode::Tab, none);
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
}
