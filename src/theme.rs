use crossterm::style::{Color, Stylize};

/// Claude Code orange (#D97757).
const ACCENT_TRUECOLOR: Color = Color::Rgb {
    r: 217,
    g: 119,
    b: 87,
};

/// Nearest color in the 256-color palette, for terminals without truecolor.
const ACCENT_ANSI_256: Color = Color::AnsiValue(173);

/// How the accent color is drawn, decided from the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColorMode {
    Plain,
    Ansi256,
    TrueColor,
}

/// Pick the color mode from the NO_COLOR and COLORTERM values. NO_COLOR wins
/// whenever it is set, even to an empty string.
fn color_mode(no_color_set: bool, colorterm: Option<&str>) -> ColorMode {
    if no_color_set {
        ColorMode::Plain
    } else if matches!(colorterm, Some("truecolor" | "24bit")) {
        ColorMode::TrueColor
    } else {
        ColorMode::Ansi256
    }
}

fn paint(text: &str, mode: ColorMode) -> String {
    let color = match mode {
        ColorMode::Plain => return text.to_string(),
        ColorMode::Ansi256 => ACCENT_ANSI_256,
        ColorMode::TrueColor => ACCENT_TRUECOLOR,
    };
    text.with(color).bold().to_string()
}

/// Highlight text in the brand orange. Returns the text unchanged when the
/// user has opted out of color through the NO_COLOR environment variable.
pub fn accent(text: &str) -> String {
    let colorterm = std::env::var("COLORTERM").ok();
    let mode = color_mode(std::env::var_os("NO_COLOR").is_some(), colorterm.as_deref());
    paint(text, mode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_color_wins_over_truecolor() {
        assert_eq!(color_mode(true, Some("truecolor")), ColorMode::Plain);
    }

    #[test]
    fn truecolor_and_24bit_select_truecolor() {
        assert_eq!(color_mode(false, Some("truecolor")), ColorMode::TrueColor);
        assert_eq!(color_mode(false, Some("24bit")), ColorMode::TrueColor);
    }

    #[test]
    fn other_or_missing_colorterm_falls_back_to_ansi256() {
        assert_eq!(color_mode(false, None), ColorMode::Ansi256);
        assert_eq!(color_mode(false, Some("")), ColorMode::Ansi256);
        assert_eq!(color_mode(false, Some("yes")), ColorMode::Ansi256);
    }

    #[test]
    fn plain_mode_returns_text_unchanged() {
        assert_eq!(paint("beans", ColorMode::Plain), "beans");
    }

    #[test]
    fn colored_modes_use_distinct_escape_codes() {
        let truecolor = paint("beans", ColorMode::TrueColor);
        let ansi = paint("beans", ColorMode::Ansi256);
        assert!(truecolor.contains("38;2;217;119;87"));
        assert!(ansi.contains("38;5;173"));
        assert!(truecolor.contains("beans") && ansi.contains("beans"));
    }

    #[test]
    fn paint_handles_empty_text() {
        assert_eq!(paint("", ColorMode::Plain), "");
    }
}
