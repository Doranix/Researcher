use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

use iced::widget::{canvas, text_editor};
use iced::window;
use researcher_core::bible::{
    ChapterData, TranslationManifest, VerseRange, VerseRef, VerseSearchHit,
};
use researcher_core::topic::{
    Block, RelatedTopic, Topic, TopicRevision, TopicSearchHit, TopicSummary,
};
use researcher_core::Vault;
use uuid::Uuid;

use crate::design::theme::{ThemeMode, ThemePalette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Topics,
    Bible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopicSubView {
    Reading,
    Editing,
    Evolution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BibleNavStep {
    BooksGrid,
    ChaptersGrid,
    ReadingChapter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResearchPaneTab {
    StudyAndLinks,
    BibleReader,
}

pub enum EditorBlock {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        content: text_editor::Content,
    },
    VerseCard {
        range: VerseRange,
        translation_id: Option<String>,
        cached_text: String,
        note: String,
    },
    Image {
        asset_path: String,
        caption: String,
    },
}

impl EditorBlock {
    pub fn from_block(block: &Block) -> Self {
        match block {
            Block::Heading { level, text } => Self::Heading {
                level: *level,
                text: text.clone(),
            },
            Block::Paragraph { text } => Self::Paragraph {
                content: text_editor::Content::with_text(text),
            },
            Block::VerseCard {
                range,
                translation_id,
                cached_text,
                note,
            } => Self::VerseCard {
                range: *range,
                translation_id: translation_id.clone(),
                cached_text: cached_text.clone(),
                note: note.clone(),
            },
            Block::Image {
                asset_path,
                caption,
            } => Self::Image {
                asset_path: asset_path.clone(),
                caption: caption.clone(),
            },
        }
    }

    pub fn to_block(&self) -> Block {
        match self {
            Self::Heading { level, text } => Block::Heading {
                level: *level,
                text: text.clone(),
            },
            Self::Paragraph { content } => Block::Paragraph {
                text: content.text(),
            },
            Self::VerseCard {
                range,
                translation_id,
                cached_text,
                note,
            } => Block::VerseCard {
                range: *range,
                translation_id: translation_id.clone(),
                cached_text: cached_text.clone(),
                note: note.clone(),
            },
            Self::Image {
                asset_path,
                caption,
            } => Block::Image {
                asset_path: asset_path.clone(),
                caption: caption.clone(),
            },
        }
    }
}

pub struct VersePickerState {
    pub open: bool,
    pub query: String,
    pub parsed_range: Option<VerseRange>,
    pub parsed_preview: String,
    pub search_hits: Vec<VerseSearchHit>,
    pub replace_block_idx: Option<usize>,
}

impl Default for VersePickerState {
    fn default() -> Self {
        Self {
            open: false,
            query: String::new(),
            parsed_range: None,
            parsed_preview: String::new(),
            search_hits: Vec::new(),
            replace_block_idx: None,
        }
    }
}

pub struct EditorState {
    pub topic_id: Uuid,
    pub is_new: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub title: String,
    pub blocks: Vec<EditorBlock>,
    pub minor_edit: bool,
    pub revision_note: String,
    pub verse_picker: VersePickerState,
}

impl EditorState {
    pub fn from_existing(topic: &Topic) -> Self {
        let mut blocks: Vec<EditorBlock> =
            topic.blocks.iter().map(EditorBlock::from_block).collect();
        if blocks.is_empty() {
            blocks.push(EditorBlock::Paragraph {
                content: text_editor::Content::new(),
            });
        }
        Self {
            topic_id: topic.id,
            is_new: false,
            created_at: topic.created_at,
            title: topic.title.clone(),
            blocks,
            minor_edit: false,
            revision_note: String::new(),
            verse_picker: VersePickerState::default(),
        }
    }

    pub fn new_blank(initial_verse: Option<(VerseRange, Option<String>, String)>) -> Self {
        let topic = Topic::new("");
        let mut blocks = Vec::new();
        if let Some((range, tr, text)) = initial_verse {
            blocks.push(EditorBlock::VerseCard {
                range,
                translation_id: tr,
                cached_text: text,
                note: String::new(),
            });
        }
        blocks.push(EditorBlock::Paragraph {
            content: text_editor::Content::new(),
        });
        Self {
            topic_id: topic.id,
            is_new: true,
            created_at: topic.created_at,
            title: String::new(),
            blocks,
            minor_edit: false,
            revision_note: String::new(),
            verse_picker: VersePickerState::default(),
        }
    }

    pub fn build_topic(&self) -> Topic {
        let blocks = self
            .blocks
            .iter()
            .map(EditorBlock::to_block)
            .filter(|b| match b {
                Block::Paragraph { text } => !text.trim().is_empty(),
                Block::Heading { text, .. } => !text.trim().is_empty(),
                _ => true,
            })
            .collect();
        Topic {
            id: self.topic_id,
            title: self.title.trim().to_string(),
            created_at: self.created_at,
            updated_at: chrono::Utc::now(),
            blocks,
        }
    }
}

pub struct BibleViewState {
    pub translation_id: String,
    pub nav_step: BibleNavStep,
    pub book: u8,
    pub chapter: u16,
    pub chapter_count: u16,
    pub chapter_data: Option<ChapterData>,
    pub selected_verse: Option<u16>,
    pub chapter_topic_links: HashMap<u16, Vec<TopicSummary>>,
    pub other_translations_quotes: Vec<(String, String)>,
    pub search_query: String,
    pub search_hits: Vec<VerseSearchHit>,
    pub show_outline: bool,
}

impl Default for BibleViewState {
    fn default() -> Self {
        Self {
            translation_id: String::new(),
            nav_step: BibleNavStep::BooksGrid,
            book: 1,
            chapter: 1,
            chapter_count: 50,
            chapter_data: None,
            selected_verse: Some(1),
            chapter_topic_links: HashMap::new(),
            other_translations_quotes: Vec::new(),
            search_query: String::new(),
            search_hits: Vec::new(),
            show_outline: true,
        }
    }
}

pub struct App {
    pub vault: Vault,
    pub theme_mode: ThemeMode,
    pub palette: ThemePalette,
    pub bg_cache: canvas::Cache,
    pub main_tab: MainTab,
    pub show_sidebar: bool,
    pub show_right_pane: bool,
    pub right_pane_tab: ResearchPaneTab,
    pub menu_open: bool,
    pub last_titlebar_click: Option<Instant>,

    // Sidebar / Topics state
    pub search_query: String,
    pub topic_hits: Vec<TopicSearchHit>,
    pub total_topics: usize,
    pub active_topic: Option<Topic>,
    pub active_related: Vec<RelatedTopic>,
    pub active_revisions: Vec<TopicRevision>,
    pub selected_revision_idx: Option<usize>,
    pub topic_sub_view: TopicSubView,
    pub confirm_delete: bool,

    // Block editor
    pub editor: Option<EditorState>,

    // Bible engine UI
    pub bible: BibleViewState,
    pub translations: Vec<TranslationManifest>,
    pub detected_jwpub: Option<PathBuf>,

    // Floating toast notification
    pub status_message: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Noop,

    // Frameless window shell
    TitlebarPressed,
    MinimizeWindow,
    ToggleMaximize,
    DragResize(window::Direction),
    CloseWindow,

    // Global layout, menu & theme
    ToggleMenu,
    CloseOverlays,
    ToggleTheme,
    SetThemeMode(ThemeMode),
    SwitchMainTab(MainTab),
    ToggleSidebar,
    ToggleRightPane,
    SetRightPaneTab(ResearchPaneTab),
    ClearStatus,
    RebuildIndex,

    // Search & Navigation
    SidebarSearchChanged(String),
    SelectTopic(Uuid),
    OpenRandomTopic,
    StartNewTopic,
    StartNewTopicWithVerse(VerseRange),

    // Topic reading / Evolution
    StartEditingTopic,
    OpenEvolutionTab,
    CloseEvolutionTab,
    SelectRevision(usize),
    RestoreRevision(String),
    RequestDeleteTopic,
    CancelDeleteTopic,
    ConfirmDeleteTopic,

    // Block Editor
    EditorTitleChanged(String),
    EditorAddHeading,
    EditorAddParagraph,
    EditorOpenVersePicker(Option<usize>),
    EditorCloseVersePicker,
    EditorVerseQueryChanged(String),
    EditorInsertParsedVerse,
    EditorInsertVerseHit(VerseRef),
    EditorPickImageFile,
    EditorPasteImageClipboard,
    EditorHeadingTextChanged(usize, String),
    EditorHeadingLevelChanged(usize, u8),
    EditorParagraphAction(usize, text_editor::Action),
    EditorVerseNoteChanged(usize, String),
    EditorImageCaptionChanged(usize, String),
    EditorMoveBlockUp(usize),
    EditorMoveBlockDown(usize),
    EditorRemoveBlock(usize),
    EditorToggleMinorEdit(bool),
    EditorRevisionNoteChanged(String),
    EditorSave,
    EditorCancel,

    // Bible navigation & research
    BibleShowBooksGrid,
    BibleSelectBook(u8),
    BibleShowChaptersGrid,
    BibleSelectChapter(u16),
    BiblePrevChapter,
    BibleNextChapter,
    BibleSelectVerse(u16),
    BibleJumpToRange(VerseRange),
    BibleSearchChanged(String),
    BibleSelectTranslation(String),
    BibleToggleOutline,
    InsertCurrentVerseIntoEditor(VerseRange),

    // Importer
    ImportJwpubDialog,
    ImportDetectedJwpub,
}
