//! The numbers the dashboard shows, and how to extract them from the
//! Cloudflare web analytics response.

/// Everything the dashboard needs to draw one report.
pub struct AnalyticsReport {
    pub site_host: String,
    pub period_label: String,
    pub totals: Totals,
    pub top_pages: Vec<RankedEntry>,
    pub top_countries: Vec<RankedEntry>,
}

pub struct Totals {
    pub page_views: u64,
    pub visits: u64,
}

impl Totals {
    /// Average pages viewed per visit, or `None` when there were no visits.
    pub fn pages_per_visit(&self) -> Option<f64> {
        if self.visits == 0 {
            return None;
        }
        Some(self.page_views as f64 / self.visits as f64)
    }
}

/// One row of a "top N" list: a page path or country, and its request count.
pub struct RankedEntry {
    pub label: String,
    pub count: u64,
}

fn first_account(response: &serde_json::Value) -> Option<&serde_json::Value> {
    response["data"]["viewer"]["accounts"].as_array()?.first()
}

pub fn parse_totals(response: &serde_json::Value) -> Totals {
    let summary_group = first_account(response)
        .and_then(|account| account["total"].as_array())
        .and_then(|groups| groups.first());

    match summary_group {
        Some(group) => Totals {
            page_views: group["count"].as_u64().unwrap_or(0),
            visits: group["sum"]["visits"].as_u64().unwrap_or(0),
        },
        None => Totals {
            page_views: 0,
            visits: 0,
        },
    }
}

pub fn parse_top_pages(response: &serde_json::Value) -> Vec<RankedEntry> {
    let Some(page_groups) =
        first_account(response).and_then(|account| account["topPaths"].as_array())
    else {
        return Vec::new();
    };

    page_groups
        .iter()
        .map(|group| RankedEntry {
            label: group["dimensions"]["requestPath"]
                .as_str()
                .unwrap_or("?")
                .to_string(),
            count: group["count"].as_u64().unwrap_or(0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_response() -> serde_json::Value {
        serde_json::json!({ "data": { "viewer": { "accounts": [{
            "total": [{ "count": 120, "sum": { "visits": 60 } }],
            "topPaths": [
                { "count": 90, "dimensions": { "requestPath": "/" } },
                { "count": 30, "dimensions": { "requestPath": "/about" } },
            ],
        }] } } })
    }

    #[test]
    fn totals_are_read_from_the_summary_group() {
        let totals = parse_totals(&sample_response());
        assert_eq!((totals.page_views, totals.visits), (120, 60));
        assert_eq!(totals.pages_per_visit(), Some(2.0));
    }

    #[test]
    fn missing_data_yields_zero_totals_and_no_pages() {
        let empty = serde_json::json!({});
        let totals = parse_totals(&empty);
        assert_eq!((totals.page_views, totals.visits), (0, 0));
        assert_eq!(totals.pages_per_visit(), None);
        assert!(parse_top_pages(&empty).is_empty());
    }

    #[test]
    fn top_pages_keep_the_api_order() {
        let pages = parse_top_pages(&sample_response());
        let labels: Vec<&str> = pages.iter().map(|page| page.label.as_str()).collect();
        assert_eq!(labels, ["/", "/about"]);
        assert_eq!(pages[0].count, 90);
    }
}
