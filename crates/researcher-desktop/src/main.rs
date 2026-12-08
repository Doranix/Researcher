mod design;
mod state;
mod views;

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iced::keyboard::{self, key::Named};
use iced::widget::canvas;
use iced::{window, Element, Size, Subscription, Task, Theme};
use researcher_core::bible::{parse_reference, VerseRange};
use researcher_core::topic::{SaveOptions, SaveOutcome};
use researcher_core::Vault;

use crate::design::fonts::{self, FONT_UI_REGULAR};
use crate::design::theme::ThemeMode;
use crate::state::{
    App, BibleNavStep, BibleViewState, EditorBlock, EditorState, MainTab, Message, ResearchPaneTab,
    TopicSubView, VersePickerState,
};

fn main() -> iced::Result {
    #[cfg(target_os = "linux")]
    let platform_specific = window::settings::PlatformSpecific {
        application_id: String::from("researcher"),
        ..Default::default()
    };
    #[cfg(not(target_os = "linux"))]
    let platform_specific = window::settings::PlatformSpecific::default();

    let mut builder = iced::application(App::boot, App::update, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .default_font(FONT_UI_REGULAR)
        .window(window::Settings {
            size: Size::new(1420.0, 880.0),
            min_size: Some(Size::new(920.0, 620.0)),
            position: window::Position::Centered,
            resizable: true,
            decorations: false,
            transparent: false,
            platform_specific,
            ..window::Settings::default()
        });

    for font_bytes in fonts::all_font_bytes() {
        builder = builder.font(font_bytes);
    }

    builder.run()
}

fn resolve_vault_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("RESEARCHER_VAULT") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let local_vault = cwd.join("vault");
    if local_vault.exists() || find_jwpub_in_dir(&cwd).is_some() {
        return local_vault;
    }
    dirs::data_local_dir()
        .map(|d| d.join("Researcher").join("vault"))
        .unwrap_or(local_vault)
}

fn find_jwpub_in_dir(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("jwpub") {
            return Some(path);
        }
    }
    None
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let detected_jwpub = find_jwpub_in_dir(&cwd);
        let vault_dir = resolve_vault_dir();

        let vault = Vault::open(&vault_dir).expect("Не вдалося відкрити локальне сховище vault");
        let translations = vault.translations().to_vec();
        let default_tr = vault.default_translation_id().unwrap_or("").to_string();

        // Start in Evening theme (ocean breeze + golden sunset, zero harsh white)
        let theme_mode = ThemeMode::Evening;
        let palette = theme_mode.palette();

        let mut app = Self {
            vault,
            theme_mode,
            palette,
            bg_cache: canvas::Cache::new(),
            main_tab: MainTab::Topics,
            show_sidebar: true,
            show_right_pane: true,
            right_pane_tab: ResearchPaneTab::BibleReader,
            menu_open: false,
            last_titlebar_click: None,
            search_query: String::new(),
            topic_hits: Vec::new(),
            total_topics: 0,
            active_topic: None,
            active_related: Vec::new(),
            active_revisions: Vec::new(),
            selected_revision_idx: None,
            topic_sub_view: TopicSubView::Reading,
            confirm_delete: false,
            editor: None,
            bible: BibleViewState {
                translation_id: default_tr,
                nav_step: BibleNavStep::ReadingChapter,
                book: 1,
                chapter: 1,
                chapter_count: 50,
                chapter_data: None,
                selected_verse: Some(1),
                ..Default::default()
            },
            translations,
            detected_jwpub,
            status_message: None,
        };

        app.refresh_topic_list();

        // SPEC "Миттєвий вихід": open a random topic immediately with 0 clicks
        if let Ok(Some(rand_topic)) = app.vault.random_topic(None) {
            let first_ref = rand_topic.referenced_ranges().into_iter().next();
            app.set_active_topic(Some(rand_topic));
            if let Some(range) = first_ref {
                app.load_bible_chapter(range.book, range.chapter, Some(range.start_verse));
            } else {
                app.load_bible_chapter(1, 1, Some(1));
            }
        } else {
            app.load_bible_chapter(1, 1, Some(1));
        }

        (app, Task::none())
    }

    fn title(&self) -> String {
        match &self.active_topic {
            Some(t) if self.main_tab == MainTab::Topics => format!("{} — Дослідник", t.title),
            _ => "Дослідник — База біблійних досліджень".to_string(),
        }
    }

    fn theme(&self) -> Theme {
        self.palette.to_iced_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| {
            if let keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            } = event
            {
                Some(Message::CloseOverlays)
            } else {
                None
            }
        })
    }

    fn view(&self) -> Element<'_, Message> {
        views::view_app(self)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Noop => {}

            // ==================== Frameless Window Chrome ====================
            Message::TitlebarPressed => {
                let now = Instant::now();
                let is_double = self
                    .last_titlebar_click
                    .is_some_and(|prev| now.duration_since(prev) < Duration::from_millis(360));
                if is_double {
                    self.last_titlebar_click = None;
                    return window::oldest().and_then(window::toggle_maximize);
                } else {
                    self.last_titlebar_click = Some(now);
                    return window::oldest().and_then(window::drag);
                }
            }
            Message::MinimizeWindow => {
                return window::oldest().and_then(|id| window::minimize(id, true));
            }
            Message::ToggleMaximize => {
                return window::oldest().and_then(window::toggle_maximize);
            }
            Message::DragResize(dir) => {
                return window::oldest().and_then(move |id| window::drag_resize(id, dir));
            }
            Message::CloseWindow => {
                return window::oldest().and_then(window::close);
            }

            // ==================== Layout, Menu & Themes ====================
            Message::ToggleMenu => {
                self.menu_open = !self.menu_open;
            }
            Message::CloseOverlays => {
                self.menu_open = false;
                self.confirm_delete = false;
                if let Some(ed) = &mut self.editor {
                    ed.verse_picker.open = false;
                }
            }
            Message::ToggleTheme => {
                let next = self.theme_mode.toggle();
                self.apply_theme(next);
            }
            Message::SetThemeMode(mode) => {
                self.apply_theme(mode);
                self.menu_open = false;
            }
            Message::SwitchMainTab(tab) => {
                self.main_tab = tab;
                self.menu_open = false;
                self.confirm_delete = false;
                if tab == MainTab::Bible {
                    self.show_right_pane = true;
                    self.refresh_chapter_topic_links();
                }
            }
            Message::ToggleSidebar => {
                self.show_sidebar = !self.show_sidebar;
            }
            Message::ToggleRightPane => {
                self.show_right_pane = !self.show_right_pane;
            }
            Message::SetRightPaneTab(tab) => {
                self.right_pane_tab = tab;
            }
            Message::ClearStatus => {
                self.status_message = None;
            }
            Message::RebuildIndex => {
                self.menu_open = false;
                match self.vault.rebuild_index() {
                    Ok(()) => {
                        self.translations = self.vault.translations().to_vec();
                        self.refresh_topic_list();
                        self.refresh_chapter_topic_links();
                        self.status_message =
                            Some("Локальний FTS5 індекс успішно перебудовано з файлів.".to_string());
                    }
                    Err(e) => {
                        self.status_message = Some(format!("Помилка перебудови індексу: {e}"));
                    }
                }
            }

            // ==================== Search & Topic Selection ====================
            Message::SidebarSearchChanged(q) => {
                self.search_query = q;
                self.refresh_topic_list();
            }
            Message::SelectTopic(id) => {
                if let Ok(Some(topic)) = self.vault.get_topic(id) {
                    self.set_active_topic(Some(topic));
                    self.main_tab = MainTab::Topics;
                    self.topic_sub_view = TopicSubView::Reading;
                    self.editor = None;
                    self.confirm_delete = false;
                    self.menu_open = false;
                }
            }
            Message::OpenRandomTopic => {
                self.menu_open = false;
                let cur_id = self.active_topic.as_ref().map(|t| t.id);
                match self.vault.random_topic(cur_id) {
                    Ok(Some(topic)) => {
                        self.set_active_topic(Some(topic));
                        self.main_tab = MainTab::Topics;
                        self.topic_sub_view = TopicSubView::Reading;
                        self.editor = None;
                        self.confirm_delete = false;
                    }
                    Ok(None) => {
                        self.status_message =
                            Some("У базі ще немає тем. Натисніть «Розкрити тему»!".to_string());
                    }
                    Err(e) => {
                        self.status_message = Some(format!("Помилка вибору випадкової теми: {e}"));
                    }
                }
            }
            Message::StartNewTopic => {
                self.editor = Some(EditorState::new_blank(None));
                self.main_tab = MainTab::Topics;
                self.topic_sub_view = TopicSubView::Editing;
                self.confirm_delete = false;
                self.menu_open = false;
            }
            Message::StartNewTopicWithVerse(range) => {
                let tr = (!self.bible.translation_id.is_empty())
                    .then(|| self.bible.translation_id.clone());
                let quote = tr
                    .as_deref()
                    .and_then(|t| self.vault.format_verse_quote(t, range).ok())
                    .unwrap_or_default();
                self.editor = Some(EditorState::new_blank(Some((range, tr, quote))));
                self.main_tab = MainTab::Topics;
                self.topic_sub_view = TopicSubView::Editing;
                self.confirm_delete = false;
                self.menu_open = false;
            }

            // ==================== Topic Reading & Evolution ====================
            Message::StartEditingTopic => {
                if let Some(topic) = &self.active_topic {
                    self.editor = Some(EditorState::from_existing(topic));
                    self.topic_sub_view = TopicSubView::Editing;
                    self.confirm_delete = false;
                }
            }
            Message::OpenEvolutionTab => {
                if let Some(topic) = &self.active_topic {
                    self.active_revisions =
                        self.vault.list_revisions(topic.id).unwrap_or_default();
                    self.selected_revision_idx = if self.active_revisions.is_empty() {
                        None
                    } else {
                        Some(0)
                    };
                    self.topic_sub_view = TopicSubView::Evolution;
                }
            }
            Message::CloseEvolutionTab => {
                self.topic_sub_view = TopicSubView::Reading;
            }
            Message::SelectRevision(idx) => {
                if idx < self.active_revisions.len() {
                    self.selected_revision_idx = Some(idx);
                }
            }
            Message::RestoreRevision(fname) => {
                if let Some(id) = self.active_topic.as_ref().map(|t| t.id) {
                    match self.vault.restore_revision(id, &fname) {
                        Ok(restored) => {
                            self.set_active_topic(Some(restored));
                            self.refresh_topic_list();
                            self.refresh_chapter_topic_links();
                            self.topic_sub_view = TopicSubView::Reading;
                            self.status_message = Some(
                                "Версію відновлено! Попередній стан збережено в Еволюції."
                                    .to_string(),
                            );
                        }
                        Err(e) => {
                            self.status_message = Some(format!("Помилка відновлення: {e}"));
                        }
                    }
                }
            }
            Message::RequestDeleteTopic => {
                self.confirm_delete = true;
            }
            Message::CancelDeleteTopic => {
                self.confirm_delete = false;
            }
            Message::ConfirmDeleteTopic => {
                if let Some(id) = self.active_topic.as_ref().map(|t| t.id) {
                    if let Err(e) = self.vault.delete_topic(id) {
                        self.status_message = Some(format!("Помилка видалення: {e}"));
                    } else {
                        self.confirm_delete = false;
                        self.refresh_topic_list();
                        self.refresh_chapter_topic_links();
                        let next = self.vault.random_topic(None).ok().flatten();
                        self.set_active_topic(next);
                        self.status_message = Some("Тему видалено.".to_string());
                    }
                }
            }

            // ==================== Block Editor ("Анти-блокнот") ====================
            Message::EditorTitleChanged(title) => {
                if let Some(ed) = &mut self.editor {
                    ed.title = title;
                }
            }
            Message::EditorAddHeading => {
                if let Some(ed) = &mut self.editor {
                    ed.blocks.push(EditorBlock::Heading {
                        level: 2,
                        text: String::new(),
                    });
                }
            }
            Message::EditorAddParagraph => {
                if let Some(ed) = &mut self.editor {
                    ed.blocks.push(EditorBlock::Paragraph {
                        content: iced::widget::text_editor::Content::new(),
                    });
                }
            }
            Message::EditorOpenVersePicker(replace_idx) => {
                if let Some(ed) = &mut self.editor {
                    ed.verse_picker = VersePickerState {
                        open: true,
                        replace_block_idx: replace_idx,
                        ..Default::default()
                    };
                }
            }
            Message::EditorCloseVersePicker => {
                if let Some(ed) = &mut self.editor {
                    ed.verse_picker.open = false;
                }
            }
            Message::EditorVerseQueryChanged(q) => {
                let tr = self.bible.translation_id.clone();
                let parsed = parse_reference(&q);
                let preview = match (parsed, tr.is_empty()) {
                    (Some(range), false) => self
                        .vault
                        .format_verse_quote(&tr, range)
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                let hits = if !tr.is_empty() && q.trim().chars().count() >= 2 {
                    self.vault.search_verses(&tr, &q, 8).unwrap_or_default()
                } else {
                    Vec::new()
                };

                if let Some(ed) = &mut self.editor {
                    ed.verse_picker.query = q;
                    ed.verse_picker.parsed_range = parsed;
                    ed.verse_picker.parsed_preview = preview;
                    ed.verse_picker.search_hits = hits;
                }
            }
            Message::EditorInsertParsedVerse => {
                let target = self.editor.as_ref().and_then(|ed| {
                    ed.verse_picker.parsed_range.map(|r| {
                        (
                            r,
                            ed.verse_picker.parsed_preview.clone(),
                            ed.verse_picker.replace_block_idx,
                        )
                    })
                });
                if let Some((range, preview, replace_idx)) = target {
                    let tr = (!self.bible.translation_id.is_empty())
                        .then(|| self.bible.translation_id.clone());
                    self.insert_or_replace_verse_block(range, tr, preview, replace_idx);
                }
            }
            Message::EditorInsertVerseHit(vref) => {
                let range = VerseRange::single(vref.book, vref.chapter, vref.verse);
                let replace_idx = self
                    .editor
                    .as_ref()
                    .and_then(|ed| ed.verse_picker.replace_block_idx);
                let tr = (!self.bible.translation_id.is_empty())
                    .then(|| self.bible.translation_id.clone());
                let quote = tr
                    .as_deref()
                    .and_then(|t| self.vault.format_verse_quote(t, range).ok())
                    .unwrap_or_default();
                self.insert_or_replace_verse_block(range, tr, quote, replace_idx);
            }
            Message::InsertCurrentVerseIntoEditor(range) => {
                let tr = (!self.bible.translation_id.is_empty())
                    .then(|| self.bible.translation_id.clone());
                let quote = tr
                    .as_deref()
                    .and_then(|t| self.vault.format_verse_quote(t, range).ok())
                    .unwrap_or_default();
                self.insert_or_replace_verse_block(range, tr, quote, None);
                self.status_message = Some(format!("Додано вірш {} у тему.", range.short_label_uk()));
            }
            Message::EditorPickImageFile => {
                if let Some(topic_id) = self.editor.as_ref().map(|e| e.topic_id) {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_title("Оберіть зображення для теми")
                        .add_filter("Зображення", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        match self.vault.import_asset_file(topic_id, &path) {
                            Ok(rel_path) => {
                                if let Some(ed) = &mut self.editor {
                                    ed.blocks.push(EditorBlock::Image {
                                        asset_path: rel_path,
                                        caption: String::new(),
                                    });
                                }
                            }
                            Err(e) => {
                                self.status_message =
                                    Some(format!("Не вдалося скопіювати зображення: {e}"));
                            }
                        }
                    }
                }
            }
            Message::EditorPasteImageClipboard => {
                if let Some(topic_id) = self.editor.as_ref().map(|e| e.topic_id) {
                    match paste_clipboard_image_png() {
                        Ok(png_bytes) => {
                            match self.vault.save_asset_bytes(topic_id, "png", &png_bytes) {
                                Ok(rel_path) => {
                                    if let Some(ed) = &mut self.editor {
                                        ed.blocks.push(EditorBlock::Image {
                                            asset_path: rel_path,
                                            caption: String::new(),
                                        });
                                    }
                                    self.status_message =
                                        Some("Зображення вставлено з буфера обміну.".to_string());
                                }
                                Err(e) => {
                                    self.status_message =
                                        Some(format!("Помилка збереження зображення: {e}"));
                                }
                            }
                        }
                        Err(msg) => {
                            self.status_message = Some(msg);
                        }
                    }
                }
            }
            Message::EditorHeadingTextChanged(idx, txt) => {
                if let Some(ed) = &mut self.editor {
                    if let Some(EditorBlock::Heading { text, .. }) = ed.blocks.get_mut(idx) {
                        *text = txt;
                    }
                }
            }
            Message::EditorHeadingLevelChanged(idx, lvl) => {
                if let Some(ed) = &mut self.editor {
                    if let Some(EditorBlock::Heading { level, .. }) = ed.blocks.get_mut(idx) {
                        *level = lvl.clamp(1, 3);
                    }
                }
            }
            Message::EditorParagraphAction(idx, action) => {
                if let Some(ed) = &mut self.editor {
                    if let Some(EditorBlock::Paragraph { content }) = ed.blocks.get_mut(idx) {
                        content.perform(action);
                    }
                }
            }
            Message::EditorVerseNoteChanged(idx, txt) => {
                if let Some(ed) = &mut self.editor {
                    if let Some(EditorBlock::VerseCard { note, .. }) = ed.blocks.get_mut(idx) {
                        *note = txt;
                    }
                }
            }
            Message::EditorImageCaptionChanged(idx, txt) => {
                if let Some(ed) = &mut self.editor {
                    if let Some(EditorBlock::Image { caption, .. }) = ed.blocks.get_mut(idx) {
                        *caption = txt;
                    }
                }
            }
            Message::EditorMoveBlockUp(idx) => {
                if let Some(ed) = &mut self.editor {
                    if idx > 0 && idx < ed.blocks.len() {
                        ed.blocks.swap(idx, idx - 1);
                    }
                }
            }
            Message::EditorMoveBlockDown(idx) => {
                if let Some(ed) = &mut self.editor {
                    if idx + 1 < ed.blocks.len() {
                        ed.blocks.swap(idx, idx + 1);
                    }
                }
            }
            Message::EditorRemoveBlock(idx) => {
                if let Some(ed) = &mut self.editor {
                    if idx < ed.blocks.len() {
                        ed.blocks.remove(idx);
                    }
                }
            }
            Message::EditorToggleMinorEdit(val) => {
                if let Some(ed) = &mut self.editor {
                    ed.minor_edit = val;
                }
            }
            Message::EditorRevisionNoteChanged(txt) => {
                if let Some(ed) = &mut self.editor {
                    ed.revision_note = txt;
                }
            }
            Message::EditorSave => {
                if let Some(ed) = &self.editor {
                    if ed.title.trim().is_empty() {
                        self.status_message =
                            Some("Введіть назву теми перед збереженням.".to_string());
                        return Task::none();
                    }
                    let mut topic = ed.build_topic();
                    let opts = SaveOptions {
                        minor_edit: ed.minor_edit,
                        revision_note: ed.revision_note.clone(),
                    };
                    match self.vault.save_topic(&mut topic, opts) {
                        Ok(outcome) => {
                            self.set_active_topic(Some(topic));
                            self.editor = None;
                            self.topic_sub_view = TopicSubView::Reading;
                            self.refresh_topic_list();
                            self.refresh_chapter_topic_links();
                            self.status_message = Some(match outcome {
                                SaveOutcome::Created => "Нову тему збережено у Markdown!".to_string(),
                                SaveOutcome::UpdatedWithSnapshot => {
                                    "Тему оновлено — попередній погляд збережено в Еволюції."
                                        .to_string()
                                }
                                SaveOutcome::UpdatedWithoutSnapshot => {
                                    "Тему оновлено (без нового запису в Еволюції).".to_string()
                                }
                            });
                        }
                        Err(e) => {
                            self.status_message = Some(format!("Помилка збереження: {e}"));
                        }
                    }
                }
            }
            Message::EditorCancel => {
                self.editor = None;
                self.topic_sub_view = TopicSubView::Reading;
            }

            // ==================== Bible Navigation & Research ====================
            Message::BibleShowBooksGrid => {
                self.bible.search_query.clear();
                self.bible.search_hits.clear();
                self.bible.nav_step = BibleNavStep::BooksGrid;
            }
            Message::BibleSelectBook(book_num) => {
                self.bible.book = book_num;
                self.bible.chapter_count = self
                    .vault
                    .chapter_count(&self.bible.translation_id, book_num)
                    .unwrap_or(1);
                if self.bible.chapter_count == 1 {
                    self.load_bible_chapter(book_num, 1, Some(1));
                } else {
                    self.bible.nav_step = BibleNavStep::ChaptersGrid;
                }
            }
            Message::BibleShowChaptersGrid => {
                self.bible.search_query.clear();
                self.bible.search_hits.clear();
                self.bible.chapter_count = self
                    .vault
                    .chapter_count(&self.bible.translation_id, self.bible.book)
                    .unwrap_or(1);
                self.bible.nav_step = BibleNavStep::ChaptersGrid;
            }
            Message::BibleSelectChapter(ch) => {
                self.load_bible_chapter(self.bible.book, ch, Some(1));
            }
            Message::BiblePrevChapter => {
                if self.bible.chapter > 1 {
                    self.load_bible_chapter(self.bible.book, self.bible.chapter - 1, Some(1));
                } else if self.bible.book > 1 {
                    let prev_book = self.bible.book - 1;
                    let last_ch = self
                        .vault
                        .chapter_count(&self.bible.translation_id, prev_book)
                        .unwrap_or(1);
                    self.load_bible_chapter(prev_book, last_ch, Some(1));
                }
            }
            Message::BibleNextChapter => {
                if self.bible.chapter < self.bible.chapter_count {
                    self.load_bible_chapter(self.bible.book, self.bible.chapter + 1, Some(1));
                } else if self.bible.book < 66 {
                    self.load_bible_chapter(self.bible.book + 1, 1, Some(1));
                }
            }
            Message::BibleSelectVerse(v) => {
                self.bible.selected_verse = Some(v);
                self.refresh_other_translation_quotes();
                if self.main_tab == MainTab::Topics && !self.show_right_pane {
                    self.show_right_pane = true;
                }
            }
            Message::BibleJumpToRange(range) => {
                self.bible.search_query.clear();
                self.bible.search_hits.clear();
                self.load_bible_chapter(range.book, range.chapter, Some(range.start_verse));
                self.show_right_pane = true;
                if self.main_tab == MainTab::Topics {
                    self.right_pane_tab = ResearchPaneTab::BibleReader;
                }
            }
            Message::BibleSearchChanged(q) => {
                self.bible.search_query = q.clone();
                if q.trim().is_empty() || self.bible.translation_id.is_empty() {
                    self.bible.search_hits.clear();
                } else {
                    self.bible.search_hits = self
                        .vault
                        .search_verses(&self.bible.translation_id, &q, 40)
                        .unwrap_or_default();
                }
            }
            Message::BibleSelectTranslation(tr_id) => {
                self.bible.translation_id = tr_id;
                let (b, c, v) = (self.bible.book, self.bible.chapter, self.bible.selected_verse);
                self.load_bible_chapter(b, c, v);
            }
            Message::BibleToggleOutline => {
                self.bible.show_outline = !self.bible.show_outline;
            }

            // ==================== JWPUB Importer ====================
            Message::ImportJwpubDialog => {
                self.menu_open = false;
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Оберіть файл Біблії (.jwpub)")
                    .add_filter("JW Library Publication", &["jwpub"])
                    .pick_file()
                {
                    self.run_jwpub_import(&path);
                }
            }
            Message::ImportDetectedJwpub => {
                self.menu_open = false;
                if let Some(path) = self.detected_jwpub.clone() {
                    self.run_jwpub_import(&path);
                }
            }
        }

        Task::none()
    }

    fn apply_theme(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.palette = mode.palette();
        self.bg_cache.clear();
    }

    fn insert_or_replace_verse_block(
        &mut self,
        range: VerseRange,
        translation_id: Option<String>,
        cached_text: String,
        replace_idx: Option<usize>,
    ) {
        let Some(ed) = &mut self.editor else {
            return;
        };
        let new_block = EditorBlock::VerseCard {
            range,
            translation_id,
            cached_text,
            note: String::new(),
        };
        match replace_idx {
            Some(idx) if idx < ed.blocks.len() => {
                ed.blocks[idx] = new_block;
            }
            _ => {
                ed.blocks.push(new_block);
            }
        }
        ed.verse_picker = VersePickerState::default();
    }

    fn run_jwpub_import(&mut self, jwpub_path: &Path) {
        let vault_root = self.vault.root_dir().to_path_buf();
        match bible_importer::import_jwpub_to_vault(jwpub_path, &vault_root) {
            Ok(stats) => {
                if let Err(e) = self.vault.reload_translations_and_sync_index() {
                    self.status_message = Some(format!("Імпортовано, але помилка індексації: {e}"));
                    return;
                }
                self.translations = self.vault.translations().to_vec();
                self.bible.translation_id = stats.translation_id.clone();
                self.load_bible_chapter(1, 1, Some(1));
                self.status_message = Some(format!(
                    "Імпортовано «{}»: {} книг, {} віршів, {} приміток!",
                    stats.translation_name, stats.books, stats.verses, stats.study_notes
                ));
            }
            Err(e) => {
                self.status_message = Some(format!("Помилка імпорту .jwpub: {e}"));
            }
        }
    }

    fn set_active_topic(&mut self, topic: Option<researcher_core::topic::Topic>) {
        if let Some(t) = &topic {
            self.active_related = self.vault.related_topics(t.id).unwrap_or_default();
            self.active_revisions = self.vault.list_revisions(t.id).unwrap_or_default();
        } else {
            self.active_related.clear();
            self.active_revisions.clear();
        }
        self.active_topic = topic;
        self.selected_revision_idx = None;
    }

    fn refresh_topic_list(&mut self) {
        self.total_topics = self.vault.list_topics().map(|v| v.len()).unwrap_or(0);
        self.topic_hits = self
            .vault
            .search_topics(&self.search_query, 200)
            .unwrap_or_default();
    }

    fn load_bible_chapter(&mut self, book: u8, chapter: u16, select_verse: Option<u16>) {
        if self.bible.translation_id.is_empty() {
            return;
        }
        self.bible.book = book;
        self.bible.chapter = chapter;
        self.bible.chapter_count = self
            .vault
            .chapter_count(&self.bible.translation_id, book)
            .unwrap_or(1);
        self.bible.chapter_data = self
            .vault
            .get_chapter(&self.bible.translation_id, book, chapter)
            .ok();
        self.bible.selected_verse = select_verse.or(Some(1));
        self.bible.nav_step = BibleNavStep::ReadingChapter;
        self.refresh_chapter_topic_links();
        self.refresh_other_translation_quotes();
    }

    fn refresh_chapter_topic_links(&mut self) {
        self.bible.chapter_topic_links = self
            .vault
            .topics_for_chapter(self.bible.book, self.bible.chapter)
            .unwrap_or_default();
    }

    fn refresh_other_translation_quotes(&mut self) {
        self.bible.other_translations_quotes.clear();
        if self.translations.len() <= 1 {
            return;
        }
        let Some(v) = self.bible.selected_verse else {
            return;
        };
        let range = VerseRange::single(self.bible.book, self.bible.chapter, v);
        let others: Vec<(String, String)> = self
            .translations
            .iter()
            .filter(|t| t.id != self.bible.translation_id)
            .map(|t| (t.id.clone(), t.short_name.clone()))
            .collect();

        for (tr_id, tr_name) in others {
            if let Ok(quote) = self.vault.format_verse_quote(&tr_id, range) {
                if !quote.is_empty() {
                    self.bible.other_translations_quotes.push((tr_name, quote));
                }
            }
        }
    }
}

fn paste_clipboard_image_png() -> Result<Vec<u8>, String> {
    let mut clipboard = arboard::Clipboard::new()
        .map_err(|e| format!("Не вдалося відкрити буфер обміну: {e}"))?;
    let img_data = clipboard
        .get_image()
        .map_err(|_| "У буфері обміну немає зображення.".to_string())?;

    let rgba = image::RgbaImage::from_raw(
        img_data.width as u32,
        img_data.height as u32,
        img_data.bytes.into_owned(),
    )
    .ok_or_else(|| "Некоректний формат зображення в буфері.".to_string())?;

    let mut buf = Cursor::new(Vec::new());
    rgba.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("Помилка кодування PNG: {e}"))?;
    Ok(buf.into_inner())
}
