use iced::font::{Style, Weight};
use iced::Font;

pub const MANROPE_REGULAR_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/Manrope-Regular.ttf");
pub const MANROPE_SEMIBOLD_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/Manrope-SemiBold.ttf");

pub const LORA_REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lora-Regular.ttf");
pub const LORA_SEMIBOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lora-SemiBold.ttf");
pub const LORA_BOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lora-Bold.ttf");
pub const LORA_ITALIC_BYTES: &[u8] = include_bytes!("../../assets/fonts/Lora-Italic.ttf");

/// Crisp UI font (like PM / Idea Space)
pub const FONT_UI_REGULAR: Font = Font::with_name("Manrope");

pub const FONT_UI_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..Font::with_name("Manrope")
};

/// Bookish reading font (like Journal-Master)
pub const FONT_SERIF_REGULAR: Font = Font::with_name("Lora");

pub const FONT_SERIF_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..Font::with_name("Lora")
};

#[allow(dead_code)]
pub const FONT_SERIF_BOLD: Font = Font {
    weight: Weight::Bold,
    ..Font::with_name("Lora")
};

pub const FONT_SERIF_ITALIC: Font = Font {
    style: Style::Italic,
    ..Font::with_name("Lora")
};

pub fn all_font_bytes() -> [&'static [u8]; 6] {
    [
        MANROPE_REGULAR_BYTES,
        MANROPE_SEMIBOLD_BYTES,
        LORA_REGULAR_BYTES,
        LORA_SEMIBOLD_BYTES,
        LORA_BOLD_BYTES,
        LORA_ITALIC_BYTES,
    ]
}
