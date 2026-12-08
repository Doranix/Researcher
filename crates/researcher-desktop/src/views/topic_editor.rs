use iced::widget::{
    button, checkbox, column, container, horizontal_rule, image, row, scrollable, text,
    text_editor, text_input, Space,
};
use iced::{Alignment, Element, Length};

use crate::state::{App, EditorBlock, Message};
use crate::theme::{
    card_style, danger_button, editor_style, elevated_card_style, ghost_button, input_style,
    pill_button, primary_button, secondary_button, verse_card_style, IslandPalette,
};

pub fn view_topic_editor<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let Some(ed) = &app.editor else {
        return container(text("Редактор не активний").color(p.text_muted)).into();
    };

    let mode_badge = if ed.is_new {
        "Розкриття нової теми"
    } else {
        "Редагування теми"
    };

    // Header bar
    let top_bar = row![
        text(mode_badge).size(15).color(p.accent),
        Space::with_width(Length::Fill),
        button(text("Скасувати").size(13))
            .style(ghost_button(p, false))
            .padding([6, 12])
            .on_press(Message::EditorCancel),
        button(text("Зберегти тему").size(13))
            .style(primary_button(p))
            .padding([7, 16])
            .on_press(Message::EditorSave),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // Title input
    let title_input = text_input("Назва теми (наприклад, «Стан померлих» або «Божа любов»)...", &ed.title)
        .style(input_style(p))
        .size(20)
        .padding([10, 12])
        .on_input(Message::EditorTitleChanged);

    // Add-block toolbar (Anti-notepad: zero manual formatting!)
    let add_toolbar = container(
        row![
            text("Додати блок:").size(12).color(p.text_muted),
            button(text("+ Біблійний вірш").size(12))
                .style(primary_button(p))
                .padding([6, 12])
                .on_press(Message::EditorOpenVersePicker(None)),
            button(text("+ Абзац").size(12))
                .style(secondary_button(p, false))
                .padding([6, 10])
                .on_press(Message::EditorAddParagraph),
            button(text("+ Підзаголовок").size(12))
                .style(secondary_button(p, false))
                .padding([6, 10])
                .on_press(Message::EditorAddHeading),
            button(text("+ Картинка").size(12))
                .style(secondary_button(p, false))
                .padding([6, 10])
                .on_press(Message::EditorPickImageFile),
            button(text("+ З буфера").size(12))
                .style(secondary_button(p, false))
                .padding([6, 10])
                .on_press(Message::EditorPasteImageClipboard),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .style(card_style(p))
    .padding([8, 10])
    .width(Length::Fill);

    let mut body_col = column![title_input, add_toolbar].spacing(10);

    // Inline Smart Verse Picker (address -> text OR remembered phrase -> verse!)
    if ed.verse_picker.open {
        body_col = body_col.push(view_verse_picker(app, p));
    }

    // Blocks list
    let total_blocks = ed.blocks.len();
    for (idx, block) in ed.blocks.iter().enumerate() {
        let block_card = view_editor_block(app, idx, total_blocks, block, p);
        body_col = body_col.push(block_card);
    }

    // Smart Evolution save bar (shown cleanly at bottom)
    let mut save_controls = column![].spacing(8);
    if !ed.is_new {
        save_controls = save_controls
            .push(
                text_input(
                    "Коментар для Історії еволюції (необов’язково — чому оновив погляд)...",
                    &ed.revision_note,
                )
                .style(input_style(p))
                .size(13)
                .padding([8, 10])
                .on_input(Message::EditorRevisionNoteChanged),
            )
            .push(
                row![
                    checkbox(
                        "Дрібна правка (не створювати новий запис в Еволюції)",
                        ed.minor_edit,
                    )
                    .size(16)
                    .text_size(12)
                    .on_toggle(Message::EditorToggleMinorEdit),
                    Space::with_width(Length::Fill),
                    text("Автознімок створюється при паузі >10 хв або з приміткою")
                        .size(11)
                        .color(p.text_muted),
                ]
                .align_y(Alignment::Center),
            );
    }

    let save_footer = container(
        column![
            save_controls,
            row![
                Space::with_width(Length::Fill),
                button(text("Скасувати").size(13))
                    .style(secondary_button(p, false))
                    .padding([8, 14])
                    .on_press(Message::EditorCancel),
                button(text("Зберегти тему").size(14))
                    .style(primary_button(p))
                    .padding([8, 20])
                    .on_press(Message::EditorSave),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .style(card_style(p))
    .padding(12)
    .width(Length::Fill);

    body_col = body_col.push(save_footer);

    column![
        top_bar,
        horizontal_rule(1),
        scrollable(body_col.padding([4, 8])).height(Length::Fill),
    ]
    .spacing(10)
    .height(Length::Fill)
    .into()
}

fn view_verse_picker<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let vp = &app.editor.as_ref().unwrap().verse_picker;

    let heading_label = if vp.replace_block_idx.is_some() {
        "Замінити біблійний вірш"
    } else {
        "Підтягнути біблійний вірш (за адресою або за фразою з пам’яті)"
    };

    let mut input = text_input(
        "Наприклад: Ів 3:16, Бт 1:1-3, 1 Кр 13:4–7 або «настільки любить світ»...",
        &vp.query,
    )
    .style(input_style(p))
    .size(14)
    .padding([9, 12])
    .on_input(Message::EditorVerseQueryChanged);

    if vp.parsed_range.is_some() {
        input = input.on_submit(Message::EditorInsertParsedVerse);
    }

    let mut box_col = column![
        row![
            text(heading_label).size(13).color(p.accent),
            Space::with_width(Length::Fill),
            button(text("Закрити ×").size(12))
                .style(ghost_button(p, false))
                .padding([3, 8])
                .on_press(Message::EditorCloseVersePicker),
        ]
        .align_y(Alignment::Center),
        input,
    ]
    .spacing(8);

    // Direct reference match preview
    if let Some(range) = vp.parsed_range {
        let preview_txt = if vp.parsed_preview.is_empty() {
            "Вірш не знайдено в імпортованому перекладі (але посилання можна вставити).".to_string()
        } else {
            vp.parsed_preview.clone()
        };
        box_col = box_col.push(
            container(
                column![
                    row![
                        text(range.full_label_uk()).size(14).color(p.accent),
                        Space::with_width(Length::Fill),
                        button(text("Вставити картку (Enter)").size(12))
                            .style(primary_button(p))
                            .padding([5, 12])
                            .on_press(Message::EditorInsertParsedVerse),
                    ]
                    .align_y(Alignment::Center),
                    text(preview_txt).size(13).color(p.text_primary),
                ]
                .spacing(6),
            )
            .style(verse_card_style(p))
            .padding(10)
            .width(Length::Fill),
        );
    }

    // Reverse search (phrase -> verse) hits
    if !vp.search_hits.is_empty() {
        let mut hits_col = column![text("Знайдені вірші (клік — вставити в тему):")
            .size(11)
            .color(p.text_muted)]
        .spacing(5);

        for hit in vp.search_hits.iter().take(7) {
            let btn = button(
                column![
                    text(hit.verse_ref.full_label_uk())
                        .size(12)
                        .color(p.accent),
                    text(&hit.text).size(12).color(p.text_primary),
                ]
                .spacing(2),
            )
            .style(ghost_button(p, false))
            .width(Length::Fill)
            .padding([6, 8])
            .on_press(Message::EditorInsertVerseHit(hit.verse_ref));

            hits_col = hits_col.push(
                container(btn)
                    .style(elevated_card_style(p))
                    .width(Length::Fill),
            );
        }
        box_col = box_col.push(hits_col);
    } else if !vp.query.trim().is_empty() && vp.parsed_range.is_none() {
        box_col = box_col.push(
            text("Збігів поки немає — продовжуйте вводити фразу або точну адресу (напр. Пс 83:18).")
                .size(12)
                .color(p.text_muted),
        );
    }

    container(box_col)
        .style(elevated_card_style(p))
        .padding(12)
        .width(Length::Fill)
        .into()
}

fn view_editor_block<'a>(
    app: &'a App,
    idx: usize,
    total: usize,
    block: &'a EditorBlock,
    p: IslandPalette,
) -> Element<'a, Message> {
    let type_label = match block {
        EditorBlock::Heading { .. } => "Підзаголовок",
        EditorBlock::Paragraph { .. } => "Абзац",
        EditorBlock::VerseCard { .. } => "Картка вірша",
        EditorBlock::Image { .. } => "Зображення",
    };

    let mut controls = row![text(type_label).size(11).color(p.text_muted)]
        .spacing(4)
        .align_y(Alignment::Center);

    if let EditorBlock::Heading { level, .. } = block {
        for lvl in [1u8, 2, 3] {
            controls = controls.push(
                button(text(format!("H{lvl}")).size(10))
                    .style(secondary_button(p, *level == lvl))
                    .padding([2, 6])
                    .on_press(Message::EditorHeadingLevelChanged(idx, lvl)),
            );
        }
    }

    controls = controls.push(Space::with_width(Length::Fill));

    if matches!(block, EditorBlock::VerseCard { .. }) {
        controls = controls.push(
            button(text("Змінити вірш").size(11))
                .style(pill_button(p))
                .padding([3, 8])
                .on_press(Message::EditorOpenVersePicker(Some(idx))),
        );
    }

    if idx > 0 {
        controls = controls.push(
            button(text("↑").size(12))
                .style(ghost_button(p, false))
                .padding([2, 7])
                .on_press(Message::EditorMoveBlockUp(idx)),
        );
    }
    if idx + 1 < total {
        controls = controls.push(
            button(text("↓").size(12))
                .style(ghost_button(p, false))
                .padding([2, 7])
                .on_press(Message::EditorMoveBlockDown(idx)),
        );
    }
    controls = controls.push(
        button(text("×").size(12))
            .style(danger_button(p))
            .padding([2, 7])
            .on_press(Message::EditorRemoveBlock(idx)),
    );

    let inner: Element<'a, Message> = match block {
        EditorBlock::Heading { text: htxt, .. } => text_input("Текст підзаголовка...", htxt)
            .style(input_style(p))
            .size(16)
            .padding([8, 10])
            .on_input(move |s| Message::EditorHeadingTextChanged(idx, s))
            .into(),

        EditorBlock::Paragraph { content } => text_editor(content)
            .style(editor_style(p))
            .placeholder("Пишіть думки вільно (згадки віршів на кшталт Ів 3:16 автоматично стануть клікабельними)...")
            .height(Length::Fixed(115.0))
            .on_action(move |action| Message::EditorParagraphAction(idx, action))
            .into(),

        EditorBlock::VerseCard {
            range,
            cached_text,
            note,
            ..
        } => column![
            row![
                button(text(range.full_label_uk()).size(13))
                    .style(pill_button(p))
                    .padding([3, 10])
                    .on_press(Message::BibleJumpToRange(*range)),
            ],
            text(cached_text).size(14).color(p.text_primary),
            text_input("Власна примітка до цього вірша (необов’язково)...", note)
                .style(input_style(p))
                .size(12)
                .padding([6, 9])
                .on_input(move |s| Message::EditorVerseNoteChanged(idx, s)),
        ]
        .spacing(7)
        .into(),

        EditorBlock::Image {
            asset_path,
            caption,
        } => {
            let abs = app.vault.resolve_asset_path(asset_path);
            let mut c = column![].spacing(6);
            if abs.exists() {
                c = c.push(
                    container(
                        image(image::Handle::from_path(abs))
                            .height(Length::Fixed(200.0)),
                    )
                    .width(Length::Fill)
                    .center_x(Length::Fill),
                );
            } else {
                c = c.push(
                    text(format!("Файл зображення: {asset_path}"))
                        .size(12)
                        .color(p.text_muted),
                );
            }
            c = c.push(
                text_input("Підпис до зображення (необов’язково)...", caption)
                    .style(input_style(p))
                    .size(13)
                    .padding([7, 10])
                    .on_input(move |s| Message::EditorImageCaptionChanged(idx, s)),
            );
            c.into()
        }
    };

    let card = column![controls, inner].spacing(7);
    let style_fn = if matches!(block, EditorBlock::VerseCard { .. }) {
        container(card).style(verse_card_style(p))
    } else {
        container(card).style(elevated_card_style(p))
    };

    style_fn.padding(11).width(Length::Fill).into()
}
