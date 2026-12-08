use iced::widget::{button, column, container, horizontal_rule, pick_list, row, scrollable, text, text_input, Space};
use iced::{Alignment, Element, Length};
use researcher_core::bible::{book_meta, parse_reference_or_chapter, BookGroup, VerseRange, VerseRef, BOOKS};

use crate::state::{App, BibleNavStep, Message, TopicSubView};
use crate::theme::{
    self, book_tile_button, card_style, elevated_card_style, ghost_button, input_style,
    pill_button, primary_button, secondary_button, verse_card_style, IslandPalette,
};

pub fn view_bible_reader<'a>(
    app: &'a App,
    p: IslandPalette,
    compact: bool,
) -> Element<'a, Message> {
    if app.translations.is_empty() {
        return view_no_bible_placeholder(app, p);
    }

    let current_book = book_meta(app.bible.book);
    let book_title = current_book.map(|b| b.name).unwrap_or("Біблія");
    let tr_ids: Vec<String> = app.translations.iter().map(|t| t.id.clone()).collect();

    // Header navigation bar (JW Library / wol.jw.org style)
    let mut nav_row = row![
        button(text("Книги").size(13))
            .style(secondary_button(
                p,
                app.bible.nav_step == BibleNavStep::BooksGrid
            ))
            .padding([6, 10])
            .on_press(Message::BibleShowBooksGrid),
        button(text(format!("{book_title} {}", app.bible.chapter)).size(13))
            .style(secondary_button(
                p,
                app.bible.nav_step == BibleNavStep::ChaptersGrid
            ))
            .padding([6, 10])
            .on_press(Message::BibleShowChaptersGrid),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if app.bible.nav_step == BibleNavStep::ReadingChapter {
        nav_row = nav_row
            .push(
                button(text("‹").size(15))
                    .style(ghost_button(p, false))
                    .padding([4, 9])
                    .on_press(Message::BiblePrevChapter),
            )
            .push(
                button(text("›").size(15))
                    .style(ghost_button(p, false))
                    .padding([4, 9])
                    .on_press(Message::BibleNextChapter),
            );
    }

    nav_row = nav_row.push(Space::with_width(Length::Fill));

    if tr_ids.len() > 1 {
        let picker = pick_list(
            tr_ids,
            Some(app.bible.translation_id.clone()),
            Message::BibleSelectTranslation,
        )
        .text_size(12)
        .padding([5, 8]);
        nav_row = nav_row.push(picker);
    } else if let Some(tr) = app.translations.first() {
        nav_row = nav_row.push(
            text(&tr.short_name)
                .size(12)
                .color(p.text_muted),
        );
    }

    // Quick Bible search / direct jump input
    let search_bar = text_input(
        "Адреса (Ів 3:16, Бт 1:1-3) або фраза з Біблії...",
        &app.bible.search_query,
    )
    .style(input_style(p))
    .size(13)
    .padding([7, 10])
    .on_input(Message::BibleSearchChanged);

    let mut top = column![nav_row, search_bar].spacing(8);

    // If user typed a direct reference in Bible search, show instant jump pill
    if !app.bible.search_query.trim().is_empty() {
        if let Some(parsed) = parse_reference_or_chapter(&app.bible.search_query) {
            top = top.push(
                button(
                    row![
                        text(format!("→ Перейти до {}", parsed.full_label_uk())).size(13),
                    ]
                    .align_y(Alignment::Center),
                )
                .style(primary_button(p))
                .padding([6, 12])
                .on_press(Message::BibleJumpToRange(parsed)),
            );
        }
    }

    // Body: either Search Results, Books Grid, Chapters Grid, or Reading Chapter
    let body: Element<'a, Message> = if !app.bible.search_query.trim().is_empty() {
        view_bible_search_results(app, p)
    } else {
        match app.bible.nav_step {
            BibleNavStep::BooksGrid => view_books_grid(app, p, compact),
            BibleNavStep::ChaptersGrid => view_chapters_grid(app, p, compact),
            BibleNavStep::ReadingChapter => view_chapter_reading(app, p, compact),
        }
    };

    column![top, horizontal_rule(1), body]
        .spacing(10)
        .height(Length::Fill)
        .into()
}

fn view_no_bible_placeholder<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let mut content = column![
        text("Біблія ще не імпортована").size(20).color(p.text_primary),
        text("Покладіть файл .jwpub у папку проєкту або оберіть його вручну — програма конвертує всі 66 книг у відкритий локальний формат.")
            .size(14)
            .color(p.text_secondary),
    ]
    .spacing(12);

    if let Some(path) = &app.detected_jwpub {
        let fname = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("nwtsty.jwpub");
        content = content.push(
            button(text(format!("Імпортувати знайдений {fname}")).size(14))
                .style(primary_button(p))
                .padding([10, 16])
                .on_press(Message::ImportDetectedJwpub),
        );
    }

    content = content.push(
        button(text("Обрати файл .jwpub...").size(14))
            .style(secondary_button(p, false))
            .padding([8, 14])
            .on_press(Message::ImportJwpubDialog),
    );

    container(content)
        .padding(24)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_bible_search_results<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let is_editing = app.topic_sub_view == TopicSubView::Editing && app.editor.is_some();

    let mut list = column![text(format!(
        "Знайдено віршів: {}",
        app.bible.search_hits.len()
    ))
    .size(12)
    .color(p.text_muted)]
    .spacing(8);

    if app.bible.search_hits.is_empty() {
        list = list.push(
            text("Збігів не знайдено. Спробуйте інші слова або адресу (наприклад, Пс 83:18).")
                .size(13)
                .color(p.text_secondary),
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
                    .color(p.accent),
                Space::with_width(Length::Fill),
            ]
            .align_y(Alignment::Center);

            if is_editing {
                header = header.push(
                    button(text("+ У тему").size(11))
                        .style(pill_button(p))
                        .padding([3, 8])
                        .on_press(Message::InsertCurrentVerseIntoEditor(range)),
                );
            }

            let card = button(
                column![
                    header,
                    text(&hit.text).size(13).color(p.text_primary),
                ]
                .spacing(4),
            )
            .style(ghost_button(p, false))
            .width(Length::Fill)
            .padding([8, 10])
            .on_press(Message::BibleJumpToRange(range));

            list = list.push(container(card).style(card_style(p)).width(Length::Fill));
        }
    }

    scrollable(list).height(Length::Fill).into()
}

fn view_books_grid<'a>(
    app: &'a App,
    p: IslandPalette,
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
                .size(14)
                .color(p.text_secondary),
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
                let tile = button(
                    column![
                        text(book.short_name).size(14),
                        text(if compact { "" } else { book.name })
                            .size(10)
                            .color(iced::Color::from_rgba(1.0, 1.0, 1.0, 0.85)),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(1),
                )
                .style(book_tile_button(tile_color, is_selected))
                .width(Length::Fill)
                .padding(if compact { [8, 4] } else { [9, 6] })
                .on_press(Message::BibleSelectBook(book.number));

                r = r.push(tile);
            }
            // Pad last row to keep uniform tile widths
            for _ in chunk.len()..cols {
                r = r.push(Space::with_width(Length::Fill));
            }
            grid = grid.push(r);
        }

        content = content.push(grid);
    }

    scrollable(content).height(Length::Fill).into()
}

fn view_chapters_grid<'a>(
    app: &'a App,
    p: IslandPalette,
    compact: bool,
) -> Element<'a, Message> {
    let book = book_meta(app.bible.book);
    let title = book.map(|b| b.name).unwrap_or("Книга");
    let cols = if compact { 6 } else { 10 };

    let mut content = column![
        row![
            text(format!("{title} — оберіть розділ"))
                .size(16)
                .color(p.text_primary),
            Space::with_width(Length::Fill),
            text(format!("Всього: {}", app.bible.chapter_count))
                .size(12)
                .color(p.text_muted),
        ]
        .align_y(Alignment::Center)
    ]
    .spacing(12);

    let chapters: Vec<u16> = (1..=app.bible.chapter_count).collect();
    let mut grid = column![].spacing(6);
    for chunk in chapters.chunks(cols) {
        let mut r = row![].spacing(6);
        for &ch_num in chunk {
            let active = app.bible.chapter == ch_num;
            let tile = button(
                container(text(ch_num.to_string()).size(14))
                    .width(Length::Fill)
                    .center_x(Length::Fill),
            )
            .style(secondary_button(p, active))
            .width(Length::Fill)
            .padding([10, 4])
            .on_press(Message::BibleSelectChapter(ch_num));
            r = r.push(tile);
        }
        for _ in chunk.len()..cols {
            r = r.push(Space::with_width(Length::Fill));
        }
        grid = grid.push(r);
    }

    content = content.push(grid);
    scrollable(content).height(Length::Fill).into()
}

fn view_chapter_reading<'a>(
    app: &'a App,
    p: IslandPalette,
    compact: bool,
) -> Element<'a, Message> {
    let Some(chapter) = &app.bible.chapter_data else {
        return container(text("Оберіть книгу та розділ для читання.").color(p.text_muted))
            .padding(20)
            .into();
    };

    let book_name = book_meta(app.bible.book)
        .map(|b| b.name)
        .unwrap_or("Біблія");
    let is_editing = app.topic_sub_view == TopicSubView::Editing && app.editor.is_some();

    let mut col = column![].spacing(6);

    // Chapter heading + optional outline toggle
    let mut ch_header = row![
        text(format!("{book_name}, розділ {}", chapter.chapter))
            .size(if compact { 17 } else { 21 })
            .color(p.text_primary),
        Space::with_width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    if !chapter.outline.is_empty() {
        let label = if app.bible.show_outline {
            "Сховати огляд"
        } else {
            "Огляд розділу"
        };
        ch_header = ch_header.push(
            button(text(label).size(11))
                .style(ghost_button(p, false))
                .padding([4, 8])
                .on_press(Message::BibleToggleOutline),
        );
    }
    col = col.push(ch_header);

    // Chapter outline card (from BibleOutlineEntry)
    if app.bible.show_outline && !chapter.outline.is_empty() {
        let mut out_col = column![].spacing(3);
        for item in &chapter.outline {
            let indent = if item.level >= 3 { "    • " } else { "• " };
            out_col = out_col.push(
                text(format!("{indent}{}", item.text))
                    .size(12)
                    .color(p.text_secondary),
            );
        }
        col = col.push(
            container(out_col)
                .style(card_style(p))
                .padding([8, 12])
                .width(Length::Fill),
        );
    }

    // Verses list
    for v in &chapter.verses {
        let is_selected = app.bible.selected_verse == Some(v.verse);
        let linked_topics = app.bible.chapter_topic_links.get(&v.verse);
        let topic_cnt = linked_topics.map(|t| t.len()).unwrap_or(0);

        let mut badges = String::new();
        if !v.study_notes.is_empty() {
            badges.push_str(&format!(" ★{}", v.study_notes.len()));
        }
        if !v.cross_refs.is_empty() {
            let total_refs: usize = v.cross_refs.iter().map(|g| g.targets.len()).sum();
            badges.push_str(&format!(" ↗{total_refs}"));
        }
        if !v.footnotes.is_empty() {
            badges.push_str(&format!(" *{}", v.footnotes.len()));
        }

        let verse_num_str = if v.verse == 0 {
            "Надпис".to_string()
        } else {
            v.verse.to_string()
        };

        let mut meta_row = row![
            text(verse_num_str)
                .size(if v.verse == 0 { 11 } else { 13 })
                .color(if is_selected { p.accent } else { p.text_muted }),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if topic_cnt > 0 {
            meta_row = meta_row.push(
                container(
                    text(format!("Теми: {topic_cnt}"))
                        .size(10)
                        .color(p.accent),
                )
                .style(theme::card_style(p))
                .padding([1, 6]),
            );
        }

        if !badges.is_empty() {
            meta_row = meta_row.push(text(badges).size(11).color(p.warm_accent));
        }

        meta_row = meta_row.push(Space::with_width(Length::Fill));

        if is_selected && is_editing && v.verse > 0 {
            let range = VerseRange::single(app.bible.book, chapter.chapter, v.verse);
            meta_row = meta_row.push(
                button(text("+ Вставити в тему").size(11))
                    .style(primary_button(p))
                    .padding([3, 9])
                    .on_press(Message::InsertCurrentVerseIntoEditor(range)),
            );
        }

        let verse_body = column![
            meta_row,
            text(&v.text)
                .size(if compact { 14 } else { 15 })
                .color(p.text_primary),
        ]
        .spacing(3);

        let verse_btn = button(verse_body)
            .style(ghost_button(p, is_selected))
            .width(Length::Fill)
            .padding([7, 10])
            .on_press(Message::BibleSelectVerse(v.verse));

        col = col.push(verse_btn);
    }

    // Bottom Prev / Next chapter bar
    let footer = row![
        button(text("← Попередній розділ").size(13))
            .style(secondary_button(p, false))
            .padding([7, 12])
            .on_press(Message::BiblePrevChapter),
        Space::with_width(Length::Fill),
        button(text("Наступний розділ →").size(13))
            .style(secondary_button(p, false))
            .padding([7, 12])
            .on_press(Message::BibleNextChapter),
    ]
    .padding([10, 0]);
    col = col.push(footer);

    scrollable(col).height(Length::Fill).into()
}

/// Right-hand wol.jw.org-inspired Research Pane for the selected verse:
/// 1) Your Topics (Verse <-> Topic backlinks — FIRST CLASS!)
/// 2) Study Notes (Навчальні примітки) with clickable Bible citations
/// 3) Cross-references (Перехресні посилання)
/// 4) Footnotes (Виноски)
pub fn view_verse_research_pane<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let Some(chapter) = &app.bible.chapter_data else {
        return container(
            text("Оберіть вірш у Біблії, щоб побачити пов’язані теми, навчальні примітки, перехресні посилання та виноски.")
                .size(13)
                .color(p.text_muted),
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
        return container(text("Вірш не знайдено").color(p.text_muted))
            .padding(14)
            .into();
    };

    let vref = VerseRef::new(app.bible.book, chapter.chapter, verse.verse);
    let vrange = VerseRange::single(app.bible.book, chapter.chapter, verse.verse);
    let linked_topics = app.bible.chapter_topic_links.get(&verse.verse);

    let mut col = column![].spacing(14);

    // Selected verse header card
    let mut header_actions = row![
        text(vref.full_label_uk()).size(16).color(p.accent),
        Space::with_width(Length::Fill),
        button(text("+ Розкрити тему").size(12))
            .style(primary_button(p))
            .padding([5, 10])
            .on_press(Message::StartNewTopicWithVerse(vrange)),
    ]
    .align_y(Alignment::Center);

    if app.topic_sub_view == TopicSubView::Editing && app.editor.is_some() {
        header_actions = header_actions.push(Space::with_width(6)).push(
            button(text("+ У редактор").size(12))
                .style(secondary_button(p, true))
                .padding([5, 10])
                .on_press(Message::InsertCurrentVerseIntoEditor(vrange)),
        );
    }

    col = col.push(
        container(
            column![
                header_actions,
                text(&verse.text).size(13).color(p.text_primary),
            ]
            .spacing(8),
        )
        .style(verse_card_style(p))
        .padding(12)
        .width(Length::Fill),
    );

    // SECTION 1: Your Topics linked to this verse (Research Engine priority!)
    let mut topics_sec = column![text("Ваші Теми з цим віршем")
        .size(14)
        .color(p.text_primary)]
    .spacing(6);

    if let Some(list) = linked_topics {
        if list.is_empty() {
            topics_sec = topics_sec.push(
                text("Поки жодна тема не посилається на цей вірш.")
                    .size(12)
                    .color(p.text_muted),
            );
        } else {
            for ts in list {
                let item = button(
                    column![
                        text(&ts.title).size(13).color(p.accent),
                        text(&ts.excerpt).size(12).color(p.text_secondary),
                    ]
                    .spacing(2),
                )
                .style(ghost_button(p, false))
                .width(Length::Fill)
                .padding([7, 9])
                .on_press(Message::SelectTopic(ts.id));
                topics_sec = topics_sec.push(
                    container(item)
                        .style(elevated_card_style(p))
                        .width(Length::Fill),
                );
            }
        }
    } else {
        topics_sec = topics_sec.push(
            text("Поки жодна тема не посилається на цей вірш.")
                .size(12)
                .color(p.text_muted),
        );
    }
    col = col.push(topics_sec);

    // SECTION 2: Study Notes (Навчальні примітки)
    if !verse.study_notes.is_empty() {
        col = col.push(horizontal_rule(1));
        let mut sn_col = column![text(format!(
            "Навчальні примітки ({})",
            verse.study_notes.len()
        ))
        .size(14)
        .color(p.text_primary)]
        .spacing(8);

        for note in &verse.study_notes {
            let mut card_inner = column![].spacing(5);
            if !note.phrase.is_empty() {
                card_inner = card_inner.push(
                    text(&note.phrase).size(13).color(p.warm_accent),
                );
            }
            if !note.text.is_empty() {
                card_inner = card_inner.push(
                    text(&note.text).size(13).color(p.text_primary),
                );
            }
            if !note.citations.is_empty() {
                let mut cit_rows = column![].spacing(4);
                for chunk in note.citations.chunks(4) {
                    let mut r = row![].spacing(5);
                    for &cr in chunk {
                        r = r.push(
                            button(text(cr.short_label_uk()).size(11))
                                .style(pill_button(p))
                                .padding([3, 8])
                                .on_press(Message::BibleJumpToRange(cr)),
                        );
                    }
                    cit_rows = cit_rows.push(r);
                }
                card_inner = card_inner.push(cit_rows);
            }
            sn_col = sn_col.push(
                container(card_inner)
                    .style(card_style(p))
                    .padding(10)
                    .width(Length::Fill),
            );
        }
        col = col.push(sn_col);
    }

    // SECTION 3: Cross-references (Перехресні посилання)
    if !verse.cross_refs.is_empty() {
        col = col.push(horizontal_rule(1));
        let mut cr_col = column![text("Перехресні посилання")
            .size(14)
            .color(p.text_primary)]
        .spacing(8);

        for grp in &verse.cross_refs {
            let mut pills_col = column![].spacing(4);
            for chunk in grp.targets.chunks(4) {
                let mut r = row![].spacing(5);
                for &target in chunk {
                    r = r.push(
                        button(text(target.short_label_uk()).size(12))
                            .style(pill_button(p))
                            .padding([4, 9])
                            .on_press(Message::BibleJumpToRange(target)),
                    );
                }
                pills_col = pills_col.push(r);
            }

            let grp_row = row![
                container(text(&grp.symbol).size(12).color(p.warm_accent))
                    .padding([3, 6]),
                pills_col,
            ]
            .spacing(6)
            .align_y(Alignment::Start);

            cr_col = cr_col.push(grp_row);
        }
        col = col.push(cr_col);
    }

    // SECTION 4: Footnotes (Виноски)
    if !verse.footnotes.is_empty() {
        col = col.push(horizontal_rule(1));
        let mut fn_col = column![text(format!("Виноски ({})", verse.footnotes.len()))
            .size(14)
            .color(p.text_primary)]
        .spacing(6);

        for f in &verse.footnotes {
            fn_col = fn_col.push(
                container(
                    row![
                        text(&f.symbol).size(12).color(p.warm_accent),
                        text(&f.text).size(13).color(p.text_primary),
                    ]
                    .spacing(8),
                )
                .style(card_style(p))
                .padding([7, 10])
                .width(Length::Fill),
            );
        }
        col = col.push(fn_col);
    }

    // SECTION 5: Other translations comparison (when >1 translation imported)
    if !app.bible.other_translations_quotes.is_empty() {
        col = col.push(horizontal_rule(1));
        let mut tr_col = column![text("Порівняння перекладів")
            .size(14)
            .color(p.text_primary)]
        .spacing(6);

        for (tr_name, quote) in &app.bible.other_translations_quotes {
            tr_col = tr_col.push(
                container(
                    column![
                        text(tr_name).size(11).color(p.accent),
                        text(quote).size(13).color(p.text_primary),
                    ]
                    .spacing(3),
                )
                .style(card_style(p))
                .padding([8, 10])
                .width(Length::Fill),
            );
        }
        col = col.push(tr_col);
    }

    scrollable(col).height(Length::Fill).into()
}
