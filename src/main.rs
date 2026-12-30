mod api;
mod config;
mod dashboard;
mod demo;
mod header;
mod stats;
mod theme;
mod widgets;

use std::io::{self, Write};
use std::process::ExitCode;

use chrono::{Duration, Utc};
use clap::Parser;

use config::CloudflareConfig;
use stats::AnalyticsReport;

const MAX_DAYS: u32 = 365;

#[derive(Parser)]
struct Args {
    /// Number of days to report on (1 to 365)
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(1..=i64::from(MAX_DAYS)))]
    days: u32,

    /// Show sample data instead of calling Cloudflare (no credentials needed)
    #[arg(long)]
    demo: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // A failed write to stderr leaves nowhere else to report to.
            let _ = writeln!(io::stderr(), "beanstats: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), String> {
    // Gather everything before drawing, so a configuration or network error
    // is reported cleanly instead of after a half-printed dashboard.
    let report = if args.demo {
        demo::sample_report(args.days)
    } else {
        fetch_report(args.days)?
    };

    let output = format!("{}{}", header::render_banner(), dashboard::render(&report));
    write_output(&mut io::stdout().lock(), &output)
}

/// Write the text and a final newline. A closed pipe (`beanstats | head`) is a
/// normal way to stop, so it is not an error.
fn write_output(out: &mut impl Write, text: &str) -> Result<(), String> {
    let result = out
        .write_all(text.as_bytes())
        .and_then(|()| {
            if text.ends_with('\n') {
                Ok(())
            } else {
                out.write_all(b"\n")
            }
        })
        .and_then(|()| out.flush());
    match result {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(format!("cannot write output: {error}"))
        }
        _ => Ok(()),
    }
}

fn fetch_report(days: u32) -> Result<AnalyticsReport, String> {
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
    let countries = api::fetch_countries(&config.api_token, &config.zone_id, period_end)?;

    Ok(AnalyticsReport {
        site_host: config.site_host,
        period_label: format!("last {days} days"),
        totals: stats::parse_totals(&web_analytics)?,
        top_pages: stats::parse_top_pages(&web_analytics)?,
        top_countries: stats::parse_countries(&countries)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Broken(io::ErrorKind);

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(self.0))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn output_gets_a_trailing_newline() {
        let mut out = Vec::new();
        write_output(&mut out, "hi").unwrap();
        assert_eq!(out, b"hi\n");
        let mut out = Vec::new();
        write_output(&mut out, "hi\n").unwrap();
        assert_eq!(out, b"hi\n");
    }

    #[test]
    fn broken_pipe_is_quiet() {
        assert!(write_output(&mut Broken(io::ErrorKind::BrokenPipe), "x").is_ok());
    }

    #[test]
    fn other_write_errors_are_reported() {
        assert!(write_output(&mut Broken(io::ErrorKind::PermissionDenied), "x").is_err());
    }

    #[test]
    fn days_are_bounded() {
        assert!(Args::try_parse_from(["beanstats", "--days", "0"]).is_err());
        assert!(Args::try_parse_from(["beanstats", "--days", "366"]).is_err());
        assert_eq!(
            Args::try_parse_from(["beanstats", "--days", "365"])
                .unwrap()
                .days,
            365
        );
        assert_eq!(
            Args::try_parse_from(["beanstats", "--days", "1"])
                .unwrap()
                .days,
            1
        );
    }
}
