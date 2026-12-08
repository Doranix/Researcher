use iced::border::{self, Radius};
use iced::gradient::{self, Gradient};
use iced::theme::Palette;
use iced::widget::{
    button, checkbox, container, overlay::menu, pick_list, rule, scrollable, text_editor,
    text_input,
};
use iced::{Background, Border, Color, Degrees, Shadow, Theme, Vector};
use researcher_core::bible::BookGroup;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    Evening,
    Night,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Evening => Self::Night,
            Self::Night => Self::Evening,
        }
    }

    pub fn label_uk(self) -> &'static str {
        match self {
            Self::Evening => "Вечірня",
            Self::Night => "Нічна",
        }
    }

    pub fn subtitle_uk(self) -> &'static str {
        match self {
            Self::Evening => "Океанічний бриз і захід сонця",
            Self::Night => "Темрява над океаном у місячному світлі",
        }
    }
}

const fn rgb(hex: u32) -> Color {
    Color::from_rgb(
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    )
}

const fn rgba(hex: u32, a: f32) -> Color {
    Color::from_rgba(
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
        a,
    )
}

fn lin_grad(angle_deg: f32, stops: &[(f32, Color)]) -> Gradient {
    let mut g = gradient::Linear::new(Degrees(angle_deg));
    for &(offset, color) in stops {
        g = g.add_stop(offset, color);
    }
    Gradient::Linear(g)
}

#[derive(Clone, Debug)]
pub struct ThemePalette {
    pub mode: ThemeMode,
    pub canvas_stops: Vec<(f32, Color)>,
    pub glow_primary: (f32, f32, f32, Color),
    pub glow_secondary: Option<(f32, f32, f32, Color)>,
    pub bg_island: Gradient,
    pub bg_island_alt: Gradient,
    pub bg_card: Gradient,
    pub bg_card_selected: Gradient,
    pub bg_verse_card: Gradient,
    pub bg_input: Color,
    pub btn_base: Gradient,
    pub btn_hover: Gradient,
    pub btn_active: Gradient,
    pub accent_gradient: Gradient,
    pub accent_solid: Color,
    pub accent_soft: Color,
    pub warm_accent: Color,
    pub warm_soft: Color,
    pub border_subtle: Color,
    pub border_main: Color,
    pub border_bevel: Color,
    pub shadow_color: Color,
    pub txt_primary: Color,
    pub txt_secondary: Color,
    pub txt_muted: Color,
    pub txt_inverse: Color,
    pub option_bg: Color,
    pub status_success: Color,
    pub status_warning: Color,
    pub status_error: Color,
}

impl ThemeMode {
    pub fn palette(self) -> ThemePalette {
        match self {
            // ВЕЧІР: "Океанічний бриз, що контрастує з сідаючим вечірнім сонцем" (Journal-Master + PM gold)
            ThemeMode::Evening => ThemePalette {
                mode: ThemeMode::Evening,
                canvas_stops: vec![
                    (0.0, rgb(0x091326)),
                    (0.48, rgb(0x131E3E)),
                    (1.0, rgb(0x241333)),
                ],
                glow_primary: (0.85, 0.16, 0.45, rgba(0xF2A956, 0.22)),
                glow_secondary: Some((0.14, 0.84, 0.48, rgba(0x3A7CA5, 0.22))),
                bg_island: lin_grad(160.0, &[(0.0, rgb(0x132242)), (1.0, rgb(0x171633))]),
                bg_island_alt: lin_grad(155.0, &[(0.0, rgb(0x16294E)), (1.0, rgb(0x1C1638))]),
                bg_card: lin_grad(
                    140.0,
                    &[
                        (0.0, rgb(0x182E57)),
                        (0.62, rgb(0x1B2447)),
                        (1.0, rgb(0x241B40)),
                    ],
                ),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x27487D)),
                        (0.55, rgb(0x243366)),
                        (1.0, rgb(0x3B2559)),
                    ],
                ),
                bg_verse_card: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x1C325C)),
                        (0.58, rgb(0x212346)),
                        (1.0, rgb(0x2D1E42)),
                    ],
                ),
                bg_input: rgb(0x0F1C37),
                btn_base: lin_grad(
                    140.0,
                    &[
                        (0.0, rgb(0x223E70)),
                        (0.62, rgb(0x172A50)),
                        (1.0, rgb(0x261B44)),
                    ],
                ),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x355387)),
                        (0.55, rgb(0x283A6E)),
                        (1.0, rgb(0x42265F)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0x0C162D)), (1.0, rgb(0x172B52))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0xF4BE64)),
                        (0.55, rgb(0xDB7A3E)),
                        (1.0, rgb(0xB85E3A)),
                    ],
                ),
                accent_solid: rgb(0xF0B65B),
                accent_soft: rgba(0xF0B65B, 0.15),
                warm_accent: rgb(0x7FC8E8),
                warm_soft: rgba(0x5299C9, 0.16),
                border_subtle: rgba(0x82A8DC, 0.18),
                border_main: rgba(0x82A8DC, 0.30),
                border_bevel: rgba(0xF4CA82, 0.48),
                shadow_color: rgba(0x050816, 0.50),
                txt_primary: rgb(0xF3F6FB),
                txt_secondary: rgb(0xA6B6CF),
                txt_muted: rgb(0x7789A8),
                txt_inverse: rgb(0x0C1324),
                option_bg: rgb(0x152342),
                status_success: rgb(0x4CAEC9),
                status_warning: rgb(0xEDBA52),
                status_error: rgb(0xD45A76),
            },

            // НІЧ: "Темрява над океаном, де літають чайки" (Journal-Master Night)
            ThemeMode::Night => ThemePalette {
                mode: ThemeMode::Night,
                canvas_stops: vec![
                    (0.0, rgb(0x040912)),
                    (0.48, rgb(0x081526)),
                    (1.0, rgb(0x0E233A)),
                ],
                glow_primary: (0.78, 0.14, 0.45, rgba(0x7EB2D6, 0.16)),
                glow_secondary: Some((0.20, 0.85, 0.40, rgba(0x2D6B8E, 0.14))),
                bg_island: lin_grad(160.0, &[(0.0, rgb(0x102134)), (1.0, rgb(0x091524))]),
                bg_island_alt: lin_grad(150.0, &[(0.0, rgb(0x142940)), (1.0, rgb(0x0B192A))]),
                bg_card: lin_grad(140.0, &[(0.0, rgb(0x12263D)), (1.0, rgb(0x0D1C2E))]),
                bg_card_selected: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x1E3E61)),
                        (0.60, rgb(0x152E4A)),
                        (1.0, rgb(0x1C3754)),
                    ],
                ),
                bg_verse_card: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x15314E)),
                        (0.60, rgb(0x0F243A)),
                        (1.0, rgb(0x132B42)),
                    ],
                ),
                bg_input: rgb(0x0A1726),
                btn_base: lin_grad(140.0, &[(0.0, rgb(0x18324E)), (1.0, rgb(0x102338))]),
                btn_hover: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x2B527A)),
                        (0.55, rgb(0x1D3D5E)),
                        (1.0, rgb(0x16304C)),
                    ],
                ),
                btn_active: lin_grad(140.0, &[(0.0, rgb(0x0A1726)), (1.0, rgb(0x122840))]),
                accent_gradient: lin_grad(
                    135.0,
                    &[
                        (0.0, rgb(0x9AD4E6)),
                        (0.55, rgb(0x4E93B5)),
                        (1.0, rgb(0x2D6B8E)),
                    ],
                ),
                accent_solid: rgb(0x7DC0DB),
                accent_soft: rgba(0x7DC0DB, 0.16),
                warm_accent: rgb(0xE2B566),
                warm_soft: rgba(0xE2B566, 0.14),
                border_subtle: rgba(0x94BDDB, 0.16),
                border_main: rgba(0x94BDDB, 0.28),
                border_bevel: rgba(0xDAECF8, 0.42),
                shadow_color: rgba(0x02060E, 0.48),
                txt_primary: rgb(0xEDF4FA),
                txt_secondary: rgb(0x9BB4CA),
                txt_muted: rgb(0x6E8AA4),
                txt_inverse: rgb(0x06121F),
                option_bg: rgb(0x0D1D30),
                status_success: rgb(0x4DAEA0),
                status_warning: rgb(0xD6A654),
                status_error: rgb(0xD45A68),
            },
        }
    }

    /// Deep, eye-friendly jewel tones for the 8 Bible book groups (JW Library grid).
    pub fn book_group_color(self, group: BookGroup) -> Color {
        match self {
            ThemeMode::Evening => match group {
                BookGroup::Pentateuch => rgb(0x2F4C7A),
                BookGroup::Historical => rgb(0x2E5A58),
                BookGroup::Poetic => rgb(0x573E73),
                BookGroup::MajorProphets => rgb(0x7A493B),
                BookGroup::MinorProphets => rgb(0x7D5C36),
                BookGroup::GospelsActs => rgb(0x2B5B84),
                BookGroup::Letters => rgb(0x365972),
                BookGroup::Revelation => rgb(0x663A64),
            },
            ThemeMode::Night => match group {
                BookGroup::Pentateuch => rgb(0x264466),
                BookGroup::Historical => rgb(0x254E4C),
                BookGroup::Poetic => rgb(0x4A3A63),
                BookGroup::MajorProphets => rgb(0x634137),
                BookGroup::MinorProphets => rgb(0x665032),
                BookGroup::GospelsActs => rgb(0x1E4D73),
                BookGroup::Letters => rgb(0x274F63),
                BookGroup::Revelation => rgb(0x523459),
            },
        }
    }
}

impl ThemePalette {
    pub fn to_iced_theme(&self) -> Theme {
        let name = match self.mode {
            ThemeMode::Evening => "Дослідник · Вечірня",
            ThemeMode::Night => "Дослідник · Нічна",
        };
        Theme::custom(
            name,
            Palette {
                background: self.bg_input,
                text: self.txt_primary,
                primary: self.accent_solid,
                success: self.status_success,
                warning: self.status_warning,
                danger: self.status_error,
            },
        )
    }

    pub fn island_shadow(&self) -> Shadow {
        Shadow {
            color: self.shadow_color,
            offset: Vector::new(0.0, 5.0),
            blur_radius: 16.0,
        }
    }

    pub fn island_style(&self) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(self.bg_island)),
            border: Border {
                color: self.border_main,
                width: 1.0,
                radius: Radius::new(14.0),
            },
            shadow: self.island_shadow(),
            snap: true,
        }
    }

    pub fn island_alt_style(&self) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(self.bg_island_alt)),
            border: Border {
                color: self.border_bevel,
                width: 1.0,
                radius: Radius::new(14.0),
            },
            shadow: Shadow {
                color: self.shadow_color,
                offset: Vector::new(0.0, 10.0),
                blur_radius: 26.0,
            },
            snap: true,
        }
    }

    pub fn card_style(&self, selected: bool) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(if selected {
                self.bg_card_selected
            } else {
                self.bg_card
            })),
            border: Border {
                color: if selected {
                    self.accent_solid
                } else {
                    self.border_subtle
                },
                width: if selected { 1.3 } else { 1.0 },
                radius: Radius::new(10.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn verse_card_style(&self) -> container::Style {
        container::Style {
            text_color: Some(self.txt_primary),
            background: Some(Background::Gradient(self.bg_verse_card)),
            border: Border {
                color: self.accent_solid,
                width: 1.2,
                radius: Radius::new(11.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn badge_style(&self, accent: bool) -> container::Style {
        container::Style {
            text_color: Some(if accent {
                self.accent_solid
            } else {
                self.warm_accent
            }),
            background: Some(Background::Color(if accent {
                self.accent_soft
            } else {
                self.warm_soft
            })),
            border: Border {
                color: if accent {
                    self.accent_solid
                } else {
                    self.border_subtle
                },
                width: 0.8,
                radius: Radius::new(99.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn primary_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Pressed => Background::Gradient(self.btn_active),
            _ => Background::Gradient(self.accent_gradient),
        };
        let border_color = match status {
            button::Status::Hovered => self.border_bevel,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(bg),
            text_color: self.txt_inverse,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow {
                color: self.shadow_color,
                offset: Vector::new(0.0, 3.0),
                blur_radius: 8.0,
            },
            snap: true,
        }
    }

    pub fn secondary_btn_style(&self, status: button::Status) -> button::Style {
        let (bg, border_c) = match status {
            button::Status::Hovered => (Background::Gradient(self.btn_hover), self.border_bevel),
            button::Status::Pressed => (Background::Gradient(self.btn_active), self.accent_solid),
            button::Status::Disabled => (
                Background::Color(Color {
                    a: 0.45,
                    ..self.bg_input
                }),
                self.border_subtle,
            ),
            button::Status::Active => (Background::Gradient(self.btn_base), self.border_main),
        };
        button::Style {
            background: Some(bg),
            text_color: if status == button::Status::Disabled {
                self.txt_muted
            } else {
                self.txt_primary
            },
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn active_pill_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Background::Gradient(self.btn_hover),
            _ => Background::Color(self.accent_soft),
        };
        button::Style {
            background: Some(bg),
            text_color: self.accent_solid,
            border: Border {
                color: self.accent_solid,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn pill_link_btn_style(&self, status: button::Status) -> button::Style {
        let (bg, txt) = match status {
            button::Status::Hovered | button::Status::Pressed => {
                (Background::Gradient(self.accent_gradient), self.txt_inverse)
            }
            _ => (Background::Color(self.accent_soft), self.accent_solid),
        };
        button::Style {
            background: Some(bg),
            text_color: txt,
            border: Border {
                color: self.border_subtle,
                width: 0.8,
                radius: Radius::new(99.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn ghost_btn_style(&self, status: button::Status) -> button::Style {
        let (bg, border_c) = match status {
            button::Status::Hovered => (Background::Gradient(self.btn_base), self.border_main),
            button::Status::Pressed => (Background::Gradient(self.btn_active), self.accent_solid),
            _ => (Background::Color(Color::TRANSPARENT), Color::TRANSPARENT),
        };
        button::Style {
            background: Some(bg),
            text_color: self.txt_primary,
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::new(8.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn danger_btn_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Color {
                a: 0.9,
                ..self.status_error
            },
            _ => self.status_error,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: self.txt_inverse,
            border: Border {
                color: Color::TRANSPARENT,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn book_tile_style(&self, base: Color, selected: bool, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => Color {
                r: (base.r * 1.18).min(1.0),
                g: (base.g * 1.18).min(1.0),
                b: (base.b * 1.18).min(1.0),
                a: 1.0,
            },
            _ => base,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: self.txt_primary,
            border: Border {
                color: if selected {
                    self.accent_solid
                } else {
                    self.border_subtle
                },
                width: if selected { 1.8 } else { 1.0 },
                radius: Radius::new(9.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    pub fn input_style(&self, status: text_input::Status) -> text_input::Style {
        let border_color = match status {
            text_input::Status::Focused { .. } => self.accent_solid,
            text_input::Status::Hovered => self.border_main,
            _ => self.border_subtle,
        };
        text_input::Style {
            background: Background::Color(self.bg_input),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            icon: self.txt_secondary,
            placeholder: Color {
                a: 0.65,
                ..self.txt_secondary
            },
            value: self.txt_primary,
            selection: self.accent_soft,
        }
    }

    pub fn editor_style(&self, status: text_editor::Status) -> text_editor::Style {
        let border_color = match status {
            text_editor::Status::Focused { .. } => self.accent_solid,
            text_editor::Status::Hovered => self.border_main,
            _ => self.border_subtle,
        };
        text_editor::Style {
            background: Background::Color(self.bg_input),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(10.0),
            },
            placeholder: Color {
                a: 0.6,
                ..self.txt_secondary
            },
            value: self.txt_primary,
            selection: self.accent_soft,
        }
    }

    pub fn checkbox_style(&self, status: checkbox::Status) -> checkbox::Style {
        let is_checked = matches!(
            status,
            checkbox::Status::Active { is_checked: true }
                | checkbox::Status::Hovered { is_checked: true }
                | checkbox::Status::Disabled { is_checked: true }
        );
        checkbox::Style {
            background: if is_checked {
                Background::Color(self.accent_solid)
            } else {
                Background::Color(self.bg_input)
            },
            icon_color: self.txt_inverse,
            border: Border {
                color: if is_checked {
                    self.accent_solid
                } else {
                    self.border_main
                },
                width: 1.2,
                radius: Radius::new(5.0),
            },
            text_color: Some(self.txt_secondary),
        }
    }

    pub fn pick_list_style(&self, status: pick_list::Status) -> pick_list::Style {
        let border_color = match status {
            pick_list::Status::Hovered | pick_list::Status::Opened { .. } => self.accent_solid,
            pick_list::Status::Active => self.border_main,
        };
        pick_list::Style {
            text_color: self.txt_primary,
            placeholder_color: self.txt_secondary,
            handle_color: self.txt_secondary,
            background: Background::Gradient(self.btn_base),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: Radius::new(9.0),
            },
        }
    }

    pub fn menu_style(&self) -> menu::Style {
        menu::Style {
            background: Background::Color(self.option_bg),
            border: Border {
                color: self.border_main,
                width: 1.0,
                radius: Radius::new(9.0),
            },
            text_color: self.txt_primary,
            selected_text_color: self.txt_inverse,
            selected_background: Background::Color(self.accent_solid),
            shadow: self.island_shadow(),
        }
    }

    pub fn sleek_scrollbar() -> scrollable::Direction {
        scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(6)
                .scroller_width(5)
                .spacing(6),
        )
    }

    pub fn scrollable_style(&self, status: scrollable::Status) -> scrollable::Style {
        let hovered = matches!(
            status,
            scrollable::Status::Hovered {
                is_vertical_scrollbar_hovered: true,
                ..
            } | scrollable::Status::Dragged {
                is_vertical_scrollbar_dragged: true,
                ..
            }
        );
        let rail = scrollable::Rail {
            background: None,
            border: border::rounded(4),
            scroller: scrollable::Scroller {
                background: Background::Color(if hovered {
                    self.accent_solid
                } else {
                    self.border_main
                }),
                border: border::rounded(4),
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: scrollable::AutoScroll {
                background: Background::Color(self.option_bg),
                border: Border {
                    color: self.border_main,
                    width: 1.0,
                    radius: Radius::new(99.0),
                },
                shadow: self.island_shadow(),
                icon: self.txt_primary,
            },
        }
    }

    pub fn rule_style(&self) -> rule::Style {
        rule::Style {
            color: self.border_subtle,
            radius: Radius::new(1.0),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }
    }
}
