use crate::header::{WIDTH, paint};

const CARD_W: usize = 20;
const PANEL_W: usize = 31;
const GAP: &str = "  ";
const LABEL_W: usize = 12;
const BAR_W: usize = 7;
const COUNT_W: usize = 7;

fn account_node(response: &serde_json::Value) -> Option<&serde_json::Value> {
    response["data"]["viewer"]["accounts"].as_array()?.first()
}

fn totals(response: &serde_json::Value) -> (u64, u64) {
    account_node(response)
        .and_then(|account| account["total"].as_array())
        .and_then(|groups| groups.first())
        .map(|group| {
            (
                group["count"].as_u64().unwrap_or(0),
                group["sum"]["visits"].as_u64().unwrap_or(0),
            )
        })
        .unwrap_or((0, 0))
}

fn top_pages(response: &serde_json::Value) -> Vec<(String, u64)> {
    account_node(response)
        .and_then(|account| account["topPaths"].as_array())
        .map(|groups| {
            groups
                .iter()
                .map(|page| {
                    let path = page["dimensions"]["requestPath"].as_str().unwrap_or("?");
                    (path.to_string(), page["count"].as_u64().unwrap_or(0))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn print_dashboard(
    host: &str,
    period: &str,
    response: &serde_json::Value,
    countries: &[(String, u64)],
) {
    let (views, visits) = totals(response);
    let per_visit = if visits == 0 {
        "-".to_string()
    } else {
        format!("{:.1}", views as f64 / visits as f64)
    };

    println!(" {host} · {period}\n");

    let cards = [
        card("Page views", &commas(views)),
        card("Visits", &commas(visits)),
        card("Pages / visit", &per_visit),
    ];
    for row in 0..3 {
        let line = cards.iter().map(|c| c[row].as_str()).collect::<Vec<_>>();
        println!("{}", line.join(GAP));
    }
    println!();

    let left = panel("Top pages", &top_pages(response));
    let right = panel("Top countries (24h)", countries);
    let blank = " ".repeat(PANEL_W);
    for i in 0..left.len().max(right.len()) {
        let l = left.get(i).unwrap_or(&blank);
        let r = right.get(i).unwrap_or(&blank);
        println!("{l}{GAP}{r}");
    }
    println!("{}", "─".repeat(WIDTH));
}

fn box_top(title: &str, width: usize) -> String {
    let label = format!(" {title} ");
    let dashes = (width - 2).saturating_sub(label.chars().count());
    format!("┌{label}{}┐", "─".repeat(dashes))
}

fn box_row(content: &str, visible: usize, width: usize) -> String {
    format!("│{content}{}│", " ".repeat((width - 2).saturating_sub(visible)))
}

fn box_bottom(width: usize) -> String {
    format!("└{}┘", "─".repeat(width - 2))
}

fn card(title: &str, value: &str) -> [String; 3] {
    [
        box_top(title, CARD_W),
        box_row(
            &format!(" {}", paint(value)),
            1 + value.chars().count(),
            CARD_W,
        ),
        box_bottom(CARD_W),
    ]
}

fn panel(title: &str, entries: &[(String, u64)]) -> Vec<String> {
    let max = entries.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let mut lines = vec![box_top(title, PANEL_W)];

    if entries.is_empty() {
        lines.push(box_row(" no data", 8, PANEL_W));
    }
    for (name, count) in entries {
        let content = format!(
            " {:<LABEL_W$} {} {:>COUNT_W$}",
            truncate(name, LABEL_W),
            paint(&bar(*count, max, BAR_W)),
            commas(*count),
        );
        lines.push(box_row(&content, 1 + LABEL_W + 1 + BAR_W + 1 + COUNT_W, PANEL_W));
    }

    lines.push(box_bottom(PANEL_W));
    lines
}

/// Horizontal bar scaled against `max`, with eighth-block precision.
fn bar(count: u64, max: u64, width: usize) -> String {
    const PARTS: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
    let mut units = if max == 0 {
        0
    } else {
        (u128::from(count) * width as u128 * 8 / u128::from(max)) as usize
    };
    if count > 0 {
        units = units.max(1);
    }
    let full = (units / 8).min(width);
    let rem = if full < width { units % 8 } else { 0 };

    let mut s = "█".repeat(full);
    if rem > 0 {
        s.push(PARTS[rem]);
    }
    let used = full + usize::from(rem > 0);
    s.push_str(&" ".repeat(width - used));
    s
}

fn truncate(s: &str, width: usize) -> String {
    if s.chars().count() <= width {
        s.to_string()
    } else {
        s.chars().take(width - 1).collect::<String>() + "…"
    }
}

fn commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
