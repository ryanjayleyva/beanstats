mod api;
mod config;
mod dashboard;
mod demo;
mod header;
mod stats;
mod theme;
mod widgets;

use chrono::{Duration, Utc};
use clap::Parser;

use config::CloudflareConfig;
use stats::AnalyticsReport;

#[derive(Parser)]
struct Args {
    /// Number of days to report on
    #[arg(long, default_value_t = 30)]
    days: u32,

    /// Show sample data instead of calling Cloudflare (no credentials needed)
    #[arg(long)]
    demo: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Gather everything before drawing, so a configuration or network error
    // is reported cleanly instead of after a half-printed dashboard.
    let report = if args.demo {
        demo::sample_report(args.days)
    } else {
        fetch_report(args.days)?
    };

    print!("{}", header::render_banner());
    print!("{}", dashboard::render(&report));
    Ok(())
}

fn fetch_report(days: u32) -> Result<AnalyticsReport, Box<dyn std::error::Error>> {
    let config = CloudflareConfig::from_environment()?;

    let period_end = Utc::now();
    let period_start = period_end - Duration::days(i64::from(days));

    let web_analytics = api::fetch_web_analytics(
        &config.api_token,
        &config.account_id,
        &config.site_host,
        period_start,
        period_end,
    )?;
    let top_countries = api::fetch_countries(&config.api_token, &config.zone_id, period_end)?;

    Ok(AnalyticsReport {
        site_host: config.site_host,
        period_label: format!("last {days} days"),
        totals: stats::parse_totals(&web_analytics),
        top_pages: stats::parse_top_pages(&web_analytics),
        top_countries,
    })
}
