/// Cloudflare credentials and the site to report on, read from the environment.
pub struct CloudflareConfig {
    pub api_token: String,
    pub account_id: String,
    pub site_host: String,
    pub zone_id: String,
}

impl CloudflareConfig {
    /// Load configuration, using a `.env` file in the working directory as a
    /// fallback when present. Fails on the first missing or empty variable.
    pub fn from_environment() -> Result<Self, String> {
        match dotenvy::from_path(".env") {
            Ok(()) => {}
            Err(dotenvy::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot read .env: {error}")),
        }
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self {
            api_token: required_variable(&lookup, "CLOUDFLARE_API_TOKEN")?,
            account_id: required_variable(&lookup, "CLOUDFLARE_ACCOUNT_ID")?,
            site_host: required_variable(&lookup, "CLOUDFLARE_SITE_URL")?,
            zone_id: required_variable(&lookup, "CLOUDFLARE_ZONE_TAG")?,
        })
    }
}

fn required_variable(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &str,
) -> Result<String, String> {
    match lookup(name) {
        Some(value) if !value.trim().is_empty() => Ok(value.trim().to_string()),
        _ => Err(format!("set {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup_with<'a>(missing: &'a str, blank: &'a str) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            if name == missing {
                None
            } else if name == blank {
                Some("  ".to_string())
            } else {
                Some(format!(" {name}-value "))
            }
        }
    }

    #[test]
    fn complete_environment_is_trimmed() {
        let config = CloudflareConfig::from_lookup(lookup_with("", "")).unwrap();
        assert_eq!(config.api_token, "CLOUDFLARE_API_TOKEN-value");
        assert_eq!(config.zone_id, "CLOUDFLARE_ZONE_TAG-value");
    }

    #[test]
    fn missing_variable_is_named() {
        let error = CloudflareConfig::from_lookup(lookup_with("CLOUDFLARE_SITE_URL", ""))
            .err()
            .unwrap();
        assert_eq!(error, "set CLOUDFLARE_SITE_URL");
    }

    #[test]
    fn blank_variable_is_rejected() {
        let error = CloudflareConfig::from_lookup(lookup_with("", "CLOUDFLARE_ACCOUNT_ID"))
            .err()
            .unwrap();
        assert_eq!(error, "set CLOUDFLARE_ACCOUNT_ID");
    }
}
