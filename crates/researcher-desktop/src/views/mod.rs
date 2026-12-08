pub mod bible_view;
pub mod topic_editor;
pub mod topic_reader;

use iced::widget::{
    button, canvas, column, container, mouse_area, row, stack, text, Space,
};
use iced::{Alignment, Element, Length, Padding};
use researcher_core::bible::parse_reference_or_chapter;

use crate::design::canvas_bg::AtmosphericBg;
use crate::design::fonts::{FONT_SERIF_SEMIBOLD, FONT_UI_REGULAR, FONT_UI_SEMIBOLD};
use crate::design::icons;
use crate::design::reticle::reticle;
use crate::design::theme::{ThemeMode, ThemePalette};
use crate::design::ui_kit as ui;
use crate::design::window_frame::{resize_overlay, titlebar_island};
use crate::state::{App, MainTab, Message, ResearchPaneTab, TopicSubView};

pub fn view_app(app: &App) -> Element<'_, Message> {
    let pal = &app.palette;

    // Layer 0: Cached GPU Atmospheric Gradient Background (Journal-Master style)
    let bg_layer: Element<'_, Message> = canvas(AtmosphericBg {
        mode: app.theme_mode,
        cache: &app.bg_cache,
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into();

    // Layer 1: Floating Islands Shell (10px outer margin, 10px island gaps)
    let top_island = view_titlebar(app, pal);

    let mut main_row = row![].spacing(10).height(Length::Fill);

    if app.show_sidebar {
        let p_side = pal.clone();
        let sidebar = container(view_sidebar(app, pal))
            .style(move |_| p_side.island_style())
            .padding(12)
            .width(Length::Fixed(300.0))
            .height(Length::Fill);
        main_row = main_row.push(sidebar);
    }

    let center_inner: Element<'_, Message> = match app.main_tab {
        MainTab::Topics => match app.topic_sub_view {
            TopicSubView::Reading => topic_reader::view_topic_reader(app, pal),
            TopicSubView::Editing => topic_editor::view_topic_editor(app, pal),
            TopicSubView::Evolution => topic_reader::view_topic_evolution(app, pal),
        },
        MainTab::Bible => bible_view::view_bible_reader(app, pal, false),
    };

    let p_center = pal.clone();
    let center_island = container(center_inner)
        .style(move |_| p_center.island_style())
        .padding(14)
        .width(Length::FillPortion(6))
        .height(Length::Fill);
    main_row = main_row.push(center_island);

    if app.show_right_pane {
        let p_right = pal.clone();
        let right_island = container(view_right_pane(app, pal))
            .style(move |_| p_right.island_style())
            .padding(12)
            .width(Length::FillPortion(4))
            .height(Length::Fill);
        main_row = main_row.push(right_island);
    }

    let shell = container(column![top_island, main_row].spacing(10))
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill);

    let mut layers: Vec<Element<'_, Message>> = vec![bg_layer, shell.into()];

    // Layer 2: Dropdown App Menu overlay (anchored top-left under menu button)
    if app.menu_open {
        layers.push(view_app_menu_overlay(app, pal));
    }

    // Layer 3: Floating bottom-right toast banner (Journal-Master & PM pattern)
    if let Some(msg) = &app.status_message {
        layers.push(view_toast_overlay(pal, msg));
    }

    // Layer 4: Frameless 8-direction window resize edges
    layers.push(resize_overlay(Message::DragResize));

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_titlebar<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let menu_btn = reticle(
        ui::ghost_btn(
            pal,
            icons::icon(
                icons::MENU,
                16.0,
                if app.menu_open {
                    pal.accent_solid
                } else {
                    pal.txt_primary
                },
            ),
            [6, 9],
            app.menu_open,
            Message::ToggleMenu,
        ),
        pal.accent_solid,
    );

    let sidebar_btn = reticle(
        ui::ghost_btn(
            pal,
            icons::icon(
                icons::SIDEBAR,
                15.0,
                if app.show_sidebar {
                    pal.accent_solid
                } else {
                    pal.txt_secondary
                },
            ),
            [6, 8],
            app.show_sidebar,
            Message::ToggleSidebar,
        ),
        pal.accent_solid,
    );

    let brand = row![
        icons::icon(icons::COMPASS_MARK, 17.0, pal.accent_solid),
        text("Дослідник")
            .size(15)
            .font(FONT_SERIF_SEMIBOLD)
            .color(pal.txt_primary),
    ]
    .spacing(7)
    .align_y(Alignment::Center);

    let topics_tab = reticle(
        ui::secondary_btn(
            pal,
            row![
                icons::icon(
                    icons::LAYERS,
                    13.0,
                    if app.main_tab == MainTab::Topics {
                        pal.accent_solid
                    } else {
                        pal.txt_secondary
                    },
                ),
                text(format!("Теми ({})", app.total_topics))
                    .size(12.5)
                    .font(FONT_UI_SEMIBOLD),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            [5, 11],
            app.main_tab == MainTab::Topics,
            Message::SwitchMainTab(MainTab::Topics),
        ),
        pal.accent_solid,
    );

    let bible_tab = reticle(
        ui::secondary_btn(
            pal,
            row![
                icons::icon(
                    icons::BOOK_OPEN,
                    13.0,
                    if app.main_tab == MainTab::Bible {
                        pal.accent_solid
                    } else {
                        pal.txt_secondary
                    },
                ),
                text("Біблія").size(12.5).font(FONT_UI_SEMIBOLD),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            [5, 11],
            app.main_tab == MainTab::Bible,
            Message::SwitchMainTab(MainTab::Bible),
        ),
        pal.accent_solid,
    );

    let left_slot = row![
        menu_btn,
        sidebar_btn,
        Space::new().width(4),
        brand,
        Space::new().width(8),
        topics_tab,
        bible_tab,
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into();

    let new_topic_btn = reticle(
        ui::primary_btn(
            pal,
            row![
                icons::icon(icons::PLUS, 14.0, pal.txt_inverse),
                text("Розкрити тему")
                    .size(12.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_inverse),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [6, 12],
            Message::StartNewTopic,
        ),
        pal.accent_solid,
    );

    let random_btn = reticle(
        ui::secondary_btn(
            pal,
            row![
                icons::icon(icons::SHUFFLE, 13.0, pal.accent_solid),
                text("Випадкова").size(12.5).font(FONT_UI_REGULAR),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            [5, 10],
            false,
            Message::OpenRandomTopic,
        ),
        pal.accent_solid,
    );

    let pane_btn = reticle(
        ui::secondary_btn(
            pal,
            row![
                icons::icon(
                    icons::PANEL_RIGHT,
                    13.0,
                    if app.show_right_pane {
                        pal.accent_solid
                    } else {
                        pal.txt_secondary
                    },
                ),
                text(if app.show_right_pane {
                    "Панель"
                } else {
                    "Біблія"
                })
                .size(12)
                .font(FONT_UI_REGULAR),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [5, 9],
            app.show_right_pane,
            Message::ToggleRightPane,
        ),
        pal.accent_solid,
    );

    let theme_icon = match app.theme_mode {
        ThemeMode::Evening => icons::SUNSET,
        ThemeMode::Night => icons::MOON,
    };
    let theme_btn = reticle(
        ui::ghost_btn(
            pal,
            row![
                icons::icon(theme_icon, 14.0, pal.accent_solid),
                text(app.theme_mode.label_uk())
                    .size(12)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_secondary),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            [5, 8],
            false,
            Message::ToggleTheme,
        ),
        pal.accent_solid,
    );

    let right_slot = row![new_topic_btn, random_btn, pane_btn, theme_btn]
        .spacing(6)
        .align_y(Alignment::Center)
        .into();

    titlebar_island(
        pal,
        left_slot,
        right_slot,
        Message::TitlebarPressed,
        Message::MinimizeWindow,
        Message::ToggleMaximize,
        Message::CloseWindow,
    )
}

fn view_sidebar<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let search_bar = row![
        icons::icon(icons::SEARCH, 14.0, pal.txt_muted),
        ui::input(
            pal,
            "Пошук тем або вірша (Ів 3:16)...",
            &app.search_query,
            FONT_UI_REGULAR,
            13.0,
            [7, 9],
            Message::SidebarSearchChanged,
        )
        .width(Length::Fill),
    ]
    .spacing(7)
    .align_y(Alignment::Center);

    let mut top = column![search_bar].spacing(8);

    if !app.search_query.trim().is_empty() {
        if let Some(range) = parse_reference_or_chapter(&app.search_query) {
            top = top.push(
                ui::pill_link_btn(
                    pal,
                    row![
                        icons::icon(icons::BOOK_OPEN, 13.0, pal.accent_solid),
                        text(format!("Відкрити {} у Біблії", range.short_label_uk()))
                            .size(12)
                            .font(FONT_UI_SEMIBOLD),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    [6, 10],
                    Message::BibleJumpToRange(range),
                )
                .width(Length::Fill),
            );
        }
    }

    let count_label = if app.search_query.trim().is_empty() {
        format!("Усі теми · {}", app.total_topics)
    } else {
        format!("Знайдено · {}", app.topic_hits.len())
    };
    top = top.push(
        text(count_label)
            .size(11.5)
            .font(FONT_UI_SEMIBOLD)
            .color(pal.txt_muted),
    );

    let active_id = app.active_topic.as_ref().map(|t| t.id);

    let mut list = column![].spacing(7);
    if app.topic_hits.is_empty() {
        let empty_msg = if app.total_topics == 0 {
            "Тем ще немає.\nНатисни «Розкрити тему» зверху, щоб створити перше дослідження."
        } else {
            "Нічого не знайдено за цим запитом."
        };
        list = list.push(
            ui::card(
                pal,
                text(empty_msg)
                    .size(13)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_secondary),
                12,
                false,
            ),
        );
    } else {
        for hit in app.topic_hits.iter().take(120) {
            let is_active =
                app.main_tab == MainTab::Topics && active_id == Some(hit.summary.id);

            let mut meta = row![
                icons::icon(icons::BOOK_OPEN, 11.5, pal.txt_muted),
                text(hit.summary.verse_count.to_string())
                    .size(11)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_muted),
            ]
            .spacing(5)
            .align_y(Alignment::Center);

            if !hit.match_reason.is_empty() {
                meta = meta.push(
                    text(&hit.match_reason)
                        .size(10.5)
                        .font(FONT_UI_SEMIBOLD)
                        .color(pal.warm_accent),
                );
            }

            let mut item_col = column![
                text(&hit.summary.title)
                    .size(13.5)
                    .font(FONT_SERIF_SEMIBOLD)
                    .color(if is_active {
                        pal.accent_solid
                    } else {
                        pal.txt_primary
                    }),
            ]
            .spacing(4);

            if !hit.summary.excerpt.is_empty() {
                item_col = item_col.push(
                    text(&hit.summary.excerpt)
                        .size(11.5)
                        .font(FONT_UI_REGULAR)
                        .color(pal.txt_secondary),
                );
            }
            item_col = item_col.push(meta);

            let p_btn = pal.clone();
            let card_btn = reticle(
                button(item_col)
                    .style(move |_t, status| {
                        if is_active {
                            let mut s = p_btn.active_pill_btn_style(status);
                            s.background = Some(iced::Background::Gradient(p_btn.bg_card_selected));
                            s.border.radius = iced::border::Radius::new(10.0);
                            s
                        } else {
                            let mut s = p_btn.ghost_btn_style(status);
                            s.background = Some(iced::Background::Gradient(p_btn.bg_card));
                            s.border.color = p_btn.border_subtle;
                            s.border.width = 1.0;
                            s.border.radius = iced::border::Radius::new(10.0);
                            s
                        }
                    })
                    .width(Length::Fill)
                    .padding([9, 11])
                    .on_press(Message::SelectTopic(hit.summary.id)),
                pal.accent_solid,
            );

            list = list.push(card_btn);
        }

        if app.topic_hits.len() > 120 {
            list = list.push(
                text(format!(
                    "Показано 120 з {}. Уточніть пошук для миттєвого переходу.",
                    app.topic_hits.len()
                ))
                .size(11)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_muted),
            );
        }
    }

    column![top, ui::h_rule(pal), ui::scroll_y(pal, list)]
        .spacing(10)
        .height(Length::Fill)
        .into()
}

fn view_right_pane<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    if app.main_tab == MainTab::Bible {
        return column![
            row![
                icons::icon(icons::SPARKLE, 14.0, pal.accent_solid),
                text("Панель дослідження")
                    .size(14.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_primary),
                Space::new().width(Length::Fill),
                text("Теми · Примітки · Посилання")
                    .size(11)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_muted),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
            ui::h_rule(pal),
            bible_view::view_verse_research_pane(app, pal),
        ]
        .spacing(9)
        .height(Length::Fill)
        .into();
    }

    let tabs = row![
        reticle(
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(
                        icons::BOOK_OPEN,
                        13.0,
                        if app.right_pane_tab == ResearchPaneTab::BibleReader {
                            pal.accent_solid
                        } else {
                            pal.txt_secondary
                        },
                    ),
                    text("Біблія").size(12).font(FONT_UI_SEMIBOLD),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [5, 11],
                app.right_pane_tab == ResearchPaneTab::BibleReader,
                Message::SetRightPaneTab(ResearchPaneTab::BibleReader),
            ),
            pal.accent_solid,
        ),
        reticle(
            ui::secondary_btn(
                pal,
                row![
                    icons::icon(
                        icons::SPARKLE,
                        13.0,
                        if app.right_pane_tab == ResearchPaneTab::StudyAndLinks {
                            pal.accent_solid
                        } else {
                            pal.txt_secondary
                        },
                    ),
                    text("Дослідження вірша").size(12).font(FONT_UI_SEMIBOLD),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                [5, 11],
                app.right_pane_tab == ResearchPaneTab::StudyAndLinks,
                Message::SetRightPaneTab(ResearchPaneTab::StudyAndLinks),
            ),
            pal.accent_solid,
        ),
    ]
    .spacing(6);

    let inner = match app.right_pane_tab {
        ResearchPaneTab::BibleReader => bible_view::view_bible_reader(app, pal, true),
        ResearchPaneTab::StudyAndLinks => bible_view::view_verse_research_pane(app, pal),
    };

    column![tabs, ui::h_rule(pal), inner]
        .spacing(9)
        .height(Length::Fill)
        .into()
}

/// Anchored dropdown app menu (Journal-Master & PM stack overlay pattern)
fn view_app_menu_overlay<'a>(app: &'a App, pal: &ThemePalette) -> Element<'a, Message> {
    let p_card = pal.clone();

    let mut theme_row = row![].spacing(6);
    for mode in [ThemeMode::Evening, ThemeMode::Night] {
        let is_cur = app.theme_mode == mode;
        let ic = match mode {
            ThemeMode::Evening => icons::SUNSET,
            ThemeMode::Night => icons::MOON,
        };
        theme_row = theme_row.push(
            reticle(
                ui::secondary_btn(
                    pal,
                    row![
                        icons::icon(
                            ic,
                            14.0,
                            if is_cur {
                                pal.accent_solid
                            } else {
                                pal.txt_secondary
                            },
                        ),
                        text(mode.label_uk()).size(12.5).font(FONT_UI_SEMIBOLD),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    [7, 10],
                    is_cur,
                    Message::SetThemeMode(mode),
                )
                .width(Length::Fill),
                pal.accent_solid,
            ),
        );
    }

    let menu_card = mouse_area(
        container(
            column![
                text("Тема оформлення")
                    .size(11.5)
                    .font(FONT_UI_SEMIBOLD)
                    .color(pal.txt_muted),
                theme_row,
                text(app.theme_mode.subtitle_uk())
                    .size(11)
                    .font(FONT_UI_REGULAR)
                    .color(pal.txt_secondary),
                ui::h_rule(pal),
                ui::ghost_btn(
                    pal,
                    row![
                        icons::icon(icons::IMPORT, 14.0, pal.accent_solid),
                        text("Імпортувати переклад (.jwpub)")
                            .size(12.5)
                            .font(FONT_UI_REGULAR),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    [7, 10],
                    false,
                    Message::ImportJwpubDialog,
                )
                .width(Length::Fill),
                ui::ghost_btn(
                    pal,
                    row![
                        icons::icon(icons::REFRESH, 14.0, pal.txt_secondary),
                        text("Перебудувати локальний індекс")
                            .size(12.5)
                            .font(FONT_UI_REGULAR),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    [7, 10],
                    false,
                    Message::RebuildIndex,
                )
                .width(Length::Fill),
            ]
            .spacing(8),
        )
        .width(Length::Fixed(275.0))
        .padding(12)
        .style(move |_| p_card.island_alt_style()),
    )
    .on_press(Message::Noop);

    mouse_area(
        container(menu_card)
            .padding(Padding {
                top: 60.0,
                right: 14.0,
                bottom: 14.0,
                left: 14.0,
            })
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::CloseOverlays)
    .into()
}

/// Floating bottom-right toast notification (Journal-Master & PM pattern)
fn view_toast_overlay<'a>(pal: &ThemePalette, msg: &'a str) -> Element<'a, Message> {
    let p_card = pal.clone();
    let toast = container(
        row![
            icons::icon(icons::SPARKLE, 14.0, pal.accent_solid),
            text(msg)
                .size(12.5)
                .font(FONT_UI_REGULAR)
                .color(pal.txt_primary),
            ui::ghost_btn(
                pal,
                icons::icon(icons::CLOSE, 12.0, pal.txt_secondary),
                [3, 5],
                false,
                Message::ClearStatus,
            ),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([9, 14])
    .style(move |_| p_card.island_alt_style());

    column![
        Space::new().height(Length::Fill),
        row![Space::new().width(Length::Fill), toast].padding(Padding {
            top: 0.0,
            right: 20.0,
            bottom: 20.0,
            left: 20.0,
        }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
