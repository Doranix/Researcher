use iced::widget::{column, container, image, row, text, Space};
use iced::{Alignment, Element, Length, Padding};
use researcher_core::bible::extract_all_references;
use researcher_core::topic::{Block, Topic};

use crate::design::fonts::{
    FONT_SERIF_ITALIC, FONT_SERIF_REGULAR, FONT_SERIF_SEMIBOLD, FONT_UI_REGULAR, FONT_UI_SEMIBOLD,
};
use crate::design::icons;
use crate::design::reticle::reticle;
use crate::design::theme::ThemePalette;
use crate::design::ui_kit as ui;
use crate::state::{App, MainTab, Message};

pub fn view_topic_reader<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let Some(topic) = &app.active_topic else {
        return view_empty_home(app, pal);
    };

    let rev_count = app.active_revisions.len();
    let updated_str = topic
        .updated_at
        .with_timezone(&chrono::Local)
        .format("%d.%m.%Y о %H:%M")
        .to_string();

    let mut action_bar = row![
        text(format!("Оновлено: {updated_str}"))
            .size(12)
            .font(FONT_UI_REGULAR)
            .color(pal.txt_muted),
        Space::new().width(Length::Fill),
        reticle(
            ui::primary_btn(
                pal,
                row![
                    icons::icon(icons::EDIT, 13.0, pal.txt_inverse),
                    text("Редагувати")
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_inverse),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [6, 13],
                Message::StartEditingTopic,
            ),
            pal.accent_solid,
        ),
        reticle(
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::HISTORY, 13.0, pal.accent_solid),
                    text(format!("Еволюція ({rev_count})"))
                        .size(12.5)
                        .font(FONT_UI_REGULAR),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [6, 11],
                false,
                Message::OpenEvolutionTab,
            ),
            pal.accent_solid,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if app.confirm_delete {
        action_bar = action_bar
            .push(ui::danger_btn(
                pal,
                text("Підтвердити видалення")
                    .size(12)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_inverse),
                [6, 11],
                Message::ConfirmDeleteTopic,
            ))
            .push(ui::ghost_btn(
                pal,
                text("Скасувати").size(12).font(FONT_UI_REGULAR),
                [6, 10],
                false,
                Message::CancelDeleteTopic,
            ));
    } else {
        action_bar = action_bar.push(ui::ghost_btn(
            pal,
            icons::icon(icons::TRASH, 14.0, pal.txt_secondary),
            [6, 9],
            false,
            Message::RequestDeleteTopic,
        ));
    }

    // Editorial centered reading column (max-width 680px, Lora bookish typography)
    let mut reading_col = column![
        text(&topic.title)
            .size(28)
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.txt_primary),
        ui::h_rule(pal),
    ]
    .spacing(14)
    .max_width(680);

    reading_col = append_topic_blocks(app, topic, reading_col, pal);

    // Related topics via Verse <-> Topic graph
    if !app.active_related.is_empty() {
        reading_col = reading_col
            .push(Space::new().height(8))
            .push(ui::h_rule(pal))
            .push(
                row![
                    icons::icon(icons::LINK, 15.0, pal.accent_solid),
                    text(format!(
                        "Пов’язані теми через спільні вірші ({})",
                        app.active_related.len()
                    ))
                    .size(14.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_primary),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            );

        let mut rel_col = column![].spacing(8);
        for rel in &app.active_related {
            let shared_labels: String = rel
                .shared_verses
                .iter()
                .take(5)
                .map(|v| v.short_label_uk())
                .collect::<Vec<_>>()
                .join(", ");

            let card_btn = ui::ghost_btn(
                pal,
                column![
                    row![
                        text(&rel.summary.title)
                            .size(14.5)
                            .font(FONT_SERIF_SEMIBOLD)
                            .color(pal.accent_solid),
                        Space::new().width(Length::Fill),
                        text(format!("Спільні вірші: {shared_labels}"))
                            .size(11.5)
                            .font(FONT_UI_SEMIBOLD)
                            .color(pal.warm_accent),
                    ]
                    .align_y(Alignment::Center),
                    text(&rel.summary.excerpt)
                        .size(12.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                ]
                .spacing(4),
                [9, 12],
                false,
                Message::SelectTopic(rel.summary.id),
            )
            .width(Length::Fill);

            rel_col = rel_col.push(ui::card(pal, card_btn, 0, false));
        }
        reading_col = reading_col.push(rel_col);
    }

    let centered_article = container(reading_col)
        .width(Length::Fill)
        .center_x(Length::Fill)
        .padding([12, 16]);

    column![action_bar, ui::h_rule(pal), ui::scroll_y(pal, centered_article)]
        .spacing(10)
        .height(Length::Fill)
        .into()
}

pub fn view_topic_evolution<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let topic_title = app
        .active_topic
        .as_ref()
        .map(|t| t.title.as_str())
        .unwrap_or("Тема");

    let header = row![
        ui::secondary_btn(
            pal,
            row![
                icons::icon(icons::CHEVRON_LEFT, 13.0, pal.txt_primary),
                text("До актуальної версії").size(12.5).font(FONT_UI_REGULAR),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [6, 12],
            false,
            Message::CloseEvolutionTab,
        ),
        icons::icon(icons::HISTORY, 16.0, pal.accent_solid),
        text(format!("Еволюція поглядів: {topic_title}"))
            .size(17)
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.txt_primary),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if app.active_revisions.is_empty() {
        return column![
            header,
            ui::h_rule(pal),
            ui::card(
                pal,
                column![
                    text("Історія версій поки порожня")
                        .size(16)
                        .font(FONT_SERIF_SEMIBOLD)
                        .color(pal.txt_primary),
                    text("Коли ти відредагуєш цю тему пізніше (або додаси примітку про зміну погляду), попередня версія автоматично збережеться тут без стирання.")
                        .size(13.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                ]
                .spacing(8),
                20,
                false,
            ),
        ]
        .spacing(12)
        .into();
    }

    let mut rev_list = column![].spacing(6);
    for (idx, rev) in app.active_revisions.iter().enumerate() {
        let is_sel = app.selected_revision_idx == Some(idx);
        let ts = rev
            .saved_at
            .with_timezone(&chrono::Local)
            .format("%d.%m.%Y %H:%M")
            .to_string();
        let note_text = if rev.note.is_empty() {
            "Автозбережений знімок".to_string()
        } else {
            rev.note.clone()
        };

        let btn = reticle(
            ui::secondary_btn(
                pal,
                column![
                    text(ts)
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(if is_sel {
                            pal.accent_solid
                        } else {
                            pal.txt_primary
                        }),
                    text(note_text)
                        .size(11.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                ]
                .spacing(3),
                [8, 10],
                is_sel,
                Message::SelectRevision(idx),
            )
            .width(Length::Fill),
            pal.accent_solid,
        );

        rev_list = rev_list.push(btn);
    }

    let preview: Element<'a, Message> = if let Some(idx) = app.selected_revision_idx {
        if let Some(rev) = app.active_revisions.get(idx) {
            let ts = rev
                .saved_at
                .with_timezone(&chrono::Local)
                .format("%d.%m.%Y о %H:%M")
                .to_string();
            let mut prev_col = column![
                ui::verse_card(
                    pal,
                    row![
                        column![
                            text(format!("Архівна версія від {ts}"))
                                .size(13)
                                .font(FONT_UI_SEMIBOLD)
                                .color(pal.accent_solid),
                            text(if rev.note.is_empty() {
                                "Попередній стан теми до оновлення".to_string()
                            } else {
                                format!("Примітка: {}", rev.note)
                            })
                            .size(12)
                            .font(FONT_UI_REGULAR)
                            .color(pal.txt_secondary),
                        ]
                        .spacing(3),
                        Space::new().width(Length::Fill),
                        ui::primary_btn(
                            pal,
                            text("Відновити цю версію")
                                .size(12)
                                .font(FONT_UI_SEMIBOLD)
                                .color(pal.txt_inverse),
                            [6, 12],
                            Message::RestoreRevision(rev.filename.clone()),
                        ),
                    ]
                    .align_y(Alignment::Center),
                    12,
                ),
                text(&rev.topic.title)
                    .size(24)
                    .font(FONT_SERIF_SEMIBOLD)
                    .color(pal.txt_primary),
            ]
            .spacing(12);

            prev_col = append_topic_blocks(app, &rev.topic, prev_col, pal);
            ui::scroll_y(pal, prev_col).into()
        } else {
            container(text("Оберіть версію зліва").color(pal.txt_muted)).into()
        }
    } else {
        container(text("Оберіть версію зліва").color(pal.txt_muted)).into()
    };

    let split = row![
        container(ui::scroll_y(pal, rev_list))
            .width(Length::Fixed(230.0))
            .height(Length::Fill),
        container(preview)
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .spacing(12)
    .height(Length::Fill);

    column![header, ui::h_rule(pal), split]
        .spacing(12)
        .height(Length::Fill)
        .into()
}

fn append_topic_blocks<'a>(
    app: &'a App,
    topic: &'a Topic,
    mut col: iced::widget::Column<'a, Message>,
    pal: &ThemePalette,
) -> iced::widget::Column<'a, Message> {
    for block in &topic.blocks {
        match block {
            Block::Heading { level, text: htxt } => {
                let sz = match level {
                    1 => 22.0,
                    2 => 19.0,
                    _ => 17.0,
                };
                col = col.push(
                    container(
                        text(htxt)
                            .size(sz)
                            .font(FONT_SERIF_SEMIBOLD)
                            .color(pal.txt_primary),
                    )
                    .padding(Padding {
                        top: 8.0,
                        right: 0.0,
                        bottom: 2.0,
                        left: 0.0,
                    }),
                );
            }
            Block::Paragraph { text: ptxt } => {
                let mut para_col = column![text(ptxt)
                    .size(16.5)
                    .font(FONT_SERIF_REGULAR)
                    .line_height(1.62)
                    .color(pal.txt_primary)]
                .spacing(8);

                let refs = extract_all_references(ptxt);
                if !refs.is_empty() {
                    let mut unique = Vec::new();
                    for m in refs {
                        if !unique.contains(&m.range) {
                            unique.push(m.range);
                        }
                    }
                    let mut pills = row![].spacing(6);
                    for r in unique.into_iter().take(6) {
                        pills = pills.push(ui::pill_link_btn(
                            pal,
                            row![
                                icons::icon(icons::BOOK_OPEN, 11.5, pal.accent_solid),
                                text(r.short_label_uk()).size(11.5).font(FONT_UI_SEMIBOLD),
                            ]
                            .spacing(5)
                            .align_y(Alignment::Center),
                            [4, 9],
                            Message::BibleJumpToRange(r),
                        ));
                    }
                    para_col = para_col.push(pills);
                }

                col = col.push(para_col);
            }
            Block::VerseCard {
                range,
                cached_text,
                note,
                ..
            } => {
                let mut card_col = column![
                    row![
                        ui::pill_link_btn(
                            pal,
                            row![
                                icons::icon(icons::BOOK_OPEN, 12.5, pal.accent_solid),
                                text(range.full_label_uk())
                                    .size(13)
                                    .font(FONT_UI_SEMIBOLD),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                            [4, 10],
                            Message::BibleJumpToRange(*range),
                        ),
                        Space::new().width(Length::Fill),
                        ui::ghost_btn(
                            pal,
                            row![
                                text("У Біблії")
                                    .size(12)
                                    .font(FONT_UI_REGULAR)
                                    .color(pal.txt_secondary),
                                icons::icon(icons::ARROW_OUT, 12.0, pal.txt_secondary),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                            [4, 8],
                            false,
                            Message::BibleJumpToRange(*range),
                        ),
                    ]
                    .align_y(Alignment::Center),
                    text(cached_text)
                        .size(16)
                        .font(FONT_SERIF_REGULAR)
                        .line_height(1.6)
                        .color(pal.txt_primary),
                ]
                .spacing(8);

                if !note.trim().is_empty() {
                    card_col = card_col.push(
                        text(format!("Примітка: {}", note.trim()))
                            .size(13.5)
                            .font(FONT_SERIF_ITALIC)
                            .color(pal.txt_secondary),
                    );
                }

                col = col.push(ui::verse_card(pal, card_col, 15));
            }
            Block::Image {
                asset_path,
                caption,
            } => {
                let abs_path = app.vault.resolve_asset_path(asset_path);
                let mut img_col = column![].spacing(8).align_x(Alignment::Center);
                if abs_path.exists() {
                    img_col = img_col.push(
                        image(image::Handle::from_path(abs_path))
                            .width(Length::Shrink)
                            .height(Length::Fixed(320.0)),
                    );
                } else {
                    img_col = img_col.push(
                        text(format!("Зображення не знайдено: {asset_path}"))
                            .size(12.5)
                            .font(FONT_UI_REGULAR)
                            .color(pal.txt_muted),
                    );
                }
                if !caption.trim().is_empty() {
                    img_col = img_col.push(
                        text(caption)
                            .size(13)
                            .font(FONT_SERIF_ITALIC)
                            .color(pal.txt_secondary),
                    );
                }
                col = col.push(ui::card(
                    pal,
                    container(img_col)
                        .width(Length::Fill)
                        .center_x(Length::Fill),
                    12,
                    false,
                ));
            }
        }
    }
    col
}

fn view_empty_home<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let mut actions = row![
        reticle(
            ui::primary_btn(
                pal,
                row![
                    icons::icon(icons::PLUS, 15.0, pal.txt_inverse),
                    text("Розкрити першу тему")
                        .size(14)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_inverse),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
                [10, 18],
                Message::StartNewTopic,
            ),
            pal.accent_solid,
        ),
        reticle(
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::BOOK_OPEN, 15.0, pal.accent_solid),
                    text("Відкрити Біблію").size(14).font(FONT_UI_SEMIBOLD),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
                [10, 16],
                false,
                Message::SwitchMainTab(MainTab::Bible),
            ),
            pal.accent_solid,
        ),
    ]
    .spacing(12);

    if app.translations.is_empty() && app.detected_jwpub.is_some() {
        actions = actions.push(ui::secondary_btn(
            pal,
            row![
                icons::icon(icons::IMPORT, 14.0, pal.accent_solid),
                text("Імпортувати Біблію (.jwpub)")
                    .size(13.5)
                    .font(FONT_UI_SEMIBOLD),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            [10, 15],
            true,
            Message::ImportDetectedJwpub,
        ));
    }

    let hero = container(
        column![
            row![
                icons::icon(icons::COMPASS_MARK, 28.0, pal.accent_solid),
                text("Дослідник")
                    .size(30)
                    .font(FONT_SERIF_SEMIBOLD)
                    .color(pal.txt_primary),
            ]
            .spacing(11)
            .align_y(Alignment::Center),
            text("Твоя офлайн-база біблійних досліджень. Коли додаси перші теми, при кожному запуску тут одразу відкриватиметься випадкова тема для швидкого повторення.")
                .size(15.5)
                .font(FONT_SERIF_REGULAR)
                .line_height(1.6)
                .color(pal.txt_secondary),
            Space::new().height(6),
            actions,
            Space::new().height(12),
            ui::card(
                pal,
                column![
                    row![
                        icons::icon(icons::SPARKLE, 14.0, pal.accent_solid),
                        text("Як почати за 30 секунд:")
                            .size(13.5)
                            .font(FONT_UI_SEMIBOLD)
                            .color(pal.accent_solid),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                    text("1. Натисни «Розкрити першу тему» та введи назву.")
                        .size(13.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                    text("2. Натисни «Біблійний вірш» — введи адресу (Ів 3:16) або фразу з пам’яті, і цитата підтягнеться автоматично.")
                        .size(13.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                    text("3. Додай власні пояснення чи картинки — усе збережеться у відкритих Markdown-файлах на десятиліття.")
                        .size(13.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                ]
                .spacing(7),
                16,
                false,
            ),
        ]
        .spacing(11)
        .max_width(640),
    )
    .padding(32)
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill);

    hero.into()
}
