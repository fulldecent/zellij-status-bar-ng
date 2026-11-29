use zellij_tile::prelude::{PaletteColor, Style};

use crate::layout::{Chrome, Ink};

pub fn chrome_from(style: &Style) -> Chrome {
    let colors = &style.colors;
    let hover = colors.ribbon_hover_style();
    Chrome {
        bar: ink(colors.text_unselected.background),
        dark: ink(colors.ribbon_unselected.base),
        light: ink(colors.ribbon_unselected.background),
        ctrl: ink(colors.text_unselected.base),
        alt: ink(colors.text_unselected.emphasis_0),
        plus_hover: ink(hover.background),
        key_accent: ink(colors.ribbon_unselected.emphasis_0),
    }
}

fn ink(color: PaletteColor) -> Ink {
    match color {
        PaletteColor::EightBit(n) => Ink::Bit(n),
        PaletteColor::Rgb((r, g, b)) => Ink::Rgb(r, g, b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zellij_tile::prelude::{PaletteColor, StyleDeclaration};

    #[test]
    fn ribbon_hover_sets_plus_hover() {
        let mut style = Style::default();
        style.colors.ribbon_unselected.emphasis_1 = PaletteColor::Rgb((1, 2, 3));
        style.colors.ribbon_hover = Some(StyleDeclaration {
            background: PaletteColor::Rgb((10, 11, 12)),
            ..StyleDeclaration::default()
        });
        let chrome = chrome_from(&style);
        assert_eq!(chrome.plus_hover.bg(), Ink::Rgb(10, 11, 12).bg());
    }

    #[test]
    fn missing_ribbon_hover_uses_emphasis_1() {
        let mut style = Style::default();
        style.colors.ribbon_hover = None;
        style.colors.ribbon_unselected.emphasis_1 = PaletteColor::Rgb((1, 2, 3));
        let chrome = chrome_from(&style);
        assert_eq!(chrome.plus_hover.bg(), Ink::Rgb(1, 2, 3).bg());
    }
}
