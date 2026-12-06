use crossterm::style::{Color, Stylize};

/// Claude Code orange (#D97757).
const ACCENT_TRUECOLOR: Color = Color::Rgb {
    r: 217,
    g: 119,
    b: 87,
};

/// Nearest color in the 256-color palette, for terminals without truecolor.
const ACCENT_ANSI_256: Color = Color::AnsiValue(173);

fn terminal_supports_truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|value| value == "truecolor" || value == "24bit")
}

/// Highlight text in the brand orange. Returns the text unchanged when the
/// user has opted out of color through the NO_COLOR environment variable.
pub fn accent(text: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        return text.to_string();
    }

    let color = if terminal_supports_truecolor() {
        ACCENT_TRUECOLOR
    } else {
        ACCENT_ANSI_256
    };
    text.with(color).bold().to_string()
}
