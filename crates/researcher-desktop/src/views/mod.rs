pub mod bible_view;
pub mod topic_editor;
pub mod topic_reader;

use iced::widget::{
    button, column, container, horizontal_rule, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Length};
use researcher_core::bible::parse_reference_or_chapter;

use crate::state::{App, MainTab, Message, ResearchPaneTab, TopicSubView};
use crate::theme::{
    canvas_style, card_style, ghost_button, input_style, island_style, pill_button, primary_button,
    secondary_button, warm_banner_style, AppThemeMode, IslandPalette,
};

pub fn view_app(app: &App) -> Element<'_, Message> {
    let p = app.theme_mode.palette();

    let top_island = view_top_bar(app, p);

    let mut root_col = column![top_island].spacing(10);

    // Optional transient status toast bar
    if let Some(msg) = &app.status_message {
        root_col = root_col.push(
            container(
                row![
                    text(msg).size(13).color(p.text_primary),
                    Space::with_width(Length::Fill),
                    button(text("×").size(14))
                        .style(ghost_button(p, false))
                        .padding([2, 8])
                        .on_press(Message::ClearStatus),
                ]
                .align_y(Alignment::Center),
            )
            .style(warm_banner_style(p))
            .padding([6, 12])
            .width(Length::Fill),
        );
    }

    // Island workspace row: [Left Sidebar Island] + [Center Main Island] + [Right Study/Bible Island]
    let mut main_row = row![].spacing(10).height(Length::Fill);

    if app.show_sidebar {
        let sidebar = container(view_sidebar(app, p))
            .style(island_style(p))
            .padding(12)
            .width(Length::Fixed(290.0))
            .height(Length::Fill);
        main_row = main_row.push(sidebar);
    }

    // Center Island
    let center_inner: Element<'_, Message> = match app.main_tab {
        MainTab::Topics => match app.topic_sub_view {
            TopicSubView::Reading => topic_reader::view_topic_reader(app, p),
            TopicSubView::Editing => topic_editor::view_topic_editor(app, p),
            TopicSubView::Evolution => topic_reader::view_topic_evolution(app, p),
        },
        MainTab::Bible => bible_view::view_bible_reader(app, p, false),
    };

    let center_island = container(center_inner)
        .style(island_style(p))
        .padding(14)
        .width(Length::FillPortion(6))
        .height(Length::Fill);
    main_row = main_row.push(center_island);

    // Right Island (wol.jw.org style Research / Split Bible Pane)
    if app.show_right_pane {
        let right_inner = view_right_pane(app, p);
        let right_island = container(right_inner)
            .style(island_style(p))
            .padding(12)
            .width(Length::FillPortion(4))
            .height(Length::Fill);
        main_row = main_row.push(right_island);
    }

    root_col = root_col.push(main_row);

    container(root_col)
        .style(canvas_style(p))
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_top_bar<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let theme_label = match app.theme_mode {
        AppThemeMode::Light => "Темна",
        AppThemeMode::Dark => "Світла",
    };

    let left_controls = row![
        button(text(if app.show_sidebar { "◧" } else { "☰" }).size(14))
            .style(ghost_button(p, app.show_sidebar))
            .padding([6, 10])
            .on_press(Message::ToggleSidebar),
        text("Дослідник").size(18).color(p.text_primary),
        Space::with_width(8),
        button(text(format!("Теми ({})", app.total_topics)).size(13))
            .style(secondary_button(p, app.main_tab == MainTab::Topics))
            .padding([6, 12])
            .on_press(Message::SwitchMainTab(MainTab::Topics)),
        button(text("Біблія").size(13))
            .style(secondary_button(p, app.main_tab == MainTab::Bible))
            .padding([6, 12])
            .on_press(Message::SwitchMainTab(MainTab::Bible)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let right_controls = row![
        button(text("+ Розкрити тему").size(13))
            .style(primary_button(p))
            .padding([7, 14])
            .on_press(Message::StartNewTopic),
        button(text("🎲 Випадкова").size(13))
            .style(secondary_button(p, false))
            .padding([6, 11])
            .on_press(Message::OpenRandomTopic),
        button(text(if app.show_right_pane { "Сховати панель" } else { "Панель Біблії" }).size(12))
            .style(secondary_button(p, app.show_right_pane))
            .padding([6, 10])
            .on_press(Message::ToggleRightPane),
        button(text("Імпорт .jwpub").size(12))
            .style(ghost_button(p, false))
            .padding([6, 9])
            .on_press(Message::ImportJwpubDialog),
        button(text(theme_label).size(12))
            .style(ghost_button(p, false))
            .padding([6, 9])
            .on_press(Message::ToggleTheme),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    container(
        row![left_controls, Space::with_width(Length::Fill), right_controls]
            .align_y(Alignment::Center),
    )
    .style(island_style(p))
    .padding([8, 12])
    .width(Length::Fill)
    .into()
}

fn view_sidebar<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    let search_input = text_input("Пошук тем або вірша (Ів 3:16)...", &app.search_query)
        .style(input_style(p))
        .size(13)
        .padding([8, 10])
        .on_input(Message::SidebarSearchChanged);

    let mut top = column![search_input].spacing(8);

    // If user typed a Bible reference in sidebar search, offer instant jump to Bible!
    if !app.search_query.trim().is_empty() {
        if let Some(range) = parse_reference_or_chapter(&app.search_query) {
            top = top.push(
                button(text(format!("📖 Відкрити {} у Біблії", range.short_label_uk())).size(12))
                    .style(pill_button(p))
                    .width(Length::Fill)
                    .padding([6, 10])
                    .on_press(Message::BibleJumpToRange(range)),
            );
        }
    }

    let count_label = if app.search_query.trim().is_empty() {
        format!("Усі теми ({})", app.total_topics)
    } else {
        format!("Знайдено: {}", app.topic_hits.len())
    };
    top = top.push(text(count_label).size(11).color(p.text_muted));

    let active_id = app.active_topic.as_ref().map(|t| t.id);

    let mut list = column![].spacing(6);
    if app.topic_hits.is_empty() {
        let empty_msg = if app.total_topics == 0 {
            "Тем ще немає.\nНатисни «+ Розкрити тему» зверху!"
        } else {
            "Нічого не знайдено за цим запитом."
        };
        list = list.push(
            container(text(empty_msg).size(13).color(p.text_muted))
                .padding([16, 6]),
        );
    } else {
        for hit in app.topic_hits.iter().take(120) {
            let is_active =
                app.main_tab == MainTab::Topics && active_id == Some(hit.summary.id);

            let mut meta = row![
                text(format!("📖 {}", hit.summary.verse_count))
                    .size(11)
                    .color(p.text_muted),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            if !hit.match_reason.is_empty() {
                meta = meta.push(text(&hit.match_reason).size(10).color(p.warm_accent));
            }

            let mut item_col = column![
                text(&hit.summary.title)
                    .size(13)
                    .color(if is_active { p.accent } else { p.text_primary }),
            ]
            .spacing(3);

            if !hit.summary.excerpt.is_empty() {
                item_col = item_col.push(
                    text(&hit.summary.excerpt)
                        .size(11)
                        .color(p.text_secondary),
                );
            }
            item_col = item_col.push(meta);

            let btn = button(item_col)
                .style(ghost_button(p, is_active))
                .width(Length::Fill)
                .padding([8, 9])
                .on_press(Message::SelectTopic(hit.summary.id));

            list = list.push(container(btn).style(card_style(p)).width(Length::Fill));
        }

        if app.topic_hits.len() > 120 {
            list = list.push(
                text(format!(
                    "Показано 120 з {}. Уточніть пошук для миттєвого переходу.",
                    app.topic_hits.len()
                ))
                .size(11)
                .color(p.text_muted),
            );
        }
    }

    column![top, horizontal_rule(1), scrollable(list).height(Length::Fill)]
        .spacing(8)
        .height(Length::Fill)
        .into()
}

fn view_right_pane<'a>(app: &'a App, p: IslandPalette) -> Element<'a, Message> {
    // When center is Bible -> right pane is dedicated Research Pane (wol.jw.org style).
    // When center is Topics -> right pane lets user toggle between Split Bible Reader & Verse Research Pane.
    if app.main_tab == MainTab::Bible {
        return column![
            row![
                text("Панель дослідження").size(15).color(p.text_primary),
                Space::with_width(Length::Fill),
                text("Вірш ↔ Теми · Примітки").size(11).color(p.text_muted),
            ]
            .align_y(Alignment::Center),
            horizontal_rule(1),
            bible_view::view_verse_research_pane(app, p),
        ]
        .spacing(8)
        .height(Length::Fill)
        .into();
    }

    let tabs = row![
        button(text("Біблія").size(12))
            .style(secondary_button(
                p,
                app.right_pane_tab == ResearchPaneTab::BibleReader
            ))
            .padding([5, 11])
            .on_press(Message::SetRightPaneTab(ResearchPaneTab::BibleReader)),
        button(text("Дослідження вірша").size(12))
            .style(secondary_button(
                p,
                app.right_pane_tab == ResearchPaneTab::StudyAndLinks
            ))
            .padding([5, 11])
            .on_press(Message::SetRightPaneTab(ResearchPaneTab::StudyAndLinks)),
    ]
    .spacing(6);

    let inner = match app.right_pane_tab {
        ResearchPaneTab::BibleReader => bible_view::view_bible_reader(app, p, true),
        ResearchPaneTab::StudyAndLinks => bible_view::view_verse_research_pane(app, p),
    };

    column![tabs, horizontal_rule(1), inner]
        .spacing(8)
        .height(Length::Fill)
        .into()
}
