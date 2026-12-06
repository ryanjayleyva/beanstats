use crossterm::style::{Color, Stylize};
use figlet_rs::FIGlet;

/// Total width of the dashboard in terminal columns.
pub const WIDTH: usize = 64;

const TAGLINE: &str = "Between Commits and Coffee Analytics";

/// Claude Code orange (#D97757), with an ANSI-256 fallback for terminals
/// that don't advertise truecolor support.
fn orange() -> Color {
    let truecolor = std::env::var("COLORTERM")
        .map(|v| v == "truecolor" || v == "24bit")
        .unwrap_or(false);
    if truecolor {
        Color::Rgb {
            r: 217,
            g: 119,
            b: 87,
        }
    } else {
        Color::AnsiValue(173)
    }
}

/// Color text orange and bold, unless NO_COLOR is set.
pub fn paint(text: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        return text.to_string();
    }
    format!("{}", text.with(orange()).bold())
}

pub fn heading() {
    let font = FIGlet::standard().expect("load standard font");
    let figure = font.convert("BEANSTATS").expect("render heading");
    let figure_text = figure.to_string();
    let banner = figure_text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>();
    let banner_width = banner.iter().map(|l| l.chars().count()).max().unwrap_or(0);

    let pad = " ".repeat(WIDTH.saturating_sub(banner_width) / 2);
    for line in &banner {
        println!("{pad}{}", paint(line));
    }

    let tagline_pad = " ".repeat(WIDTH.saturating_sub(TAGLINE.chars().count()) / 2);
    println!("{tagline_pad}{TAGLINE}");
    println!("{}", "─".repeat(WIDTH));
}
