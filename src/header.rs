use figlet_rs::FIGlet;

use crate::theme::accent;
use crate::widgets::{DASHBOARD_WIDTH, divider};

const PRODUCT_NAME: &str = "BEANSTATS";
const TAGLINE: &str = "Between Commits and Coffee Analytics";

/// Build the orange ASCII-art logo, the tagline, and a divider, all centered
/// within the dashboard width. Every line ends with a newline.
pub fn render_banner() -> String {
    let logo_lines = render_logo_lines();
    let logo_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let logo_indent = centering_indent(logo_width);
    let mut banner = String::new();
    for line in &logo_lines {
        banner.push_str(&format!("{logo_indent}{}\n", accent(line)));
    }

    banner.push_str(&format!(
        "{}{TAGLINE}\n",
        centering_indent(TAGLINE.chars().count())
    ));
    banner.push_str(&divider());
    banner.push('\n');
    banner
}

/// Render `PRODUCT_NAME` in the FIGlet standard font.
///
/// # Panics
///
/// Never in practice: the standard font is embedded in the binary by
/// `figlet-rs`, and `PRODUCT_NAME` is a fixed ASCII string the font can
/// draw. A failure here would be a build defect, not a runtime condition,
/// so it is treated as an invariant violation (see the test below).
fn render_logo_lines() -> Vec<String> {
    let font = FIGlet::standard().expect("embedded standard font loads");
    let figure = font
        .convert(PRODUCT_NAME)
        .expect("embedded font draws ASCII text");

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_font_renders_the_product_name() {
        let lines = render_logo_lines();
        assert!(!lines.is_empty());
        assert!(lines.iter().all(|line| !line.is_empty()));
    }

    #[test]
    fn logo_fits_inside_the_dashboard() {
        let widest = render_logo_lines()
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0);
        assert!(widest <= DASHBOARD_WIDTH);
    }

    #[test]
    fn indent_centers_and_never_underflows() {
        assert_eq!(centering_indent(0).len(), DASHBOARD_WIDTH / 2);
        assert_eq!(centering_indent(DASHBOARD_WIDTH), "");
        assert_eq!(centering_indent(DASHBOARD_WIDTH + 10), "");
    }

    #[test]
    fn banner_ends_with_a_divider_line() {
        let banner = render_banner();
        assert!(banner.ends_with(&format!("{}\n", divider())));
        assert!(banner.contains(TAGLINE));
    }
}
