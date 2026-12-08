use iced::mouse;
use iced::widget::{button, column, container, mouse_area, row, Space};
use iced::window::Direction;
use iced::{Alignment, Element, Length};

use crate::design::icons;
use crate::design::theme::ThemePalette;

/// Custom frameless top titlebar island (Journal-Master & PM style):
/// left controls + draggable center + right controls & native-feeling SVG window buttons.
pub fn titlebar_island<'a, Message: Clone + 'a>(
    pal: &ThemePalette,
    left_slot: Element<'a, Message>,
    right_slot: Element<'a, Message>,
    on_drag: Message,
    on_minimize: Message,
    on_toggle_maximize: Message,
    on_close: Message,
) -> Element<'a, Message> {
    let p_bar = pal.clone();
    let p_min = pal.clone();
    let p_max = pal.clone();
    let p_close = pal.clone();

    let drag_zone = mouse_area(
        Space::new()
            .width(Length::Fill)
            .height(Length::Fixed(34.0)),
    )
    .on_press(on_drag);

    let win_controls = row![
        button(icons::icon(icons::MINIMIZE, 12.0, pal.txt_secondary))
            .width(30)
            .height(28)
            .style(move |_t, s| p_min.ghost_btn_style(s))
            .on_press(on_minimize),
        button(icons::icon(icons::MAXIMIZE, 11.0, pal.txt_secondary))
            .width(30)
            .height(28)
            .style(move |_t, s| p_max.ghost_btn_style(s))
            .on_press(on_toggle_maximize),
        button(icons::icon(icons::CLOSE, 12.0, pal.txt_secondary))
            .width(30)
            .height(28)
            .style(move |_t, s| match s {
                button::Status::Hovered | button::Status::Pressed => p_close.danger_btn_style(s),
                _ => p_close.ghost_btn_style(s),
            })
            .on_press(on_close),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    container(
        row![left_slot, drag_zone, right_slot, win_controls]
            .align_y(Alignment::Center)
            .spacing(8),
    )
    .width(Length::Fill)
    .height(Length::Fixed(44.0))
    .padding([0, 8])
    .style(move |_| p_bar.island_style())
    .into()
}

/// Transparent 5px perimeter overlay enabling native OS edge/corner resizing for frameless windows.
pub fn resize_overlay<'a, Message: Clone + 'a>(
    on_resize: impl Fn(Direction) -> Message,
) -> Element<'a, Message> {
    let edge = 5.0;
    let corner = 10.0;

    let zone = |w: Length, h: Length, dir: Direction, cursor: mouse::Interaction| {
        mouse_area(Space::new().width(w).height(h))
            .interaction(cursor)
            .on_press(on_resize(dir))
    };

    let top_row = row![
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::NorthWest,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
        zone(
            Length::Fill,
            Length::Fixed(edge),
            Direction::North,
            mouse::Interaction::ResizingVertically,
        ),
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::NorthEast,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
    ];

    let mid_row = row![
        zone(
            Length::Fixed(edge),
            Length::Fill,
            Direction::West,
            mouse::Interaction::ResizingHorizontally,
        ),
        Space::new().width(Length::Fill).height(Length::Fill),
        zone(
            Length::Fixed(edge),
            Length::Fill,
            Direction::East,
            mouse::Interaction::ResizingHorizontally,
        ),
    ]
    .height(Length::Fill);

    let bottom_row = row![
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::SouthWest,
            mouse::Interaction::ResizingDiagonallyUp,
        ),
        zone(
            Length::Fill,
            Length::Fixed(edge),
            Direction::South,
            mouse::Interaction::ResizingVertically,
        ),
        zone(
            Length::Fixed(corner),
            Length::Fixed(edge),
            Direction::SouthEast,
            mouse::Interaction::ResizingDiagonallyDown,
        ),
    ];

    column![top_row, mid_row, bottom_row]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
