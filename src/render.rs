use unicode_width::UnicodeWidthStr;

use crate::layout::{render_bar_with, Chrome, Hit};

/// Snapshot the status plugin would paint for one mode. No Zellij I/O.
#[derive(Clone, Debug)]
pub struct StatusState {
    pub mode: &'static str,
    pub multi_pane: bool,
    pub chrome: Chrome,
    pub hover_col: Option<usize>,
    /// Nested or ascended session. The stock bars dim that row.
    pub dimmed: bool,
}

impl Default for StatusState {
    fn default() -> Self {
        Self {
            mode: "normal",
            multi_pane: false,
            chrome: Chrome::default(),
            hover_col: None,
            dimmed: false,
        }
    }
}

pub fn render_status_line(cols: usize, state: &StatusState) -> String {
    render_bar_with(
        state.mode,
        cols,
        state.multi_pane,
        &state.chrome,
        state.hover_col,
        state.dimmed,
    )
    .0
}

pub fn render_status_hits(cols: usize, state: &StatusState) -> Vec<Hit> {
    render_bar_with(
        state.mode,
        cols,
        state.multi_pane,
        &state.chrome,
        state.hover_col,
        state.dimmed,
    )
    .1
}

pub fn visible_width(rendered: &str) -> usize {
    strip_ansi(rendered).width()
}

pub fn strip_ansi(rendered: &str) -> String {
    let mut out = String::new();
    let mut chars = rendered.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else if chars.peek() == Some(&']') {
                chars.next();
                for c in chars.by_ref() {
                    if c == '\u{7}' || c == '\\' {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell_sgr(rendered: &str) -> Vec<String> {
        let mut cells = Vec::new();
        let mut params = String::new();
        let mut chars = rendered.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' {
                if chars.peek() == Some(&'[') {
                    chars.next();
                    let mut seq = String::new();
                    for c in chars.by_ref() {
                        if c.is_ascii_alphabetic() {
                            break;
                        }
                        seq.push(c);
                    }
                    if seq == "0" {
                        params.clear();
                    } else {
                        params = seq;
                    }
                }
                continue;
            }
            cells.push(params.clone());
        }
        cells
    }

    fn has_code(params: &str, code: &str) -> bool {
        params.split(';').any(|part| part == code)
    }

    #[test]
    fn nested_dimming_uses_inactive_italic_styles() {
        let cols = 80;
        let plain = StatusState::default();
        let dimmed = StatusState {
            dimmed: true,
            ..StatusState::default()
        };
        let idle = render_status_line(cols, &plain);
        let dim = render_status_line(cols, &dimmed);

        assert_eq!(strip_ansi(&idle), strip_ansi(&dim));
        assert_eq!(
            render_status_hits(cols, &plain),
            render_status_hits(cols, &dimmed)
        );
        assert_eq!(idle, render_status_line(cols, &StatusState::default()));
        assert!(
            idle.contains("\u{1b}[1;"),
            "normal row keeps the bold prefix"
        );
        assert!(idle.contains("38;5;166"), "normal row keeps the Alt accent");

        let cells = cell_sgr(&dim);
        assert!(!cells.is_empty());
        for (i, params) in cells.iter().enumerate() {
            assert!(
                has_code(params, "3"),
                "cell {i} lost italic after a reset: {params}"
            );
            assert!(
                !has_code(params, "1"),
                "cell {i} stayed bold while dimmed: {params}"
            );
        }
        assert!(
            dim.ends_with("\u{1b}[0m"),
            "italic must clear at the end of the row"
        );
        assert!(
            !dim.contains("38;5;166"),
            "dimmed row must drop the Alt accent"
        );

        let hovered = StatusState {
            dimmed: true,
            hover_col: Some(10),
            ..StatusState::default()
        };
        assert_eq!(
            render_status_line(cols, &hovered),
            dim,
            "a dimmed row ignores hover highlighting"
        );
    }
}
