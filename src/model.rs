/// A task's status, represented by its column on the board.
/// These variants do not define database values or allowed transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Todo,
    InProgress,
    Done,
}

impl Column {
    pub(crate) fn index(self) -> usize {
        match self {
            Self::Todo => 0,
            Self::InProgress => 1,
            Self::Done => 2,
        }
    }
}

/// Importance, independent of a task's manual position in its column.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Priority {
    High,
    #[default]
    Medium,
    Low,
}

/// Maximum title length in Unicode scalar values (`char`), including whitespace.
pub const TITLE_MAX_CHARS: usize = 39;

/// A nonblank title of at most 39 `char`s without CR or LF, preserved verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleError {
    Blank,
    LineBreak,
    TooLong,
}

impl TryFrom<String> for Title {
    type Error = TitleError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        validate_title(&value)?;
        Ok(Self(value))
    }
}

impl Title {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_title(value: &str) -> Result<(), TitleError> {
    if value.contains(['\r', '\n']) {
        return Err(TitleError::LineBreak);
    }
    if value.trim().is_empty() {
        return Err(TitleError::Blank);
    }
    if value.chars().nth(TITLE_MAX_CHARS).is_some() {
        return Err(TitleError::TooLong);
    }
    Ok(())
}

/// Editable text may be blank until the whole form is validated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChecklistItemDraft {
    pub text: String,
    pub checked: bool,
}

/// Unsaved form input. Description and checklist text may contain multiple lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskDraft {
    pub title: String,
    pub description: String,
    pub priority: Priority,
    pub checklist: Vec<ChecklistItemDraft>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskValidationError {
    Title(TitleError),
    /// Zero-based index in the unchanged draft's checklist.
    BlankChecklistItem {
        index: usize,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidTaskDraft {
    pub draft: TaskDraft,
    pub error: TaskValidationError,
}

/// Validated form contents, not a persisted task. No IDs or column are assigned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskContent(TaskDraft);

impl TaskDraft {
    /// Validates without normalizing, copying, or removing any input.
    /// Failure returns the entire draft so the form can resume editing.
    pub fn validate(self) -> Result<TaskContent, InvalidTaskDraft> {
        let error = validate_title(&self.title)
            .err()
            .map(TaskValidationError::Title)
            .or_else(|| {
                self.checklist
                    .iter()
                    .position(|item| item.text.trim().is_empty())
                    .map(|index| TaskValidationError::BlankChecklistItem { index })
            });
        match error {
            Some(error) => Err(InvalidTaskDraft { draft: self, error }),
            None => Ok(TaskContent(self)),
        }
    }
}

impl TaskContent {
    /// Read-only access preserves the validated contents' invariants.
    pub fn as_draft(&self) -> &TaskDraft {
        &self.0
    }

    /// Reopens the contents for editing; another validation is required afterward.
    pub fn into_draft(self) -> TaskDraft {
        self.0
    }
}

/// A positive, board-local ID assigned only by a successful store operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub(crate) i64);

impl TaskId {
    pub fn get(self) -> i64 {
        self.0
    }
}

/// A persisted task. Position is its index in `Board::column`, not its priority.
#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub(crate) id: TaskId,
    pub(crate) column: Column,
    pub(crate) content: TaskContent,
}

impl Task {
    pub fn id(&self) -> TaskId {
        self.id
    }

    pub fn column(&self) -> Column {
        self.column
    }

    pub fn content(&self) -> &TaskContent {
        &self.content
    }
}

/// An owned, validated snapshot in manual order. It never changes on save.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Board {
    pub(crate) columns: [Vec<Task>; 3],
}

impl Board {
    pub fn column(&self, column: Column) -> &[Task] {
        &self.columns[column.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::{ChecklistItemDraft, Priority, TaskDraft, TaskValidationError, Title, TitleError};

    #[test]
    fn rejects_empty_and_unicode_whitespace_only_titles() {
        for input in ["", " ", "\t", "\u{3000}", "\u{a0}\t \u{3000}"] {
            assert_eq!(Title::try_from(input.to_owned()), Err(TitleError::Blank));
        }
    }

    #[test]
    fn rejects_line_breaks_including_at_title_edges() {
        for input in [
            "作業\n詳細",
            "作業\r詳細",
            "作業\r\n詳細",
            "\n作業",
            "作業\r",
        ] {
            assert_eq!(
                Title::try_from(input.to_owned()),
                Err(TitleError::LineBreak)
            );
        }
    }

    #[test]
    fn preserves_valid_japanese_titles_and_surrounding_whitespace() {
        let input = "\u{3000} 日本語の作業 \t".to_owned();
        let title = Title::try_from(input).unwrap();
        assert_eq!(title.as_str(), "\u{3000} 日本語の作業 \t");
    }

    #[test]
    fn enforces_title_limit_in_chars_and_retains_overlong_input() {
        for input in [
            "a".repeat(39),
            "日".repeat(39),
            format!("{}e", "e\u{301}".repeat(19)),
        ] {
            assert_eq!(Title::try_from(input.clone()).unwrap().as_str(), input);
            let content = TaskDraft {
                title: input.clone(),
                ..TaskDraft::default()
            }
            .validate()
            .unwrap();
            assert_eq!(content.as_draft().title, input);

            let overlong = format!("{input}追");
            assert_eq!(Title::try_from(overlong.clone()), Err(TitleError::TooLong));
            let draft = TaskDraft {
                title: overlong,
                description: "保持する説明".to_owned(),
                ..TaskDraft::default()
            };
            let invalid = draft.clone().validate().unwrap_err();
            assert_eq!(
                invalid.error,
                TaskValidationError::Title(TitleError::TooLong)
            );
            assert_eq!(invalid.draft, draft);
        }
    }

    #[test]
    fn accepts_multiline_items_and_preserves_the_entire_form() {
        let draft = TaskDraft {
            title: "　作業 ".to_owned(),
            description: "\n説明\r\n詳細\n".to_owned(),
            priority: Priority::High,
            checklist: vec![
                ChecklistItemDraft {
                    text: "　確認\n補足\r\n続き　".to_owned(),
                    checked: true,
                },
                ChecklistItemDraft {
                    text: "未確認".to_owned(),
                    checked: false,
                },
            ],
        };
        let content = draft.clone().validate().unwrap();
        assert_eq!(content.as_draft(), &draft);
        assert_eq!(content.into_draft(), draft);
    }

    #[test]
    fn rejects_blank_items_without_losing_input_or_check_state() {
        for text in ["", " \t", "　\n\r\u{a0}"] {
            let draft = TaskDraft {
                title: "作業".to_owned(),
                description: "編集中の説明".to_owned(),
                priority: Priority::Low,
                checklist: vec![
                    ChecklistItemDraft {
                        text: "保持する項目".to_owned(),
                        checked: false,
                    },
                    ChecklistItemDraft {
                        text: text.to_owned(),
                        checked: true,
                    },
                ],
            };
            let failure = draft.clone().validate().unwrap_err();
            assert_eq!(
                failure.error,
                TaskValidationError::BlankChecklistItem { index: 1 }
            );
            assert_eq!(failure.draft, draft);
            let mut corrected = failure.draft;
            corrected.checklist[1].text = "修正\n補足".to_owned();
            let content = corrected.validate().unwrap();
            assert!(content.as_draft().checklist[1].checked);
            assert_eq!(content.as_draft().checklist[1].text, "修正\n補足");
        }
    }

    #[test]
    fn returns_the_form_when_title_validation_fails() {
        for (title, error) in [
            ("　", TitleError::Blank),
            ("作業\n詳細", TitleError::LineBreak),
        ] {
            let draft = TaskDraft {
                title: title.to_owned(),
                description: "消してはいけない説明".to_owned(),
                priority: Priority::Medium,
                checklist: vec![ChecklistItemDraft {
                    text: "確認済み".to_owned(),
                    checked: true,
                }],
            };
            let failure = draft.clone().validate().unwrap_err();
            assert_eq!(failure.error, TaskValidationError::Title(error));
            assert_eq!(failure.draft, draft);
        }
    }

    #[test]
    fn accepts_empty_description_and_checklist_and_revalidates_edits() {
        let draft = TaskDraft {
            title: "作業".to_owned(),
            description: String::new(),
            priority: Priority::Medium,
            checklist: Vec::new(),
        };
        let content = draft.clone().validate().unwrap();
        assert_eq!(content.as_draft(), &draft);
        let mut edited = content.into_draft();
        edited.title.clear();
        let failure = edited.validate().unwrap_err();
        assert_eq!(failure.error, TaskValidationError::Title(TitleError::Blank));
        assert_eq!(failure.draft.title, "");
    }
}
