use iced::widget::{button, container, text_editor, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};
use researcher_core::bible::BookGroup;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy)]
pub struct IslandPalette {
    pub canvas_bg: Color,
    pub island_bg: Color,
    pub island_elevated: Color,
    pub card_bg: Color,
    pub verse_card_bg: Color,
    pub verse_card_border: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_soft: Color,
    pub accent_text: Color,
    pub warm_accent: Color,
    pub warm_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub success: Color,
    pub shadow_color: Color,
}

impl AppThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub fn palette(self) -> IslandPalette {
        match self {
            // Calm parchment / deep slate-teal island palette (easy to tweak & experiment)
            Self::Light => IslandPalette {
                canvas_bg: Color::from_rgb8(0xEB, 0xEE, 0xF3),
                island_bg: Color::from_rgb8(0xFA, 0xFB, 0xFD),
                island_elevated: Color::from_rgb8(0xFF, 0xFF, 0xFF),
                card_bg: Color::from_rgb8(0xF3, 0xF5, 0xF9),
                verse_card_bg: Color::from_rgb8(0xF2, 0xF6, 0xFA),
                verse_card_border: Color::from_rgb8(0x2F, 0x6F, 0x9F),
                border: Color::from_rgb8(0xD8, 0xDF, 0xE8),
                border_subtle: Color::from_rgb8(0xE6, 0xEB, 0xF2),
                text_primary: Color::from_rgb8(0x1B, 0x22, 0x2C),
                text_secondary: Color::from_rgb8(0x46, 0x52, 0x63),
                text_muted: Color::from_rgb8(0x73, 0x80, 0x92),
                accent: Color::from_rgb8(0x2B, 0x68, 0x99),
                accent_hover: Color::from_rgb8(0x22, 0x55, 0x7E),
                accent_soft: Color::from_rgb8(0xDF, 0xEC, 0xF7),
                accent_text: Color::from_rgb8(0xFF, 0xFF, 0xFF),
                warm_accent: Color::from_rgb8(0x9A, 0x67, 0x28),
                warm_soft: Color::from_rgb8(0xF8, 0xF1, 0xE3),
                danger: Color::from_rgb8(0xC0, 0x39, 0x2B),
                danger_soft: Color::from_rgb8(0xFB, 0xEB, 0xE9),
                success: Color::from_rgb8(0x2B, 0x7A, 0x4B),
                shadow_color: Color::from_rgba8(0x16, 0x24, 0x36, 0.06),
            },
            // Deep graphite / warm sapphire island palette
            Self::Dark => IslandPalette {
                canvas_bg: Color::from_rgb8(0x12, 0x15, 0x1B),
                island_bg: Color::from_rgb8(0x1B, 0x20, 0x29),
                island_elevated: Color::from_rgb8(0x22, 0x28, 0x34),
                card_bg: Color::from_rgb8(0x24, 0x2B, 0x37),
                verse_card_bg: Color::from_rgb8(0x1F, 0x2A, 0x38),
                verse_card_border: Color::from_rgb8(0x5A, 0x9F, 0xD4),
                border: Color::from_rgb8(0x31, 0x3A, 0x4A),
                border_subtle: Color::from_rgb8(0x28, 0x30, 0x3E),
                text_primary: Color::from_rgb8(0xEA, 0xEF, 0xF6),
                text_secondary: Color::from_rgb8(0xB4, 0xBF, 0xCE),
                text_muted: Color::from_rgb8(0x7F, 0x8C, 0x9F),
                accent: Color::from_rgb8(0x52, 0x99, 0xD3),
                accent_hover: Color::from_rgb8(0x69, 0xAC, 0xE2),
                accent_soft: Color::from_rgb8(0x22, 0x36, 0x4A),
                accent_text: Color::from_rgb8(0x0E, 0x14, 0x1C),
                warm_accent: Color::from_rgb8(0xE0, 0xA8, 0x5C),
                warm_soft: Color::from_rgb8(0x34, 0x2A, 0x1D),
                danger: Color::from_rgb8(0xE0, 0x62, 0x58),
                danger_soft: Color::from_rgb8(0x3A, 0x21, 0x22),
                success: Color::from_rgb8(0x52, 0xB7, 0x7A),
                shadow_color: Color::from_rgba8(0x00, 0x00, 0x00, 0.28),
            },
        }
    }

    pub fn iced_theme(self) -> Theme {
        let p = self.palette();
        Theme::custom(
            match self {
                Self::Light => "Дослідник (Світла)".to_string(),
                Self::Dark => "Дослідник (Темна)".to_string(),
            },
            iced::theme::Palette {
                background: p.canvas_bg,
                text: p.text_primary,
                primary: p.accent,
                success: p.success,
                danger: p.danger,
            },
        )
    }

    /// Distinctive JW Library-inspired color coding for the 8 Bible book groups.
    pub fn book_group_color(self, group: BookGroup) -> Color {
        match self {
            Self::Light => match group {
                BookGroup::Pentateuch => Color::from_rgb8(0x4F, 0x6D, 0x9A),
                BookGroup::Historical => Color::from_rgb8(0x5B, 0x7D, 0x6E),
                BookGroup::Poetic => Color::from_rgb8(0x88, 0x66, 0x8F),
                BookGroup::MajorProphets => Color::from_rgb8(0x9E, 0x68, 0x49),
                BookGroup::MinorProphets => Color::from_rgb8(0xA6, 0x7C, 0x4B),
                BookGroup::GospelsActs => Color::from_rgb8(0x2F, 0x6F, 0x9F),
                BookGroup::Letters => Color::from_rgb8(0x46, 0x7A, 0x85),
                BookGroup::Revelation => Color::from_rgb8(0x7B, 0x52, 0x7A),
            },
            Self::Dark => match group {
                BookGroup::Pentateuch => Color::from_rgb8(0x36, 0x4E, 0x73),
                BookGroup::Historical => Color::from_rgb8(0x37, 0x57, 0x4A),
                BookGroup::Poetic => Color::from_rgb8(0x5D, 0x42, 0x64),
                BookGroup::MajorProphets => Color::from_rgb8(0x72, 0x47, 0x31),
                BookGroup::MinorProphets => Color::from_rgb8(0x76, 0x57, 0x33),
                BookGroup::GospelsActs => Color::from_rgb8(0x24, 0x53, 0x78),
                BookGroup::Letters => Color::from_rgb8(0x2C, 0x58, 0x62),
                BookGroup::Revelation => Color::from_rgb8(0x5C, 0x38, 0x5B),
            },
        }
    }
}

pub fn canvas_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.canvas_bg)),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn island_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.island_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_subtle,
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: Shadow {
            color: p.shadow_color,
            offset: Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
    }
}

pub fn card_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.card_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_subtle,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn elevated_card_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.island_elevated)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn verse_card_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.verse_card_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.verse_card_border,
            width: 1.5,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn warm_banner_style(p: IslandPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.warm_soft)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.warm_accent,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button(p: IslandPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.accent_text,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 9.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn secondary_button(
    p: IslandPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            p.accent_soft
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.card_bg,
                _ => p.island_elevated,
            }
        };
        let border_color = if active { p.accent } else { p.border };
        let txt = if active { p.accent } else { p.text_primary };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: txt,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn ghost_button(
    p: IslandPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            Some(Background::Color(p.accent_soft))
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => {
                    Some(Background::Color(p.card_bg))
                }
                _ => None,
            }
        };
        button::Style {
            background: bg,
            text_color: if active { p.accent } else { p.text_secondary },
            border: Border {
                color: if active { p.accent } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn pill_button(p: IslandPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent,
            _ => p.accent_soft,
        };
        let txt = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_text,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: txt,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 14.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn danger_button(p: IslandPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.danger,
            _ => p.danger_soft,
        };
        let txt = match status {
            button::Status::Hovered | button::Status::Pressed => Color::WHITE,
            _ => p.danger,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: txt,
            border: Border {
                color: p.danger,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn book_tile_button(
    base: Color,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let mut bg = base;
        if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            bg.a = 0.85;
        }
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: Color::WHITE,
            border: Border {
                color: if selected {
                    Color::WHITE
                } else {
                    Color::TRANSPARENT
                },
                width: if selected { 2.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn input_style(p: IslandPalette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_color = match status {
            text_input::Status::Focused => p.accent,
            text_input::Status::Hovered => p.text_muted,
            _ => p.border,
        };
        text_input::Style {
            background: Background::Color(p.island_elevated),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_soft,
        }
    }
}

pub fn editor_style(
    p: IslandPalette,
) -> impl Fn(&Theme, text_editor::Status) -> text_editor::Style {
    move |_, status| {
        let border_color = match status {
            text_editor::Status::Focused => p.accent,
            text_editor::Status::Hovered => p.text_muted,
            _ => p.border,
        };
        text_editor::Style {
            background: Background::Color(p.island_elevated),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 9.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_soft,
        }
    }
}
