use std::time::Duration as StdDuration;

use chrono::{DateTime, Duration, Utc};

const ENDPOINT: &str = "https://api.cloudflare.com/client/v4/graphql";
const CONNECT_TIMEOUT: StdDuration = StdDuration::from_secs(10);
const REQUEST_TIMEOUT: StdDuration = StdDuration::from_secs(30);

/// Reject an empty identifier before it reaches the API.
fn require_nonempty(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} is empty"));
    }
    Ok(())
}

pub fn fetch_web_analytics(
    token: &str,
    account: &str,
    host: &str,
    since: DateTime<Utc>,
    until: DateTime<Utc>,
) -> Result<serde_json::Value, String> {
    require_nonempty("account id", account)?;
    require_nonempty("site host", host)?;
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
) -> Result<serde_json::Value, String> {
    let body = serde_json::json!({ "query": query, "variables": variables });
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build();
    let response = agent
        .post(ENDPOINT)
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(&body)
        .map_err(describe_request_error)?;

    let json: serde_json::Value = response
        .into_json()
        .map_err(|error| format!("cannot read Cloudflare response: {error}"))?;

    // Surface GraphQL errors from the body since Cloudflare returns 200 regardless
    if let Some(errors) = json.get("errors").and_then(|e| e.as_array()) {
        let message = errors
            .iter()
            .filter_map(|e| e.get("message").and_then(|m| m.as_str()))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!("Cloudflare GraphQL error: {message}"));
    }

    Ok(json)
}

/// One-line description of a failed request. Never includes the token.
fn describe_request_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => format!("Cloudflare returned HTTP {code}"),
        ureq::Error::Transport(transport) => {
            format!("cannot reach Cloudflare: {:?}", transport.kind())
        }
    }
}

/// Raw response for the top countries by traffic over the trailing 24h window.
pub fn fetch_countries(
    token: &str,
    zone: &str,
    until: DateTime<Utc>,
) -> Result<serde_json::Value, String> {
    require_nonempty("zone id", zone)?;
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

    post_graphql(query, &variables, token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_identifiers_are_rejected() {
        assert!(require_nonempty("zone id", "").is_err());
        assert!(require_nonempty("zone id", "  ").is_err());
        assert!(require_nonempty("zone id", "abc").is_ok());
    }

    #[test]
    fn empty_account_fails_before_any_request() {
        let now = Utc::now();
        let error = fetch_web_analytics("t", " ", "host", now, now).unwrap_err();
        assert_eq!(error, "account id is empty");
    }

    #[test]
    fn empty_zone_fails_before_any_request() {
        let error = fetch_countries("t", "", Utc::now()).unwrap_err();
        assert_eq!(error, "zone id is empty");
    }
}
