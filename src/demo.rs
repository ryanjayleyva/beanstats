use crate::stats::{AnalyticsReport, RankedEntry, Totals};

/// Sample report for `--demo`, so the dashboard can be previewed without
/// Cloudflare credentials or network access.
pub fn sample_report(days: u32) -> AnalyticsReport {
    AnalyticsReport {
        site_host: "rjleyva.com".to_string(),
        period_label: format!("last {days} days (demo data)"),
        totals: Totals {
            page_views: 12_043,
            visits: 6_401,
        },
        top_pages: ranked_entries(&[
            ("/blog/rust-cli", 3_100),
            ("/", 1_900),
            ("/blog/terminal-dashboards", 820),
            ("/blog/coffee-and-commits", 610),
            ("/about", 45),
        ]),
        top_countries: ranked_entries(&[
            ("United States", 1_200),
            ("Germany", 600),
            ("Philippines", 340),
            ("Canada", 210),
            ("India", 90),
        ]),
    }
}

fn ranked_entries(rows: &[(&str, u64)]) -> Vec<RankedEntry> {
    rows.iter()
        .map(|&(label, count)| RankedEntry {
            label: label.to_string(),
            count,
        })
        .collect()
}
