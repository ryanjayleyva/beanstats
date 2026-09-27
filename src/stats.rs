fn account_node(response: &serde_json::Value) -> Option<&serde_json::Value> {
    response["data"]["viewer"]["accounts"].as_array()?.first()
}

pub fn print_totals(response: &serde_json::Value) {
    let summary = account_node(response)
        .and_then(|account| account["total"].as_array())
        .and_then(|groups| groups.first());

    let (views, visits) = match summary {
        Some(group) => (
            group["count"].as_u64().unwrap_or(0),
            group["sum"]["visits"].as_u64().unwrap_or(0),
        ),
        None => (0, 0),
    };

    if views == 0 && visits == 0 {
        println!("No analytics data in this window");
    } else {
        println!("Page views: {views}   Visits: {visits}");
    }
}

pub fn print_top_pages(response: &serde_json::Value) {
    let Some(groups) = account_node(response).and_then(|account| account["topPaths"].as_array())
    else {
        return;
    };

    if groups.is_empty() {
        return;
    }

    println!("\nTop pages");
    for page in groups {
        let views = page["count"].as_u64().unwrap_or(0);
        let path = page["dimensions"]["requestPath"].as_str().unwrap_or("?");
        println!("{:>6}  {path}", views);
    }
}

pub fn print_top_countries(countries: &[(String, u64)]) {
    if countries.is_empty() {
        return;
    }

    println!("\nTop countries (previous 24 hours)");
    for (code, count) in countries {
        println!("{:>6}  {code}", count);
    }
}
