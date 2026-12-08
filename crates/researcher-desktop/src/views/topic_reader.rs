use iced::widget::{
    button, column, container, horizontal_rule, image, row, scrollable, text, Space,
};
use iced::{Alignment, Element, Length};
use researcher_core::bible::extract_all_references;
use researcher_core::topic::{Block, Topic};

use crate::state::{App, MainTab, Message};
use crate::theme::{
    card_style, danger_button, elevated_card_style, ghost_button, pill_button, primary_button,
    secondary_button, verse_card_style, warm_banner_style, IslandPalette,
};

pub fn view_topic_reader<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let Some(topic) = &app.active_topic else {
        return view_empty_home(app, p);
    };

    let rev_count = app.active_revisions.len();
    let updated_str = topic
        .updated_at
        .with_timezone(&chrono::Local)
        .format("%d.%m.%Y о %H:%M")
        .to_string();

    // Top action bar for the topic
    let mut action_bar = row![
        text(format!("Оновлено: {updated_str}"))
            .size(12)
            .color(p.text_muted),
        Space::with_width(Length::Fill),
        button(text("Редагувати").size(13))
            .style(primary_button(p))
            .padding([6, 14])
            .on_press(Message::StartEditingTopic),
        button(text(format!("Еволюція ({rev_count})")).size(13))
            .style(secondary_button(p, false))
            .padding([6, 12])
            .on_press(Message::OpenEvolutionTab),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if app.confirm_delete {
        action_bar = action_bar
            .push(
                button(text("Підтвердити видалення").size(12))
                    .style(danger_button(p))
                    .padding([6, 10])
                    .on_press(Message::ConfirmDeleteTopic),
            )
            .push(
                button(text("Скасувати").size(12))
                    .style(ghost_button(p, false))
                    .padding([6, 10])
                    .on_press(Message::CancelDeleteTopic),
            );
    } else {
        action_bar = action_bar.push(
            button(text("Видалити").size(12))
                .style(ghost_button(p, false))
                .padding([6, 10])
                .on_press(Message::RequestDeleteTopic),
        );
    }

    let mut content = column![
        action_bar,
        text(&topic.title).size(26).color(p.text_primary),
        horizontal_rule(1),
    ]
    .spacing(12);

    content = append_topic_blocks(app, topic, content, p);

    // Related topics section (Verse <-> Topic graph!)
    if !app.active_related.is_empty() {
        content = content.push(Space::with_height(8));
        content = content.push(horizontal_rule(1));
        content = content.push(
            text(format!(
                "Пов’язані теми через спільні вірші ({})",
                app.active_related.len()
            ))
            .size(15)
            .color(p.text_primary),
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

            let card_btn = button(
                column![
                    row![
                        text(&rel.summary.title).size(14).color(p.accent),
                        Space::with_width(Length::Fill),
                        text(format!("Спільні вірші: {shared_labels}"))
                            .size(11)
                            .color(p.warm_accent),
                    ]
                    .align_y(Alignment::Center),
                    text(&rel.summary.excerpt).size(12).color(p.text_secondary),
                ]
                .spacing(4),
            )
            .style(ghost_button(p, false))
            .width(Length::Fill)
            .padding([9, 12])
            .on_press(Message::SelectTopic(rel.summary.id));

            rel_col = rel_col.push(
                container(card_btn)
                    .style(elevated_card_style(p))
                    .width(Length::Fill),
            );
        }
        content = content.push(rel_col);
    }

    scrollable(content.padding([6, 12]))
        .height(Length::Fill)
        .into()
}

pub fn view_topic_evolution<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let topic_title = app
        .active_topic
        .as_ref()
        .map(|t| t.title.as_str())
        .unwrap_or("Тема");

    let header = row![
        button(text("← До актуальної версії").size(13))
            .style(secondary_button(p, false))
            .padding([6, 12])
            .on_press(Message::CloseEvolutionTab),
        text(format!("Еволюція поглядів: {topic_title}"))
            .size(18)
            .color(p.text_primary),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    if app.active_revisions.is_empty() {
        return column![
            header,
            horizontal_rule(1),
            container(
                column![
                    text("Історія версій поки порожня").size(16).color(p.text_primary),
                    text("Коли ти відредагуєш цю тему пізніше (або додаси примітку про зміну погляду), попередня версія автоматично збережеться тут без стирання.")
                        .size(13)
                        .color(p.text_secondary),
                ]
                .spacing(8)
            )
            .style(card_style(p))
            .padding(20)
            .width(Length::Fill),
        ]
        .spacing(12)
        .into();
    }

    // Left: list of revisions; Right: preview of selected historical snapshot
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

        let btn = button(
            column![
                text(ts).size(13).color(if is_sel { p.accent } else { p.text_primary }),
                text(note_text).size(11).color(p.text_secondary),
            ]
            .spacing(2),
        )
        .style(secondary_button(p, is_sel))
        .width(Length::Fill)
        .padding([8, 10])
        .on_press(Message::SelectRevision(idx));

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
                container(
                    row![
                        column![
                            text(format!("Архівна версія від {ts}"))
                                .size(13)
                                .color(p.warm_accent),
                            text(if rev.note.is_empty() {
                                "Попередній стан теми до оновлення".to_string()
                            } else {
                                format!("Примітка: {}", rev.note)
                            })
                            .size(12)
                            .color(p.text_secondary),
                        ]
                        .spacing(2),
                        Space::with_width(Length::Fill),
                        button(text("Відновити цю версію").size(12))
                            .style(primary_button(p))
                            .padding([6, 12])
                            .on_press(Message::RestoreRevision(rev.filename.clone())),
                    ]
                    .align_y(Alignment::Center),
                )
                .style(warm_banner_style(p))
                .padding(10)
                .width(Length::Fill),
                text(&rev.topic.title).size(22).color(p.text_primary),
            ]
            .spacing(10);

            prev_col = append_topic_blocks(app, &rev.topic, prev_col, p);
            scrollable(prev_col).height(Length::Fill).into()
        } else {
            container(text("Оберіть версію зліва").color(p.text_muted)).into()
        }
    } else {
        container(text("Оберіть версію зліва").color(p.text_muted)).into()
    };

    let split = row![
        container(scrollable(rev_list).height(Length::Fill))
            .width(Length::Fixed(220.0))
            .height(Length::Fill),
        container(preview)
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .spacing(12)
    .height(Length::Fill);

    column![header, horizontal_rule(1), split]
        .spacing(12)
        .height(Length::Fill)
        .into()
}

fn append_topic_blocks<'a>(
    app: &'a App,
    topic: &'a Topic,
    mut col: iced::widget::Column<'a, Message>,
    p: IslandPalette,
) -> iced::widget::Column<'a, Message> {
    for block in &topic.blocks {
        match block {
            Block::Heading { level, text: htxt } => {
                let sz = match level {
                    1 => 21,
                    2 => 18,
                    _ => 16,
                };
                col = col.push(
                    container(text(htxt).size(sz).color(p.text_primary))
                        .padding(iced::Padding {
                            top: 6.0,
                            right: 0.0,
                            bottom: 2.0,
                            left: 0.0,
                        }),
                );
            }
            Block::Paragraph { text: ptxt } => {
                let mut para_col = column![text(ptxt).size(15).color(p.text_primary)].spacing(6);

                // Automatically extract clickable inline Bible references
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
                        pills = pills.push(
                            button(text(format!("📖 {}", r.short_label_uk())).size(11))
                                .style(pill_button(p))
                                .padding([3, 9])
                                .on_press(Message::BibleJumpToRange(r)),
                        );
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
                        button(text(range.full_label_uk()).size(14))
                            .style(pill_button(p))
                            .padding([4, 10])
                            .on_press(Message::BibleJumpToRange(*range)),
                        Space::with_width(Length::Fill),
                        button(text("У Біблії →").size(12))
                            .style(ghost_button(p, false))
                            .padding([4, 8])
                            .on_press(Message::BibleJumpToRange(*range)),
                    ]
                    .align_y(Alignment::Center),
                    text(cached_text).size(15).color(p.text_primary),
                ]
                .spacing(7);

                if !note.trim().is_empty() {
                    card_col = card_col.push(
                        text(format!("Примітка: {}", note.trim()))
                            .size(13)
                            .color(p.text_secondary),
                    );
                }

                col = col.push(
                    container(card_col)
                        .style(verse_card_style(p))
                        .padding(14)
                        .width(Length::Fill),
                );
            }
            Block::Image {
                asset_path,
                caption,
            } => {
                let abs_path = app.vault.resolve_asset_path(asset_path);
                let mut img_col = column![].spacing(6).align_x(Alignment::Center);
                if abs_path.exists() {
                    img_col = img_col.push(
                        image(image::Handle::from_path(abs_path))
                            .width(Length::Shrink)
                            .height(Length::Fixed(320.0)),
                    );
                } else {
                    img_col = img_col.push(
                        text(format!("[Зображення не знайдено: {asset_path}]"))
                            .size(12)
                            .color(p.text_muted),
                    );
                }
                if !caption.trim().is_empty() {
                    img_col = img_col.push(text(caption).size(12).color(p.text_secondary));
                }
                col = col.push(
                    container(img_col)
                        .style(card_style(p))
                        .padding(10)
                        .width(Length::Fill)
                        .center_x(Length::Fill),
                );
            }
        }
    }
    col
}

fn view_empty_home<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let mut actions = row![
        button(text("+ Розкрити першу тему").size(15))
            .style(primary_button(p))
            .padding([11, 20])
            .on_press(Message::StartNewTopic),
        button(text("Відкрити Біблію").size(15))
            .style(secondary_button(p, false))
            .padding([11, 18])
            .on_press(Message::SwitchMainTab(MainTab::Bible)),
    ]
    .spacing(12);

    if app.translations.is_empty() {
        if let Some(_) = &app.detected_jwpub {
            actions = actions.push(
                button(text("Імпортувати Біблію (.jwpub)").size(14))
                    .style(secondary_button(p, true))
                    .padding([11, 16])
                    .on_press(Message::ImportDetectedJwpub),
            );
        }
    }

    let hero = container(
        column![
            text("Дослідник").size(30).color(p.text_primary),
            text("Твоя офлайн-база біблійних досліджень. Коли додаси перші теми, при кожному запуску тут одразу відкриватиметься випадкова тема для швидкого повторення.")
                .size(15)
                .color(p.text_secondary),
            Space::with_height(8),
            actions,
            Space::with_height(14),
            container(
                column![
                    text("Як почати за 30 секунд:").size(14).color(p.accent),
                    text("1. Натисни «+ Розкрити першу тему» та введи назву.").size(13).color(p.text_secondary),
                    text("2. Натисни «+ Біблійний вірш» — введи адресу (Ів 3:16) або фразу з пам’яті, і цитата підтягнеться автоматично.").size(13).color(p.text_secondary),
                    text("3. Додай власні пояснення чи картинки — усе збережеться у відкритих Markdown-файлах на десятиліття.").size(13).color(p.text_secondary),
                ]
                .spacing(6)
            )
            .style(card_style(p))
            .padding(16)
            .width(Length::Fill),
        ]
        .spacing(10)
        .max_width(640),
    )
    .padding(32)
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill);

    hero.into()
}
