use crate::stats::{AnalyticsReport, RankedEntry};
use crate::theme::accent;
use crate::widgets::{
    DASHBOARD_WIDTH, TextBox, divider, proportional_bar, sanitize_label, side_by_side,
    truncate_with_ellipsis, with_thousands_separators,
};

const COLUMN_GAP: &str = "  ";
const CARDS_PER_ROW: usize = 3;
const PANELS_PER_ROW: usize = 2;

const CARD_WIDTH: usize = column_width(CARDS_PER_ROW);
const PANEL_WIDTH: usize = column_width(PANELS_PER_ROW);

// A ranked row is: space, label, space, bar, space, count.
const LABEL_WIDTH: usize = 12;
const BAR_WIDTH: usize = 7;
const COUNT_WIDTH: usize = 7;

/// Width of each column when `column_count` boxes share one dashboard row.
const fn column_width(column_count: usize) -> usize {
    (DASHBOARD_WIDTH.saturating_sub(COLUMN_GAP.len() * column_count.saturating_sub(1)))
        / column_count
}

/// Build the dashboard for `report`; every line ends with a newline.
pub fn render(report: &AnalyticsReport) -> String {
    let mut output = format!(
        " {} · {}\n\n",
        sanitize_label(&report.site_host),
        sanitize_label(&report.period_label)
    );

    let pages_per_visit = match report.totals.pages_per_visit() {
        Some(average) => format!("{average:.1}"),
        None => "-".to_string(),
    };
    let stat_cards = [
        stat_card(
            "Page views",
            &with_thousands_separators(report.totals.page_views),
        ),
        stat_card("Visits", &with_thousands_separators(report.totals.visits)),
        stat_card("Pages / visit", &pages_per_visit),
    ];
    output.push_str(&side_by_side(&stat_cards, COLUMN_GAP));
    output.push('\n');

    let ranked_panels = [
        ranked_panel("Top pages", &report.top_pages),
        ranked_panel("Top countries (24h)", &report.top_countries),
    ];
    output.push_str(&side_by_side(&ranked_panels, COLUMN_GAP));

    output.push_str(&divider());
    output.push('\n');
    output
}

fn stat_card(title: &str, value: &str) -> TextBox {
    TextBox::new(title, &[format!(" {}", accent(value))], CARD_WIDTH)
}

fn ranked_panel(title: &str, entries: &[RankedEntry]) -> TextBox {
    let rows = if entries.is_empty() {
        vec![" no data".to_string()]
    } else {
        let largest_count = entries.iter().map(|entry| entry.count).max().unwrap_or(0);
        entries
            .iter()
            .map(|entry| ranked_row(entry, largest_count))
            .collect()
    };
    TextBox::new(title, &rows, PANEL_WIDTH)
}

fn ranked_row(entry: &RankedEntry, largest_count: u64) -> String {
    let label = truncate_with_ellipsis(&sanitize_label(&entry.label), LABEL_WIDTH);
    let bar = accent(&proportional_bar(entry.count, largest_count, BAR_WIDTH));
    let count = with_thousands_separators(entry.count);
    format!(" {label:<LABEL_WIDTH$} {bar} {count:>COUNT_WIDTH$}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(label: &str, count: u64) -> RankedEntry {
        RankedEntry {
            label: label.to_string(),
            count,
        }
    }

    #[test]
    fn columns_fit_inside_the_dashboard() {
        assert!(
            CARD_WIDTH * CARDS_PER_ROW + COLUMN_GAP.len() * (CARDS_PER_ROW - 1) <= DASHBOARD_WIDTH
        );
        assert!(
            PANEL_WIDTH * PANELS_PER_ROW + COLUMN_GAP.len() * (PANELS_PER_ROW - 1)
                <= DASHBOARD_WIDTH
        );
    }

    #[test]
    fn column_width_of_one_column_is_the_full_width() {
        assert_eq!(column_width(1), DASHBOARD_WIDTH);
    }

    #[test]
    fn ranked_row_strips_control_characters_from_labels() {
        let row = ranked_row(&entry("/a\u{1b}[31m\nb", 5), 10);
        assert!(!row.contains('\n'));
        assert!(!row.contains("\u{1b}[31m\n"));
    }

    #[test]
    fn ranked_row_truncates_long_labels() {
        let row = ranked_row(&entry("/a-very-long-path-name", 5), 5);
        assert!(row.starts_with(" /a-very-lon… "));
    }

    #[test]
    fn empty_panel_says_no_data() {
        let panel = ranked_panel("Top pages", &[]);
        assert!(side_by_side(&[panel], COLUMN_GAP).contains("no data"));
    }
}
