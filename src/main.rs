mod api;
mod header;
mod stats;

use chrono::{Duration, Utc};
use clap::Parser;
use header::heading;

#[derive(Parser)]
struct Args {
    /// Number of days to report on
    #[arg(long, default_value_t = 30)]
    days: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    heading();
    dotenvy::from_path(env!("CARGO_MANIFEST_DIR").to_string() + "/.env").ok();

    let token = std::env::var("CLOUDFLARE_API_TOKEN").map_err(|_| "set CLOUDFLARE_API_TOKEN")?;
    let account =
        std::env::var("CLOUDFLARE_ACCOUNT_ID").map_err(|_| "set CLOUDFLARE_ACCOUNT_ID")?;
    let host = std::env::var("CLOUDFLARE_SITE_URL").map_err(|_| "set CLOUDFLARE_SITE_URL")?;
    let zone = std::env::var("CLOUDFLARE_ZONE_TAG").map_err(|_| "set CLOUDFLARE_ZONE_TAG")?;

    let until = Utc::now();
    let since = until - Duration::days(i64::from(args.days));

    let response = api::fetch_web_analytics(&token, &account, &host, since, until)?;

    let period_label = format!("Last {} days", args.days);
    println!(
        "{}\n{}",
        period_label,
        "-".repeat(period_label.chars().count())
    );
    stats::print_totals(&response);
    stats::print_top_pages(&response);

    let countries = api::fetch_countries(&token, &zone, until)?;
    stats::print_top_countries(&countries);

    Ok(())
}
