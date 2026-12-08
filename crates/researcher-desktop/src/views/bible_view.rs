use iced::widget::{button, column, container, pick_list, row, text, Space};
use iced::{Alignment, Element, Length};
use researcher_core::bible::{
    book_meta, parse_reference_or_chapter, BookGroup, VerseRange, VerseRef, BOOKS,
};

use crate::design::fonts::{
    FONT_SERIF_ITALIC, FONT_SERIF_REGULAR, FONT_SERIF_SEMIBOLD, FONT_UI_REGULAR, FONT_UI_SEMIBOLD,
};
use crate::design::icons;
use crate::design::reticle::reticle;
use crate::design::theme::ThemePalette;
use crate::design::ui_kit as ui;
use crate::state::{App, BibleNavStep, Message, TopicSubView};

pub fn view_bible_reader<'a>(
    app: &'a App,
    pal: &ThemePalette,
    compact: bool,
) -> Element<'a, Message> {
    if app.translations.is_empty() {
        return view_no_bible_placeholder(app, pal);
    }

    let current_book = book_meta(app.bible.book);
    let book_title = current_book.map(|b| b.name).unwrap_or("Біблія");
    let tr_ids: Vec<String> = app.translations.iter().map(|t| t.id.clone()).collect();

    let mut nav_row = row![
        reticle(
            ui::secondary_btn(
                pal,
                text("Книги").size(12.5).font(FONT_UI_SEMIBOLD),
                [5, 10],
                app.bible.nav_step == BibleNavStep::BooksGrid,
                Message::BibleShowBooksGrid,
            ),
            pal.accent_solid,
        ),
        reticle(
            ui::secondary_btn(
                pal,
                text(format!("{book_title} {}", app.bible.chapter))
                    .size(12.5)
                    .font(FONT_UI_SEMIBOLD),
                [5, 10],
                app.bible.nav_step == BibleNavStep::ChaptersGrid,
                Message::BibleShowChaptersGrid,
            ),
            pal.accent_solid,
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if app.bible.nav_step == BibleNavStep::ReadingChapter {
        nav_row = nav_row
            .push(ui::ghost_btn(
                pal,
                icons::icon(icons::CHEVRON_LEFT, 15.0, pal.txt_secondary),
                [5, 7],
                false,
                Message::BiblePrevChapter,
            ))
            .push(ui::ghost_btn(
                pal,
                icons::icon(icons::CHEVRON_RIGHT, 15.0, pal.txt_secondary),
                [5, 7],
                false,
                Message::BibleNextChapter,
            ));
    }

    nav_row = nav_row.push(Space::new().width(Length::Fill));

    if tr_ids.len() > 1 {
        let p_pl = pal.clone();
        let p_mn = pal.clone();
        let picker = pick_list(
            tr_ids,
            Some(app.bible.translation_id.clone()),
            Message::BibleSelectTranslation,
        )
        .font(FONT_UI_REGULAR)
        .text_size(12)
        .padding([5, 8])
        .style(move |_t, s| p_pl.pick_list_style(s))
        .menu_style(move |_t| p_mn.menu_style());
        nav_row = nav_row.push(picker);
    } else if let Some(tr) = app.translations.first() {
        nav_row = nav_row.push(
            text(&tr.short_name)
                .size(11.5)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
        );
    }

    let search_bar = row![
        icons::icon(icons::SEARCH, 14.0, pal.txt_muted),
        ui::input(
            pal,
            "Адреса (Ів 3:16, Бт 1:1-3) або фраза з Біблії...",
            &app.bible.search_query,
            FONT_UI_REGULAR,
            13.0,
            [7, 10],
            Message::BibleSearchChanged,
        )
        .width(Length::Fill),
    ]
    .spacing(7)
    .align_y(Alignment::Center);

    let mut top = column![nav_row, search_bar].spacing(8);

    if !app.bible.search_query.trim().is_empty() {
        if let Some(parsed) = parse_reference_or_chapter(&app.bible.search_query) {
            top = top.push(ui::primary_btn(
                pal,
                row![
                    icons::icon(icons::ARROW_OUT, 13.0, pal.txt_inverse),
                    text(format!("Перейти до {}", parsed.full_label_uk()))
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_inverse),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [6, 12],
                Message::BibleJumpToRange(parsed),
            ));
        }
    }

    let body: Element<'a, Message> = if !app.bible.search_query.trim().is_empty() {
        view_bible_search_results(app, pal)
    } else {
        match app.bible.nav_step {
            BibleNavStep::BooksGrid => view_books_grid(app, pal, compact),
            BibleNavStep::ChaptersGrid => view_chapters_grid(app, pal, compact),
            BibleNavStep::ReadingChapter => view_chapter_reading(app, pal, compact),
        }
    };

    column![top, ui::h_rule(pal), body]
        .spacing(10)
        .height(Length::Fill)
        .into()
}

fn view_no_bible_placeholder<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let mut content = column![
        row![
            icons::icon(icons::BOOK_OPEN, 22.0, pal.accent_solid),
            text("Біблія ще не імпортована")
                .size(20)
                .font(FONT_SERIF_SEMIBOLD)
                .color(pal.txt_primary),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        text("Покладіть файл .jwpub у папку проєкту або оберіть його вручну — програма конвертує всі 66 книг у відкритий локальний формат.")
            .size(14)
            .font(FONT_UI_REGULAR)
            .color(pal.txt_secondary),
    ]
    .spacing(12)
    .max_width(520);

    if let Some(path) = &app.detected_jwpub {
        let fname = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("nwtsty.jwpub");
        content = content.push(ui::primary_btn(
            pal,
            row![
                icons::icon(icons::IMPORT, 14.0, pal.txt_inverse),
                text(format!("Імпортувати знайдений {fname}"))
                    .size(13.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_inverse),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
            [10, 16],
            Message::ImportDetectedJwpub,
        ));
    }

    content = content.push(ui::secondary_btn(
        pal,
        text("Обрати файл .jwpub...").size(13).font(FONT_UI_REGULAR),
        [8, 14],
        false,
        Message::ImportJwpubDialog,
    ));

    container(content)
        .padding(24)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

fn view_bible_search_results<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let is_editing = app.topic_sub_view == TopicSubView::Editing && app.editor.is_some();

    let mut list = column![text(format!(
        "Знайдено віршів · {}",
        app.bible.search_hits.len()
    ))
    .size(11.5)
    .font(FONT_UI_SEMIBOLD)
    .color(pal.txt_muted)]
    .spacing(8);

    if app.bible.search_hits.is_empty() {
        list = list.push(
            text("Збігів не знайдено. Спробуйте інші слова або адресу (наприклад, Пс 83:18).")
                .size(13)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_secondary),
        );
    } else {
        for hit in &app.bible.search_hits {
            let range = VerseRange::single(
                hit.verse_ref.book,
                hit.verse_ref.chapter,
                hit.verse_ref.verse,
            );
            let mut header = row![
                text(hit.verse_ref.full_label_uk())
                    .size(13)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.accent_solid),
                Space::new().width(Length::Fill),
            ]
            .align_y(Alignment::Center);

            if is_editing {
                header = header.push(ui::pill_link_btn(
                    pal,
                    row![
                        icons::icon(icons::PLUS, 11.0, pal.accent_solid),
                        text("У тему").size(11).font(FONT_UI_SEMIBOLD),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                    [3, 8],
                    Message::InsertCurrentVerseIntoEditor(range),
                ));
            }

            let inner = ui::ghost_btn(
                pal,
                column![
                    header,
                    text(&hit.text)
                        .size(14.5)
                        .font(FONT_SERIF_REGULAR)
                        .line_height(1.5)
                        .color(pal.txt_primary),
                ]
                .spacing(5),
                [8, 10],
                false,
                Message::BibleJumpToRange(range),
            )
            .width(Length::Fill);

            list = list.push(ui::card(pal, inner, 0, false));
        }
    }

    ui::scroll_y(pal, list).into()
}

fn view_books_grid<'a>(
    app: &'a App,
    pal: &ThemePalette,
    compact: bool,
) -> Element<'a, Message> {
    let cols = if compact { 5 } else { 7 };

    let mut content = column![].spacing(14);

    let sections: [(&str, &[BookGroup]); 2] = [
        (
            "Єврейсько-арамейські Писання (39 книг)",
            &[
                BookGroup::Pentateuch,
                BookGroup::Historical,
                BookGroup::Poetic,
                BookGroup::MajorProphets,
                BookGroup::MinorProphets,
            ],
        ),
        (
            "Християнські Грецькі Писання (27 книг)",
            &[
                BookGroup::GospelsActs,
                BookGroup::Letters,
                BookGroup::Revelation,
            ],
        ),
    ];

    for (section_title, groups) in sections {
        content = content.push(
            text(section_title)
                .size(13)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.txt_secondary),
        );

        let books_in_section: Vec<_> = BOOKS
            .iter()
            .filter(|b| groups.contains(&b.group))
            .collect();

        let mut grid = column![].spacing(6);
        for chunk in books_in_section.chunks(cols) {
            let mut r = row![].spacing(6);
            for book in chunk {
                let tile_color = app.theme_mode.book_group_color(book.group);
                let is_selected = app.bible.book == book.number;
                let p_tile = pal.clone();

                let label_col = if compact {
                    column![text(book.short_name).size(13.5).font(FONT_UI_SEMIBOLD)]
                        .align_x(Alignment::Center)
                } else {
                    column![
                        text(book.short_name).size(13.5).font(FONT_UI_SEMIBOLD),
                        text(book.name)
                            .size(10)
                            .font(FONT_UI_REGULAR)
                            .color(iced::Color {
                                a: 0.82,
                                ..pal.txt_primary
                            }),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(1)
                };

                let tile = reticle(
                    button(container(label_col).width(Length::Fill).center_x(Length::Fill))
                        .style(move |_t, s| p_tile.book_tile_style(tile_color, is_selected, s))
                        .width(Length::Fill)
                        .padding(if compact { [9, 4] } else { [9, 6] })
                        .on_press(Message::BibleSelectBook(book.number)),
                    pal.accent_solid,
                );

                r = r.push(tile);
            }
            for _ in chunk.len()..cols {
                r = r.push(Space::new().width(Length::Fill));
            }
            grid = grid.push(r);
        }

        content = content.push(grid);
    }

    ui::scroll_y(pal, content).into()
}

fn view_chapters_grid<'a>(
    app: &'a App,
    pal: &ThemePalette,
    compact: bool,
) -> Element<'a, Message> {
    let book = book_meta(app.bible.book);
    let title = book.map(|b| b.name).unwrap_or("Книга");
    let cols = if compact { 6 } else { 10 };

    let mut content = column![row![
        text(format!("{title} — оберіть розділ"))
            .size(16)
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.txt_primary),
        Space::new().width(Length::Fill),
        text(format!("Розділів: {}", app.bible.chapter_count))
            .size(12)
            .font(FONT_UI_REGULAR)
            .color(pal.txt_muted),
    ]
    .align_y(Alignment::Center)]
    .spacing(12);

    let chapters: Vec<u16> = (1..=app.bible.chapter_count).collect();
    let mut grid = column![].spacing(6);
    for chunk in chapters.chunks(cols) {
        let mut r = row![].spacing(6);
        for &ch_num in chunk {
            let active = app.bible.chapter == ch_num;
            let tile = reticle(
                ui::secondary_btn(
                    pal,
                    container(text(ch_num.to_string()).size(13.5).font(FONT_UI_SEMIBOLD))
                        .width(Length::Fill)
                        .center_x(Length::Fill),
                    [9, 4],
                    active,
                    Message::BibleSelectChapter(ch_num),
                )
                .width(Length::Fill),
                pal.accent_solid,
            );
            r = r.push(tile);
        }
        for _ in chunk.len()..cols {
            r = r.push(Space::new().width(Length::Fill));
        }
        grid = grid.push(r);
    }

    content = content.push(grid);
    ui::scroll_y(pal, content).into()
}

fn view_chapter_reading<'a>(
    app: &'a App,
    pal: &ThemePalette,
    compact: bool,
) -> Element<'a, Message> {
    let Some(chapter) = &app.bible.chapter_data else {
        return container(
            text("Оберіть книгу та розділ для читання.")
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
        )
        .padding(20)
        .into();
    };

    let book_name = book_meta(app.bible.book)
        .map(|b| b.name)
        .unwrap_or("Біблія");
    let is_editing = app.topic_sub_view == TopicSubView::Editing && app.editor.is_some();

    let mut col = column![].spacing(6);

    // Chapter heading + outline toggle
    let mut ch_header = row![
        text(format!("{book_name}, розділ {}", chapter.chapter))
            .size(if compact { 18 } else { 23 })
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.txt_primary),
        Space::new().width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    if !chapter.outline.is_empty() {
        let label = if app.bible.show_outline {
            "Сховати огляд"
        } else {
            "Огляд розділу"
        };
        ch_header = ch_header.push(ui::ghost_btn(
            pal,
            text(label)
                .size(11.5)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_secondary),
            [4, 9],
            false,
            Message::BibleToggleOutline,
        ));
    }
    col = col.push(ch_header);

    // Chapter outline card
    if app.bible.show_outline && !chapter.outline.is_empty() {
        let mut out_col = column![].spacing(4);
        for item in &chapter.outline {
            let prefix = if item.level >= 3 { "    - " } else { "- " };
            out_col = out_col.push(
                text(format!("{prefix}{}", item.text))
                    .size(12.5)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_secondary),
            );
        }
        col = col.push(ui::card(pal, out_col, [10, 12], false));
    }

    // Verses list — clean SVG badges, zero tofu squares!
    for v in &chapter.verses {
        let is_selected = app.bible.selected_verse == Some(v.verse);
        let linked_topics = app.bible.chapter_topic_links.get(&v.verse);
        let topic_cnt = linked_topics.map(|t| t.len()).unwrap_or(0);
        let total_refs: usize = v.cross_refs.iter().map(|g| g.targets.len()).sum();

        let verse_num_str = if v.verse == 0 {
            "Надпис".to_string()
        } else {
            v.verse.to_string()
        };

        let mut meta_row = row![text(verse_num_str)
            .size(if v.verse == 0 { 11.0 } else { 12.5 })
            .font(FONT_UI_SEMIBOLD)
            .color(if is_selected {
                pal.accent_solid
            } else {
                pal.txt_muted
            })]
        .spacing(8)
        .align_y(Alignment::Center);

        if topic_cnt > 0 {
            let p_badge = pal.clone();
            meta_row = meta_row.push(
                container(
                    row![
                        icons::icon(icons::LAYERS, 10.5, pal.accent_solid),
                        text(format!("Теми: {topic_cnt}"))
                            .size(10.5)
                            .font(FONT_UI_SEMIBOLD)
                            .color(pal.accent_solid),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .style(move |_| p_badge.badge_style(true))
                .padding([2, 7]),
            );
        }

        if !v.study_notes.is_empty() {
            meta_row = meta_row.push(
                row![
                    icons::icon(icons::SPARKLE, 11.0, pal.accent_solid),
                    text(v.study_notes.len().to_string())
                        .size(11)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.accent_solid),
                ]
                .spacing(3)
                .align_y(Alignment::Center),
            );
        }

        if total_refs > 0 {
            meta_row = meta_row.push(
                row![
                    icons::icon(icons::LINK, 11.0, pal.warm_accent),
                    text(total_refs.to_string())
                        .size(11)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.warm_accent),
                ]
                .spacing(3)
                .align_y(Alignment::Center),
            );
        }

        if !v.footnotes.is_empty() {
            meta_row = meta_row.push(
                row![
                    icons::icon(icons::FOOTNOTE, 11.0, pal.txt_secondary),
                    text(v.footnotes.len().to_string())
                        .size(11)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_secondary),
                ]
                .spacing(3)
                .align_y(Alignment::Center),
            );
        }

        meta_row = meta_row.push(Space::new().width(Length::Fill));

        if is_selected && is_editing && v.verse > 0 {
            let range = VerseRange::single(app.bible.book, chapter.chapter, v.verse);
            meta_row = meta_row.push(ui::primary_btn(
                pal,
                row![
                    icons::icon(icons::PLUS, 11.0, pal.txt_inverse),
                    text("Вставити в тему")
                        .size(11)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_inverse),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
                [3, 9],
                Message::InsertCurrentVerseIntoEditor(range),
            ));
        }

        let verse_font = if v.verse == 0 {
            FONT_SERIF_ITALIC
        } else {
            FONT_SERIF_REGULAR
        };

        let verse_body = column![
            meta_row,
            text(&v.text)
                .size(if compact { 15.0 } else { 16.5 })
                .font(verse_font)
                .line_height(1.55)
                .color(pal.txt_primary),
        ]
        .spacing(4);

        let p_v = pal.clone();
        let verse_btn = button(verse_body)
            .style(move |_t, status| {
                if is_selected {
                    let mut s = p_v.active_pill_btn_style(status);
                    s.background = Some(iced::Background::Gradient(p_v.bg_card_selected));
                    s.border.radius = iced::border::Radius::new(10.0);
                    s
                } else {
                    p_v.ghost_btn_style(status)
                }
            })
            .width(Length::Fill)
            .padding([8, 11])
            .on_press(Message::BibleSelectVerse(v.verse));

        col = col.push(verse_btn);
    }

    let footer = row![
        ui::secondary_btn(
            pal,
            row![
                icons::icon(icons::CHEVRON_LEFT, 13.0, pal.txt_primary),
                text("Попередній розділ").size(12.5).font(FONT_UI_REGULAR),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [7, 12],
            false,
            Message::BiblePrevChapter,
        ),
        Space::new().width(Length::Fill),
        ui::secondary_btn(
            pal,
            row![
                text("Наступний розділ").size(12.5).font(FONT_UI_REGULAR),
                icons::icon(icons::CHEVRON_RIGHT, 13.0, pal.txt_primary),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [7, 12],
            false,
            Message::BibleNextChapter,
        ),
    ]
    .padding([12, 0]);
    col = col.push(footer);

    let wrapped: Element<'a, Message> = if compact {
        col.into()
    } else {
        container(col.max_width(720))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .into()
    };

    ui::scroll_y(pal, wrapped).into()
}

/// Right-hand wol.jw.org-inspired Research Pane for the selected verse.
pub fn view_verse_research_pane<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let Some(chapter) = &app.bible.chapter_data else {
        return container(
            text("Оберіть вірш у Біблії, щоб побачити пов’язані теми, навчальні примітки, перехресні посилання та виноски.")
                .size(13)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
        )
        .padding(14)
        .into();
    };

    let sel_num = app.bible.selected_verse.unwrap_or(1);
    let Some(verse) = chapter
        .verses
        .iter()
        .find(|v| v.verse == sel_num)
        .or_else(|| chapter.verses.first())
    else {
        return container(text("Вірш не знайдено").color(pal.txt_muted))
            .padding(14)
            .into();
    };

    let vref = VerseRef::new(app.bible.book, chapter.chapter, verse.verse);
    let vrange = VerseRange::single(app.bible.book, chapter.chapter, verse.verse);
    let linked_topics = app.bible.chapter_topic_links.get(&verse.verse);

    let mut col = column![].spacing(14);

    // Selected verse card
    let mut header_actions = row![
        text(vref.full_label_uk())
            .size(15.5)
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.accent_solid),
        Space::new().width(Length::Fill),
        ui::primary_btn(
            pal,
            row![
                icons::icon(icons::PLUS, 12.0, pal.txt_inverse),
                text("Розкрити тему")
                    .size(11.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_inverse),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
            [5, 10],
            Message::StartNewTopicWithVerse(vrange),
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if app.topic_sub_view == TopicSubView::Editing && app.editor.is_some() {
        header_actions = header_actions.push(ui::secondary_btn(
            pal,
            text("+ У редактор").size(11.5).font(FONT_UI_SEMIBOLD),
            [5, 9],
            true,
            Message::InsertCurrentVerseIntoEditor(vrange),
        ));
    }

    col = col.push(ui::verse_card(
        pal,
        column![
            header_actions,
            text(&verse.text)
                .size(14.5)
                .font(FONT_SERIF_REGULAR)
                .line_height(1.55)
                .color(pal.txt_primary),
        ]
        .spacing(8),
        12,
    ));

    // SECTION 1: Your Topics linked to this verse (Research Engine FIRST!)
    let mut topics_sec = column![row![
        icons::icon(icons::LAYERS, 14.0, pal.accent_solid),
        text("Ваші Теми з цим віршем")
            .size(13.5)
            .font(FONT_UI_SEMIBOLD)
            .color(pal.txt_primary),
    ]
    .spacing(7)
    .align_y(Alignment::Center)]
    .spacing(7);

    if let Some(list) = linked_topics {
        if list.is_empty() {
            topics_sec = topics_sec.push(
                text("Поки жодна тема не посилається на цей вірш.")
                    .size(12.5)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_muted),
            );
        } else {
            for ts in list {
                let btn = ui::ghost_btn(
                    pal,
                    column![
                        text(&ts.title)
                            .size(13.5)
                            .font(FONT_SERIF_SEMIBOLD)
                            .color(pal.accent_solid),
                        text(&ts.excerpt)
                            .size(12)
                            .font(FONT_UI_REGULAR)
                            .color(pal.txt_secondary),
                    ]
                    .spacing(3),
                    [8, 10],
                    false,
                    Message::SelectTopic(ts.id),
                )
                .width(Length::Fill);
                topics_sec = topics_sec.push(ui::card(pal, btn, 0, false));
            }
        }
    } else {
        topics_sec = topics_sec.push(
            text("Поки жодна тема не посилається на цей вірш.")
                .size(12.5)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
        );
    }
    col = col.push(topics_sec);

    // SECTION 2: Study Notes (Навчальні примітки)
    if !verse.study_notes.is_empty() {
        col = col.push(ui::h_rule(pal));
        let mut sn_col = column![row![
            icons::icon(icons::SPARKLE, 14.0, pal.accent_solid),
            text(format!("Навчальні примітки ({})", verse.study_notes.len()))
                .size(13.5)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.txt_primary),
        ]
        .spacing(7)
        .align_y(Alignment::Center)]
        .spacing(8);

        for note in &verse.study_notes {
            let mut card_inner = column![].spacing(6);
            if !note.phrase.is_empty() {
                card_inner = card_inner.push(
                    text(&note.phrase)
                        .size(13.5)
                        .font(FONT_SERIF_SEMIBOLD)
                        .color(pal.accent_solid),
                );
            }
            if !note.text.is_empty() {
                card_inner = card_inner.push(
                    text(&note.text)
                        .size(13.5)
                        .font(FONT_SERIF_REGULAR)
                        .line_height(1.5)
                        .color(pal.txt_primary),
                );
            }
            if !note.citations.is_empty() {
                let mut cit_rows = column![].spacing(4);
                for chunk in note.citations.chunks(4) {
                    let mut r = row![].spacing(5);
                    for &cr in chunk {
                        r = r.push(ui::pill_link_btn(
                            pal,
                            text(cr.short_label_uk()).size(11).font(FONT_UI_SEMIBOLD),
                            [3, 8],
                            Message::BibleJumpToRange(cr),
                        ));
                    }
                    cit_rows = cit_rows.push(r);
                }
                card_inner = card_inner.push(cit_rows);
            }
            sn_col = sn_col.push(ui::card(pal, card_inner, 11, false));
        }
        col = col.push(sn_col);
    }

    // SECTION 3: Cross-references
    if !verse.cross_refs.is_empty() {
        col = col.push(ui::h_rule(pal));
        let mut cr_col = column![row![
            icons::icon(icons::LINK, 14.0, pal.warm_accent),
            text("Перехресні посилання")
                .size(13.5)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.txt_primary),
        ]
        .spacing(7)
        .align_y(Alignment::Center)]
        .spacing(8);

        for grp in &verse.cross_refs {
            let mut pills_col = column![].spacing(4);
            for chunk in grp.targets.chunks(4) {
                let mut r = row![].spacing(5);
                for &target in chunk {
                    r = r.push(ui::pill_link_btn(
                        pal,
                        text(target.short_label_uk())
                            .size(11.5)
                            .font(FONT_UI_SEMIBOLD),
                        [4, 9],
                        Message::BibleJumpToRange(target),
                    ));
                }
                pills_col = pills_col.push(r);
            }

            let grp_row = row![
                container(
                    text(&grp.symbol)
                        .size(12)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.warm_accent)
                )
                .padding([3, 6]),
                pills_col,
            ]
            .spacing(6)
            .align_y(Alignment::Start);

            cr_col = cr_col.push(grp_row);
        }
        col = col.push(cr_col);
    }

    // SECTION 4: Footnotes
    if !verse.footnotes.is_empty() {
        col = col.push(ui::h_rule(pal));
        let mut fn_col = column![row![
            icons::icon(icons::FOOTNOTE, 14.0, pal.txt_secondary),
            text(format!("Виноски ({})", verse.footnotes.len()))
                .size(13.5)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.txt_primary),
        ]
        .spacing(7)
        .align_y(Alignment::Center)]
        .spacing(6);

        for f in &verse.footnotes {
            fn_col = fn_col.push(ui::card(
                pal,
                row![
                    text(&f.symbol)
                        .size(12)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.accent_solid),
                    text(&f.text)
                        .size(13.5)
                        .font(FONT_SERIF_REGULAR)
                        .color(pal.txt_primary),
                ]
                .spacing(8),
                [8, 10],
                false,
            ));
        }
        col = col.push(fn_col);
    }

    // SECTION 5: Other translations comparison
    if !app.bible.other_translations_quotes.is_empty() {
        col = col.push(ui::h_rule(pal));
        let mut tr_col = column![row![
            icons::icon(icons::BOOK_OPEN, 14.0, pal.accent_solid),
            text("Порівняння перекладів")
                .size(13.5)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.txt_primary),
        ]
        .spacing(7)
        .align_y(Alignment::Center)]
        .spacing(6);

        for (tr_name, quote) in &app.bible.other_translations_quotes {
            tr_col = tr_col.push(ui::card(
                pal,
                column![
                    text(tr_name)
                        .size(11.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.accent_solid),
                    text(quote)
                        .size(14)
                        .font(FONT_SERIF_REGULAR)
                        .line_height(1.5)
                        .color(pal.txt_primary),
                ]
                .spacing(4),
                [9, 11],
                false,
            ));
        }
        col = col.push(tr_col);
    }

    ui::scroll_y(pal, col).into()
}
