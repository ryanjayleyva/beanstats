use crossterm::style::Stylize;
use figlet_rs::FIGlet;

pub fn heading() {
    let heading_text = "BEANSTATS";
    let font = FIGlet::standard().expect("load standard font");
    let figure = font.convert(heading_text).expect("render heading");
    let figure_text = figure.to_string();
    let banner = figure_text.lines().map(str::trim_end).collect::<Vec<_>>();
    let width = banner.iter().map(|l| l.chars().count()).max().unwrap_or(0);

    let banner = banner.join("\n");
    // Space the words evenly so the tagline centers under the figlet banner
    let words = ["Between", "Commits", "and", "Coffee", "Analytics"];
    let total = words.iter().map(|w| w.chars().count()).sum::<usize>();
    let gap = width.saturating_sub(total) / (words.len() - 1);
    let ruler = "=".repeat(width);
    let tagline = format!("{}\n{ruler}", words.join(&" ".repeat(gap)));

    println!("{}\n{}", banner.bold(), tagline);
}
