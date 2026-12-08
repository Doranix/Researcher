use iced::widget::{button, container, rule, scrollable, text_input};
use iced::{Element, Font, Length, Padding};

use crate::design::theme::ThemePalette;

pub fn primary_btn<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: [u16; 2],
    msg: M,
) -> button::Button<'a, M> {
    let p = pal.clone();
    button(content)
        .padding(pad)
        .style(move |_t, s| p.primary_btn_style(s))
        .on_press(msg)
}

pub fn secondary_btn<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: [u16; 2],
    active: bool,
    msg: M,
) -> button::Button<'a, M> {
    let p = pal.clone();
    button(content)
        .padding(pad)
        .style(move |_t, s| {
            if active {
                p.active_pill_btn_style(s)
            } else {
                p.secondary_btn_style(s)
            }
        })
        .on_press(msg)
}

pub fn ghost_btn<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: [u16; 2],
    active: bool,
    msg: M,
) -> button::Button<'a, M> {
    let p = pal.clone();
    button(content)
        .padding(pad)
        .style(move |_t, s| {
            if active {
                p.active_pill_btn_style(s)
            } else {
                p.ghost_btn_style(s)
            }
        })
        .on_press(msg)
}

pub fn pill_link_btn<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: [u16; 2],
    msg: M,
) -> button::Button<'a, M> {
    let p = pal.clone();
    button(content)
        .padding(pad)
        .style(move |_t, s| p.pill_link_btn_style(s))
        .on_press(msg)
}

pub fn danger_btn<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: [u16; 2],
    msg: M,
) -> button::Button<'a, M> {
    let p = pal.clone();
    button(content)
        .padding(pad)
        .style(move |_t, s| p.danger_btn_style(s))
        .on_press(msg)
}

pub fn input<'a, M: Clone + 'a>(
    pal: &ThemePalette,
    placeholder: &str,
    value: &str,
    font: Font,
    size: f32,
    pad: [u16; 2],
    on_input: impl Fn(String) -> M + 'a,
) -> text_input::TextInput<'a, M> {
    let p = pal.clone();
    text_input(placeholder, value)
        .on_input(on_input)
        .font(font)
        .size(size)
        .padding(pad)
        .style(move |_t, s| p.input_style(s))
}

pub fn scroll_y<'a, M: 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
) -> scrollable::Scrollable<'a, M> {
    let p = pal.clone();
    scrollable(
        container(content).padding(Padding {
            top: 0.0,
            right: 10.0,
            bottom: 0.0,
            left: 0.0,
        }),
    )
    .direction(ThemePalette::sleek_scrollbar())
    .style(move |_t, s| p.scrollable_style(s))
    .height(Length::Fill)
}

pub fn h_rule<'a>(pal: &ThemePalette) -> rule::Rule<'a> {
    let p = pal.clone();
    rule::horizontal(1).style(move |_| p.rule_style())
}

pub fn card<'a, M: 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: impl Into<Padding>,
    selected: bool,
) -> container::Container<'a, M> {
    let p = pal.clone();
    container(content)
        .width(Length::Fill)
        .padding(pad)
        .style(move |_| p.card_style(selected))
}

pub fn verse_card<'a, M: 'a>(
    pal: &ThemePalette,
    content: impl Into<Element<'a, M>>,
    pad: impl Into<Padding>,
) -> container::Container<'a, M> {
    let p = pal.clone();
    container(content)
        .width(Length::Fill)
        .padding(pad)
        .style(move |_| p.verse_card_style())
}
