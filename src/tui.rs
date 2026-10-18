use std::io;
use std::path::Path;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use kanban_tui::model::{Board, Column, Priority};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState, Paragraph};
use ratatui::{DefaultTerminal, Frame};

const COLUMNS: [(Column, &str); 3] = [
    (Column::Todo, "未着手"),
    (Column::InProgress, "作業中"),
    (Column::Done, "完了"),
];

pub(super) fn run(project: &Path, board: &Board) -> io::Result<()> {
    let mut view = BoardView::new(project, board);
    let result = ratatui::try_init().and_then(|mut terminal| {
        let result = event_loop(&mut terminal, &mut view);
        let cursor = terminal.show_cursor();
        result.and(cursor)
    });
    // Attempt cleanup even when initialization or the event loop failed.
    // Ratatui's initialization also installs its terminal-restoring panic hook.
    let restored = ratatui::try_restore();
    result.and(restored)
}

fn event_loop(terminal: &mut DefaultTerminal, view: &mut BoardView<'_>) -> io::Result<()> {
    loop {
        let area = terminal.draw(|frame| view.draw(frame))?.area;
        if let Event::Key(key) = event::read()?
            && view.handle_key(key, area)
        {
            return Ok(());
        }
    }
}

struct BoardView<'a> {
    header: String,
    lists: [List<'a>; 3],
    states: [ListState; 3],
    lengths: [usize; 3],
    column: usize,
    help: bool,
}

impl<'a> BoardView<'a> {
    fn new(project: &Path, board: &'a Board) -> Self {
        let lengths = COLUMNS.map(|(column, _)| board.column(column).len());
        // The snapshot is read-only: prepare card text once, not on every redraw.
        let lists = COLUMNS.map(|(column, _)| {
            let items = board.column(column).iter().map(|task| {
                let draft = task.content().as_draft();
                let priority = match draft.priority {
                    Priority::High => "高",
                    Priority::Medium => "中",
                    Priority::Low => "低",
                };
                let checked = draft.checklist.iter().filter(|item| item.checked).count();
                ListItem::new(vec![
                    Line::from(draft.title.as_str()),
                    Line::from(format!(
                        "優先度:{priority} チェック:{checked}/{}",
                        draft.checklist.len()
                    )),
                ])
            });
            List::new(items)
                .highlight_symbol("> ")
                .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        });
        Self {
            header: format!("project: {}", project.display()),
            lists,
            states: lengths
                .map(|length| ListState::default().with_selected((length > 0).then_some(0))),
            lengths,
            column: 0,
            help: false,
        }
    }

    fn handle_key(&mut self, key: KeyEvent, area: Rect) -> bool {
        if key.kind == KeyEventKind::Release {
            return false;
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
            _ => {}
        }
        false
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        let area = frame.area();
        if area.width < 80 || area.height < 24 {
            frame.render_widget(
                Paragraph::new("端末を80列×24行以上に広げてください。\nq: 終了"),
                area,
            );
            return;
        }
        if self.help {
            frame.render_widget(
                Paragraph::new(
                    "←/→ または h/l: 列を選択\n\
                     ↑/↓ または k/j: タスクを選択（端で停止）\n\
                     二重枠の列が操作対象。> と反転表示が選択タスクです。\n\
                     カード: タイトル・優先度・チェック完了数/総数\n\
                     長いタイトルは列幅で省略表示します。\n\n\
                     ?: このhelpを表示 / 戻る\n\
                     Esc: helpから戻る\n\
                     q / Ctrl-C: 終了\n\n\
                     現在は表示・選択のみ。作成・編集・削除・検索は未対応です。\n\
                     80列×24行未満では選択を停止し、広げると再開します。",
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
            } else {
                frame.render_stateful_widget(&self.lists[index], inner, &mut self.states[index]);
            }
        }
        frame.render_widget(
            Paragraph::new("矢印/hjkl: 選択  ?: help  q: 終了  [表示のみ]"),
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
        drop(store);
        fs::remove_dir_all(&project).unwrap();
        let mut view = BoardView::new(&project, &board);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let area = Rect::new(0, 0, 80, 24);
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        for _ in 0..30 {
            assert!(!view.handle_key(key(KeyCode::Down), area));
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
        view.handle_key(key(KeyCode::Up), small);
        view.handle_key(key(KeyCode::Right), small);
        view.handle_key(key(KeyCode::Char('?')), small);
        assert_eq!(view.column, 0);
        assert_eq!(view.states[0].selected(), Some(13));
        assert!(!view.help);

        view.handle_key(key(KeyCode::Char('?')), area);
        view.handle_key(key(KeyCode::Up), area);
        view.handle_key(key(KeyCode::Right), area);
        assert_eq!(view.column, 0);
        assert_eq!(view.states[0].selected(), Some(13));
        view.handle_key(key(KeyCode::Esc), area);
        view.handle_key(key(KeyCode::Right), area);
        view.handle_key(key(KeyCode::Down), area);
        assert_eq!(view.column, 1);
        assert_eq!(view.states[1].selected(), None);
        view.handle_key(key(KeyCode::Left), area);
        view.handle_key(key(KeyCode::Up), area);
        assert_eq!(view.states[0].selected(), Some(12));
        assert!(view.handle_key(key(KeyCode::Char('q')), small));
    }
}
