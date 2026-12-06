use chrono::{DateTime, Duration, Utc};

use crate::stats::RankedEntry;

const ENDPOINT: &str = "https://api.cloudflare.com/client/v4/graphql";

pub fn fetch_web_analytics(
    token: &str,
    account: &str,
    host: &str,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let variables = serde_json::json!({
        "accountTag": account,
        "host": host,
        "since": since.to_rfc3339(),
        "until": until.to_rfc3339(),
    });

    let query = r#"
query($accountTag: String!, $host: String!, $since: Time!, $until: Time!) {
  viewer {
    accounts(filter: { accountTag: $accountTag }) {
      total: rumPageloadEventsAdaptiveGroups(
        limit: 1
        filter: {
          requestHost: $host
          datetime_geq: $since
          datetime_lt: $until
        }
      ) {
        count
        sum { visits }
      }
      topPaths: rumPageloadEventsAdaptiveGroups(
        limit: 10
        filter: {
          requestHost: $host
          datetime_geq: $since
          datetime_lt: $until
        }
        orderBy: [count_DESC]
      ) {
        count
        sum { visits }
        dimensions { requestPath }
      }
    }
  }
}
"#;

    post_graphql(query, &variables, token)
}

fn post_graphql(
    query: &str,
    variables: &serde_json::Value,
    token: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let body = serde_json::json!({ "query": query, "variables": variables });
    let response = ureq::post(ENDPOINT)
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(&body)?;

    let json: serde_json::Value = response.into_json()?;

    // Surface GraphQL errors from the body since Cloudflare returns 200 regardless
    if let Some(errors) = json.get("errors").and_then(|e| e.as_array()) {
        let message = errors
            .iter()
            .filter_map(|e| e.get("message").and_then(|m| m.as_str()))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!("Cloudflare GraphQL error: {message}").into());
    }

    Ok(json)
}

/// Top countries by traffic over the trailing 24h window.
pub fn fetch_countries(
    token: &str,
    zone: &str,
    until: DateTime<Utc>,
) -> Result<Vec<RankedEntry>, Box<dyn std::error::Error>> {
    let since = until - Duration::hours(24);
    let variables = serde_json::json!({
        "zoneTag": zone,
        "since": since.to_rfc3339(),
        "until": until.to_rfc3339(),
    });

    let query = r#"
query($zoneTag: String!, $since: Time!, $until: Time!) {
  viewer {
    zones(filter: { zoneTag: $zoneTag }) {
      byCountry: httpRequestsAdaptiveGroups(
        limit: 10
        filter: {
          datetime_geq: $since
          datetime_lt: $until
          requestSource: "eyeball"
        }
        orderBy: [count_DESC]
      ) {
        count
        dimensions { clientCountryName }
      }
    }
  }
}
"#;

    let response = post_graphql(query, &variables, token)?;
    let mut countries = response["data"]["viewer"]["zones"]
        .as_array()
        .and_then(|zones| zones.first())
        .and_then(|zone| zone["byCountry"].as_array())
        .map(|groups| {
            groups
                .iter()
                .filter_map(|group| {
                    let country_name = group["dimensions"]["clientCountryName"]
                        .as_str()?
                        .to_string();
                    let count = group["count"].as_u64().unwrap_or(0);
                    Some(RankedEntry {
                        label: country_name,
                        count,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    countries.sort_by_key(|entry| std::cmp::Reverse(entry.count));
    Ok(countries)
}
