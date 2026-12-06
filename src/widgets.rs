//! Terminal drawing primitives: bordered boxes, proportional bars, and
//! small text formatters. Nothing here knows about analytics.

const FULL_BLOCK: char = '█';

/// Left-aligned partial blocks, indexed by how many eighths of a cell they fill.
const PARTIAL_BLOCKS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
const EIGHTHS_PER_CELL: usize = PARTIAL_BLOCKS.len();

/// A rectangle of text lines with a titled border, ready to print.
pub struct TextBox {
    lines: Vec<String>,
    width: usize,
}

impl TextBox {
    /// Draw a border of `width` columns around `body_rows`. Rows may contain
    /// color escape codes; padding is computed from what is actually visible.
    pub fn new(title: &str, body_rows: &[String], width: usize) -> Self {
        let inner_width = width - 2; // minus the left and right border columns

        let title_label = format!(" {title} ");
        let top_rule = "─".repeat(inner_width.saturating_sub(visible_width(&title_label)));
        let mut lines = vec![format!("┌{title_label}{top_rule}┐")];

        for row in body_rows {
            let padding = " ".repeat(inner_width.saturating_sub(visible_width(row)));
            lines.push(format!("│{row}{padding}│"));
        }

        lines.push(format!("└{}┘", "─".repeat(inner_width)));
        Self { lines, width }
    }
}

/// Print boxes next to each other, separated by `column_gap`. Shorter boxes
/// are padded with blank space so the columns stay aligned.
pub fn print_side_by_side(boxes: &[TextBox], column_gap: &str) {
    let tallest_box_height = boxes.iter().map(|b| b.lines.len()).max().unwrap_or(0);

    for line_index in 0..tallest_box_height {
        let row = boxes
            .iter()
            .map(|b| match b.lines.get(line_index) {
                Some(line) => line.clone(),
                None => " ".repeat(b.width),
            })
            .collect::<Vec<_>>()
            .join(column_gap);
        println!("{row}");
    }
}

/// Horizontal bar of exactly `width` cells whose filled length is
/// `value / largest_value`, drawn with eighth-of-a-cell precision.
pub fn proportional_bar(value: u64, largest_value: u64, width: usize) -> String {
    let total_eighths = width * EIGHTHS_PER_CELL;

    let mut filled_eighths = match largest_value {
        0 => 0,
        _ => (u128::from(value) * total_eighths as u128 / u128::from(largest_value)) as usize,
    };
    // Any non-zero value gets at least a sliver so small entries stay visible.
    if value > 0 {
        filled_eighths = filled_eighths.max(1);
    }
    let filled_eighths = filled_eighths.min(total_eighths);

    let full_cells = filled_eighths / EIGHTHS_PER_CELL;
    let leftover_eighths = filled_eighths % EIGHTHS_PER_CELL;

    let mut bar = FULL_BLOCK.to_string().repeat(full_cells);
    if leftover_eighths > 0 {
        bar.push(PARTIAL_BLOCKS[leftover_eighths]);
    }

    let empty_cells = width - bar.chars().count();
    bar.push_str(&" ".repeat(empty_cells));
    bar
}

/// Shorten `text` to at most `max_width` characters, ending with "…" if cut.
pub fn truncate_with_ellipsis(text: &str, max_width: usize) -> String {
    if text.chars().count() <= max_width {
        return text.to_string();
    }
    let kept: String = text.chars().take(max_width - 1).collect();
    format!("{kept}…")
}

/// Format a number with comma thousands separators, e.g. 12043 -> "12,043".
pub fn with_thousands_separators(number: u64) -> String {
    let digits = number.to_string();
    let mut formatted = String::new();

    for (position, digit) in digits.chars().enumerate() {
        let digits_remaining = digits.len() - position;
        if position > 0 && digits_remaining % 3 == 0 {
            formatted.push(',');
        }
        formatted.push(digit);
    }
    formatted
}

/// Number of terminal columns `text` occupies, ignoring color escape codes
/// (ESC `[` ... `m`). Assumes every other character is one column wide.
fn visible_width(text: &str) -> usize {
    let mut width = 0;
    let mut inside_escape_code = false;

    for character in text.chars() {
        match (inside_escape_code, character) {
            (false, '\u{1b}') => inside_escape_code = true,
            (true, 'm') => inside_escape_code = false,
            (true, _) => {}
            (false, _) => width += 1,
        }
    }
    width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_separators_group_digits_in_threes() {
        assert_eq!(with_thousands_separators(0), "0");
        assert_eq!(with_thousands_separators(999), "999");
        assert_eq!(with_thousands_separators(1_000), "1,000");
        assert_eq!(with_thousands_separators(12_043), "12,043");
        assert_eq!(with_thousands_separators(1_234_567), "1,234,567");
    }

    #[test]
    fn truncation_keeps_short_text_and_marks_cut_text() {
        assert_eq!(truncate_with_ellipsis("/about", 12), "/about");
        assert_eq!(truncate_with_ellipsis("/blog/rust-cli", 12), "/blog/rust-…");
    }

    #[test]
    fn bar_is_always_the_requested_width() {
        for value in [0, 1, 45, 1_900, 3_100] {
            assert_eq!(proportional_bar(value, 3_100, 7).chars().count(), 7);
        }
    }

    #[test]
    fn bar_fills_completely_for_the_largest_value() {
        assert_eq!(proportional_bar(3_100, 3_100, 7), "███████");
    }

    #[test]
    fn bar_shows_a_sliver_for_tiny_nonzero_values_and_nothing_for_zero() {
        assert_eq!(proportional_bar(1, 1_000_000, 7), "▏      ");
        assert_eq!(proportional_bar(0, 1_000_000, 7), "       ");
        assert_eq!(proportional_bar(0, 0, 7), "       ");
    }

    #[test]
    fn visible_width_ignores_color_codes() {
        assert_eq!(visible_width("plain"), 5);
        assert_eq!(
            visible_width("\u{1b}[38;2;217;119;87m\u{1b}[1mhi\u{1b}[0m"),
            2
        );
    }

    #[test]
    fn box_rows_are_padded_to_the_box_width() {
        let colored_row = format!(" {}", "\u{1b}[1mhi\u{1b}[0m");
        let text_box = TextBox::new("Title", &[colored_row], 12);
        let widths: Vec<usize> = text_box.lines.iter().map(|l| visible_width(l)).collect();
        assert_eq!(widths, vec![12, 12, 12]);
    }
}
