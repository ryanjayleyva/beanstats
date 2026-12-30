//! The numbers the dashboard shows, and how to extract them from the
//! Cloudflare responses. Missing or malformed data is an error, never zero.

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

fn first_account(response: &serde_json::Value) -> Result<&serde_json::Value, String> {
    response["data"]["viewer"]["accounts"]
        .as_array()
        .and_then(|accounts| accounts.first())
        .ok_or_else(|| "Cloudflare response has no account data".to_string())
}

fn first_zone(response: &serde_json::Value) -> Result<&serde_json::Value, String> {
    response["data"]["viewer"]["zones"]
        .as_array()
        .and_then(|zones| zones.first())
        .ok_or_else(|| "Cloudflare response has no zone data".to_string())
}

fn group_list<'a>(
    parent: &'a serde_json::Value,
    key: &str,
) -> Result<&'a Vec<serde_json::Value>, String> {
    parent[key]
        .as_array()
        .ok_or_else(|| format!("Cloudflare response is missing \"{key}\""))
}

fn count_of(group: &serde_json::Value) -> Result<u64, String> {
    group["count"]
        .as_u64()
        .ok_or_else(|| "Cloudflare response has a missing or invalid count".to_string())
}

/// Totals from the summary group. An empty summary list means the site had no
/// traffic in the period, which is valid and gives zero totals.
pub fn parse_totals(response: &serde_json::Value) -> Result<Totals, String> {
    let groups = group_list(first_account(response)?, "total")?;
    let Some(group) = groups.first() else {
        return Ok(Totals {
            page_views: 0,
            visits: 0,
        });
    };
    let visits = group["sum"]["visits"]
        .as_u64()
        .ok_or_else(|| "Cloudflare response has a missing or invalid visits".to_string())?;
    Ok(Totals {
        page_views: count_of(group)?,
        visits,
    })
}

pub fn parse_top_pages(response: &serde_json::Value) -> Result<Vec<RankedEntry>, String> {
    group_list(first_account(response)?, "topPaths")?
        .iter()
        .map(|group| {
            let label = group["dimensions"]["requestPath"]
                .as_str()
                .ok_or_else(|| "Cloudflare response has a page without a path".to_string())?;
            Ok(RankedEntry {
                label: label.to_string(),
                count: count_of(group)?,
            })
        })
        .collect()
}

/// Countries sorted by request count, largest first.
pub fn parse_countries(response: &serde_json::Value) -> Result<Vec<RankedEntry>, String> {
    let mut countries = group_list(first_zone(response)?, "byCountry")?
        .iter()
        .map(|group| {
            let label = group["dimensions"]["clientCountryName"]
                .as_str()
                .ok_or_else(|| "Cloudflare response has a country without a name".to_string())?;
            Ok(RankedEntry {
                label: label.to_string(),
                count: count_of(group)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    countries.sort_by_key(|entry| std::cmp::Reverse(entry.count));
    Ok(countries)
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

    fn country_response() -> serde_json::Value {
        serde_json::json!({ "data": { "viewer": { "zones": [{
            "byCountry": [
                { "count": 5, "dimensions": { "clientCountryName": "Peru" } },
                { "count": 9, "dimensions": { "clientCountryName": "Chile" } },
            ],
        }] } } })
    }

    #[test]
    fn totals_are_read_from_the_summary_group() {
        let totals = parse_totals(&sample_response()).unwrap();
        assert_eq!((totals.page_views, totals.visits), (120, 60));
        assert_eq!(totals.pages_per_visit(), Some(2.0));
    }

    #[test]
    fn missing_data_is_an_error() {
        let empty = serde_json::json!({});
        assert!(parse_totals(&empty).is_err());
        assert!(parse_top_pages(&empty).is_err());
        assert!(parse_countries(&empty).is_err());
    }

    #[test]
    fn empty_account_list_is_an_error() {
        let response = serde_json::json!({ "data": { "viewer": { "accounts": [] } } });
        assert!(parse_totals(&response).is_err());
    }

    #[test]
    fn empty_summary_means_zero_traffic() {
        let response = serde_json::json!({ "data": { "viewer": { "accounts": [{
            "total": [], "topPaths": [],
        }] } } });
        let totals = parse_totals(&response).unwrap();
        assert_eq!((totals.page_views, totals.visits), (0, 0));
        assert_eq!(totals.pages_per_visit(), None);
        assert!(parse_top_pages(&response).unwrap().is_empty());
    }

    #[test]
    fn malformed_counts_are_errors() {
        let response = serde_json::json!({ "data": { "viewer": { "accounts": [{
            "total": [{ "count": "many", "sum": { "visits": 1 } }],
            "topPaths": [{ "count": 1, "dimensions": {} }],
        }] } } });
        assert!(parse_totals(&response).is_err());
        assert!(parse_top_pages(&response).is_err());

        let no_visits = serde_json::json!({ "data": { "viewer": { "accounts": [{
            "total": [{ "count": 4 }],
        }] } } });
        assert!(parse_totals(&no_visits).is_err());
    }

    #[test]
    fn top_pages_keep_the_api_order() {
        let pages = parse_top_pages(&sample_response()).unwrap();
        let labels: Vec<&str> = pages.iter().map(|page| page.label.as_str()).collect();
        assert_eq!(labels, ["/", "/about"]);
        assert_eq!(pages[0].count, 90);
    }

    #[test]
    fn countries_are_sorted_largest_first() {
        let countries = parse_countries(&country_response()).unwrap();
        let labels: Vec<&str> = countries.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, ["Chile", "Peru"]);
    }

    #[test]
    fn country_without_a_name_is_an_error() {
        let response = serde_json::json!({ "data": { "viewer": { "zones": [{
            "byCountry": [{ "count": 5, "dimensions": {} }],
        }] } } });
        assert!(parse_countries(&response).is_err());
    }
}
