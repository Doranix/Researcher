use iced::widget::{checkbox, column, container, image, row, text, text_editor, Space};
use iced::{Alignment, Element, Length};

use crate::design::fonts::{
    FONT_SERIF_REGULAR, FONT_SERIF_SEMIBOLD, FONT_UI_REGULAR, FONT_UI_SEMIBOLD,
};
use crate::design::icons;
use crate::design::reticle::reticle;
use crate::design::theme::ThemePalette;
use crate::design::ui_kit as ui;
use crate::state::{App, EditorBlock, Message};

pub fn view_topic_editor<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let Some(ed) = &app.editor else {
        return container(text("Редактор не активний").color(pal.txt_muted)).into();
    };

    let mode_badge = if ed.is_new {
        "Розкриття нової теми"
    } else {
        "Редагування теми"
    };

    let top_bar = row![
        icons::icon(icons::EDIT, 15.0, pal.accent_solid),
        text(mode_badge)
            .size(14.5)
            .font(FONT_UI_SEMIBOLD)
            .color(pal.accent_solid),
        Space::new().width(Length::Fill),
        ui::ghost_btn(
            pal,
            text("Скасувати").size(12.5).font(FONT_UI_REGULAR),
            [6, 12],
            false,
            Message::EditorCancel,
        ),
        reticle(
            ui::primary_btn(
                pal,
                row![
                    icons::icon(icons::SAVE, 13.5, pal.txt_inverse),
                    text("Зберегти тему")
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.txt_inverse),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [7, 15],
                Message::EditorSave,
            ),
            pal.accent_solid,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let title_input = ui::input(
        pal,
        "Назва теми (наприклад, «Стан померлих» або «Божа любов»)...",
        &ed.title,
        FONT_SERIF_SEMIBOLD,
        21.0,
        [10, 12],
        Message::EditorTitleChanged,
    )
    .width(Length::Fill);

    // Block toolbar — clean SVG icons, zero manual Markdown formatting!
    let add_toolbar = ui::card(
        pal,
        row![
            reticle(
                ui::primary_btn(
                    pal,
                    row![
                        icons::icon(icons::BOOK_OPEN, 13.0, pal.txt_inverse),
                        text("Біблійний вірш")
                            .size(12)
                            .font(FONT_UI_SEMIBOLD)
                            .color(pal.txt_inverse),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    [6, 11],
                    Message::EditorOpenVersePicker(None),
                ),
                pal.accent_solid,
            ),
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::TEXT_ALIGN, 13.0, pal.txt_secondary),
                    text("Абзац").size(12).font(FONT_UI_REGULAR),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                [6, 10],
                false,
                Message::EditorAddParagraph,
            ),
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::HEADING, 13.0, pal.txt_secondary),
                    text("Підзаголовок").size(12).font(FONT_UI_REGULAR),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                [6, 10],
                false,
                Message::EditorAddHeading,
            ),
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::IMAGE, 13.0, pal.txt_secondary),
                    text("Картинка").size(12).font(FONT_UI_REGULAR),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                [6, 10],
                false,
                Message::EditorPickImageFile,
            ),
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(icons::CLIPBOARD, 13.0, pal.txt_secondary),
                    text("З буфера").size(12).font(FONT_UI_REGULAR),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                [6, 10],
                false,
                Message::EditorPasteImageClipboard,
            ),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
        [8, 10],
        false,
    );

    let mut body_col = column![title_input, add_toolbar].spacing(10).max_width(720);

    if ed.verse_picker.open {
        body_col = body_col.push(view_verse_picker(app, pal));
    }

    let total_blocks = ed.blocks.len();
    for (idx, block) in ed.blocks.iter().enumerate() {
        body_col = body_col.push(view_editor_block(app, idx, total_blocks, block, pal));
    }

    // Smart Evolution save bar
    let mut save_controls = column![].spacing(8);
    if !ed.is_new {
        let p_chk = pal.clone();
        save_controls = save_controls
            .push(
                ui::input(
                    pal,
                    "Коментар для Історії еволюції (необов’язково — чому оновив погляд)...",
                    &ed.revision_note,
                    FONT_UI_REGULAR,
                    13.0,
                    [8, 10],
                    Message::EditorRevisionNoteChanged,
                )
                .width(Length::Fill),
            )
            .push(
                row![
                    checkbox(ed.minor_edit)
                        .label("Дрібна правка (не створювати новий запис в Еволюції)")
                        .size(16)
                        .text_size(12)
                        .font(FONT_UI_REGULAR)
                        .style(move |_t, s| p_chk.checkbox_style(s))
                        .on_toggle(Message::EditorToggleMinorEdit),
                    Space::new().width(Length::Fill),
                    text("Автознімок при паузі >10 хв або з приміткою")
                        .size(11)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_muted),
                ]
                .align_y(Alignment::Center),
            );
    }

    let save_footer = ui::card(
        pal,
        column![
            save_controls,
            row![
                Space::new().width(Length::Fill),
                ui::secondary_btn(
                    pal,
                    text("Скасувати").size(13).font(FONT_UI_REGULAR),
                    [8, 14],
                    false,
                    Message::EditorCancel,
                ),
                reticle(
                    ui::primary_btn(
                        pal,
                        row![
                            icons::icon(icons::SAVE, 14.0, pal.txt_inverse),
                            text("Зберегти тему")
                                .size(13.5)
                                .font(FONT_UI_SEMIBOLD)
                                .color(pal.txt_inverse),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                        [8, 18],
                        Message::EditorSave,
                    ),
                    pal.accent_solid,
                ),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
        12,
        false,
    );

    body_col = body_col.push(save_footer);

    let centered = container(body_col)
        .width(Length::Fill)
        .center_x(Length::Fill)
        .padding([6, 12]);

    column![top_bar, ui::h_rule(pal), ui::scroll_y(pal, centered)]
        .spacing(10)
        .height(Length::Fill)
        .into()
}

fn view_verse_picker<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let vp = &app.editor.as_ref().unwrap().verse_picker;

    let heading_label = if vp.replace_block_idx.is_some() {
        "Замінити біблійний вірш"
    } else {
        "Підтягнути біблійний вірш (за адресою або фразою з пам’яті)"
    };

    let mut input = ui::input(
        pal,
        "Наприклад: Ів 3:16, Бт 1:1-3, 1 Кр 13:4-7 або «настільки любить світ»...",
        &vp.query,
        FONT_UI_REGULAR,
        13.5,
        [9, 12],
        Message::EditorVerseQueryChanged,
    )
    .width(Length::Fill);

    if vp.parsed_range.is_some() {
        input = input.on_submit(Message::EditorInsertParsedVerse);
    }

    let mut box_col = column![
        row![
            icons::icon(icons::SEARCH, 14.0, pal.accent_solid),
            text(heading_label)
                .size(13)
                .font(FONT_UI_SEMIBOLD)
                .color(pal.accent_solid),
            Space::new().width(Length::Fill),
            ui::ghost_btn(
                pal,
                icons::icon(icons::CLOSE, 13.0, pal.txt_secondary),
                [4, 6],
                false,
                Message::EditorCloseVersePicker,
            ),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
        input,
    ]
    .spacing(9);

    if let Some(range) = vp.parsed_range {
        let preview_txt = if vp.parsed_preview.is_empty() {
            "Вірш не знайдено в імпортованому перекладі (посилання все одно можна вставити)."
                .to_string()
        } else {
            vp.parsed_preview.clone()
        };
        box_col = box_col.push(ui::verse_card(
            pal,
            column![
                row![
                    text(range.full_label_uk())
                        .size(14)
                        .font(FONT_SERIF_SEMIBOLD)
                        .color(pal.accent_solid),
                    Space::new().width(Length::Fill),
                    ui::primary_btn(
                        pal,
                        text("Вставити картку (Enter)")
                            .size(12)
                            .font(FONT_UI_SEMIBOLD)
                            .color(pal.txt_inverse),
                        [5, 12],
                        Message::EditorInsertParsedVerse,
                    ),
                ]
                .align_y(Alignment::Center),
                text(preview_txt)
                    .size(14.5)
                    .font(FONT_SERIF_REGULAR)
                    .line_height(1.55)
                    .color(pal.txt_primary),
            ]
            .spacing(6),
            11,
        ));
    }

    if !vp.search_hits.is_empty() {
        let mut hits_col = column![text("Знайдені вірші (клік — вставити в тему):")
            .size(11.5)
            .font(FONT_UI_SEMIBOLD)
            .color(pal.txt_muted)]
        .spacing(5);

        for hit in vp.search_hits.iter().take(7) {
            let btn = ui::ghost_btn(
                pal,
                column![
                    text(hit.verse_ref.full_label_uk())
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.accent_solid),
                    text(&hit.text)
                        .size(13.5)
                        .font(FONT_SERIF_REGULAR)
                        .line_height(1.45)
                        .color(pal.txt_primary),
                ]
                .spacing(3),
                [7, 9],
                false,
                Message::EditorInsertVerseHit(hit.verse_ref),
            )
            .width(Length::Fill);

            hits_col = hits_col.push(ui::card(pal, btn, 0, false));
        }
        box_col = box_col.push(hits_col);
    } else if !vp.query.trim().is_empty() && vp.parsed_range.is_none() {
        box_col = box_col.push(
            text("Збігів поки немає — продовжуйте вводити фразу або точну адресу (напр. Пс 83:18).")
                .size(12)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
        );
    }

    ui::card(pal, box_col, 12, true).into()
}

fn view_editor_block<'a>(
    app: &'a App,
    idx: usize,
    total: usize,
    block: &'a EditorBlock,
    pal: &ThemePalette,
) -> Element<'a, Message> {
    let (icon_bytes, type_label) = match block {
        EditorBlock::Heading { .. } => (icons::HEADING, "Підзаголовок"),
        EditorBlock::Paragraph { .. } => (icons::TEXT_ALIGN, "Абзац"),
        EditorBlock::VerseCard { .. } => (icons::BOOK_OPEN, "Картка вірша"),
        EditorBlock::Image { .. } => (icons::IMAGE, "Зображення"),
    };

    let mut controls = row![
        icons::icon(icon_bytes, 12.5, pal.txt_muted),
        text(type_label)
            .size(11.5)
            .font(FONT_UI_SEMIBOLD)
            .color(pal.txt_muted),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    if let EditorBlock::Heading { level, .. } = block {
        for lvl in [1u8, 2, 3] {
            controls = controls.push(ui::secondary_btn(
                pal,
                text(format!("H{lvl}")).size(10.5).font(FONT_UI_SEMIBOLD),
                [2, 6],
                *level == lvl,
                Message::EditorHeadingLevelChanged(idx, lvl),
            ));
        }
    }

    controls = controls.push(Space::new().width(Length::Fill));

    if matches!(block, EditorBlock::VerseCard { .. }) {
        controls = controls.push(ui::pill_link_btn(
            pal,
            text("Змінити вірш").size(11).font(FONT_UI_SEMIBOLD),
            [3, 9],
            Message::EditorOpenVersePicker(Some(idx)),
        ));
    }

    if idx > 0 {
        controls = controls.push(ui::ghost_btn(
            pal,
            icons::icon(icons::CHEVRON_UP, 13.0, pal.txt_secondary),
            [3, 5],
            false,
            Message::EditorMoveBlockUp(idx),
        ));
    }
    if idx + 1 < total {
        controls = controls.push(ui::ghost_btn(
            pal,
            icons::icon(icons::CHEVRON_DOWN, 13.0, pal.txt_secondary),
            [3, 5],
            false,
            Message::EditorMoveBlockDown(idx),
        ));
    }
    controls = controls.push(ui::ghost_btn(
        pal,
        icons::icon(icons::CLOSE, 13.0, pal.status_error),
        [3, 5],
        false,
        Message::EditorRemoveBlock(idx),
    ));

    let inner: Element<'a, Message> = match block {
        EditorBlock::Heading { text: htxt, .. } => ui::input(
            pal,
            "Текст підзаголовка...",
            htxt,
            FONT_SERIF_SEMIBOLD,
            17.0,
            [8, 10],
            move |s| Message::EditorHeadingTextChanged(idx, s),
        )
        .width(Length::Fill)
        .into(),

        EditorBlock::Paragraph { content } => {
            let p_ed = pal.clone();
            text_editor(content)
                .font(FONT_SERIF_REGULAR)
                .size(16)
                .line_height(1.55)
                .padding(10)
                .style(move |_t, s| p_ed.editor_style(s))
                .placeholder("Пишіть думки вільно (згадки віршів на кшталт Ів 3:16 автоматично стануть клікабельними)...")
                .height(Length::Fixed(120.0))
                .on_action(move |action| Message::EditorParagraphAction(idx, action))
                .into()
        }

        EditorBlock::VerseCard {
            range,
            cached_text,
            note,
            ..
        } => column![
            row![ui::pill_link_btn(
                pal,
                row![
                    icons::icon(icons::BOOK_OPEN, 12.0, pal.accent_solid),
                    text(range.full_label_uk())
                        .size(12.5)
                        .font(FONT_UI_SEMIBOLD),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
                [4, 10],
                Message::BibleJumpToRange(*range),
            )],
            text(cached_text)
                .size(15.5)
                .font(FONT_SERIF_REGULAR)
                .line_height(1.55)
                .color(pal.txt_primary),
            ui::input(
                pal,
                "Власна примітка до цього вірша (необов’язково)...",
                note,
                FONT_UI_REGULAR,
                12.5,
                [6, 9],
                move |s| Message::EditorVerseNoteChanged(idx, s),
            )
            .width(Length::Fill),
        ]
        .spacing(8)
        .into(),

        EditorBlock::Image {
            asset_path,
            caption,
        } => {
            let abs = app.vault.resolve_asset_path(asset_path);
            let mut c = column![].spacing(7);
            if abs.exists() {
                c = c.push(
                    container(
                        image(image::Handle::from_path(abs)).height(Length::Fixed(200.0)),
                    )
                    .width(Length::Fill)
                    .center_x(Length::Fill),
                );
            } else {
                c = c.push(
                    text(format!("Файл зображення: {asset_path}"))
                        .size(12)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_muted),
                );
            }
            c = c.push(
                ui::input(
                    pal,
                    "Підпис до зображення (необов’язково)...",
                    caption,
                    FONT_UI_REGULAR,
                    12.5,
                    [7, 10],
                    move |s| Message::EditorImageCaptionChanged(idx, s),
                )
                .width(Length::Fill),
            );
            c.into()
        }
    };

    let card_body = column![controls, inner].spacing(8);
    if matches!(block, EditorBlock::VerseCard { .. }) {
        ui::verse_card(pal, card_body, 12).into()
    } else {
        ui::card(pal, card_body, 12, false).into()
    }
}
