use figlet_rs::FIGlet;

use crate::dashboard::DASHBOARD_WIDTH;
use crate::theme::accent;

const PRODUCT_NAME: &str = "BEANSTATS";
const TAGLINE: &str = "Between Commits and Coffee Analytics";

/// Print the orange ASCII-art logo, the tagline, and a divider, all centered
/// within the dashboard width.
pub fn print_banner() {
    let logo_lines = render_logo_lines();
    let logo_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let logo_indent = centering_indent(logo_width);
    for line in &logo_lines {
        println!("{logo_indent}{}", accent(line));
    }

    println!("{}{TAGLINE}", centering_indent(TAGLINE.chars().count()));
    println!("{}", "─".repeat(DASHBOARD_WIDTH));
}

fn render_logo_lines() -> Vec<String> {
    let font = FIGlet::standard().expect("load standard font");
    let figure = font.convert(PRODUCT_NAME).expect("render product name");

    // FIGlet pads lines with trailing spaces and ends with a blank line;
    // dropping both keeps the logo flush and avoids an empty orange row.
    figure
        .to_string()
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

/// Spaces needed in front of content of `content_width` to center it.
fn centering_indent(content_width: usize) -> String {
    " ".repeat(DASHBOARD_WIDTH.saturating_sub(content_width) / 2)
}
