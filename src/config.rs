/// Cloudflare credentials and the site to report on, read from the environment.
pub struct CloudflareConfig {
    pub api_token: String,
    pub account_id: String,
    pub site_host: String,
    pub zone_id: String,
}

impl CloudflareConfig {
    /// Load configuration, using a `.env` file in the project directory as a
    /// fallback when present. Fails on the first missing variable.
    pub fn from_environment() -> Result<Self, Box<dyn std::error::Error>> {
        dotenvy::from_path(env!("CARGO_MANIFEST_DIR").to_string() + "/.env").ok();

        Ok(Self {
            api_token: required_variable("CLOUDFLARE_API_TOKEN")?,
            account_id: required_variable("CLOUDFLARE_ACCOUNT_ID")?,
            site_host: required_variable("CLOUDFLARE_SITE_URL")?,
            zone_id: required_variable("CLOUDFLARE_ZONE_TAG")?,
        })
    }
}

fn required_variable(name: &str) -> Result<String, Box<dyn std::error::Error>> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}
