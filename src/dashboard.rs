use crate::stats::{AnalyticsReport, RankedEntry};
use crate::theme::accent;
use crate::widgets::{
    TextBox, print_side_by_side, proportional_bar, truncate_with_ellipsis,
    with_thousands_separators,
};

/// Total width of the dashboard in terminal columns.
pub const DASHBOARD_WIDTH: usize = 64;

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
    (DASHBOARD_WIDTH - COLUMN_GAP.len() * (column_count - 1)) / column_count
}

pub fn print(report: &AnalyticsReport) {
    println!(" {} · {}\n", report.site_host, report.period_label);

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
    print_side_by_side(&stat_cards, COLUMN_GAP);
    println!();

    let ranked_panels = [
        ranked_panel("Top pages", &report.top_pages),
        ranked_panel("Top countries (24h)", &report.top_countries),
    ];
    print_side_by_side(&ranked_panels, COLUMN_GAP);

    println!("{}", "─".repeat(DASHBOARD_WIDTH));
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
    let label = truncate_with_ellipsis(&entry.label, LABEL_WIDTH);
    let bar = accent(&proportional_bar(entry.count, largest_count, BAR_WIDTH));
    let count = with_thousands_separators(entry.count);
    format!(" {label:<LABEL_WIDTH$} {bar} {count:>COUNT_WIDTH$}")
}
