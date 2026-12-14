use anyhow::{Result, anyhow};
use serde_json::Value;

pub fn print_json(value: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn number(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_u64)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "?".to_owned())
}

fn tags(value: &Value) -> String {
    value
        .get("tags")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(|tag| format!("#{tag}"))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

pub fn print_item(item: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(item);
    }
    println!("ID:          {}", text(item, "id"));
    println!("Title:       {}", text(item, "title"));
    println!(
        "Lifecycle:   {} v{}",
        text(item, "lifecycle"),
        number(item, "version")
    );
    println!("Updated:     {}", text(item, "updated_at"));
    let label_tags = tags(item);
    if !label_tags.is_empty() {
        println!("Tags:        {label_tags}");
    }
    let collections = item
        .get("collections")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    if !collections.is_empty() {
        println!("Collections: {collections}");
    }
    let body = text(item, "body");
    if !body.is_empty() {
        println!("Body:\n{body}");
    }
    Ok(())
}

pub fn print_list(items: &Value, quiet: bool, json: bool) -> Result<()> {
    if json {
        return print_json(items);
    }
    let Some(items) = items.as_array() else {
        return Err(anyhow!("items.list returned a non-array result"));
    };
    if quiet {
        for item in items {
            println!("{}", text(item, "id"));
        }
        return Ok(());
    }
    if items.is_empty() {
        println!("No items.");
        return Ok(());
    }
    println!(
        "{:<14} {:<10} {:>3} {:<20} TITLE",
        "ID", "LIFECYCLE", "VER", "UPDATED"
    );
    for item in items {
        println!(
            "{:<14} {:<10} {:>3} {:<20} {}",
            short_id(text(item, "id")),
            text(item, "lifecycle"),
            number(item, "version"),
            text(item, "updated_at"),
            text(item, "title"),
        );
    }
    Ok(())
}

pub fn print_search(page: &Value, quiet: bool, json: bool) -> Result<()> {
    if json {
        return print_json(page);
    }
    let items = page
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("search returned a non-array items field"))?;
    if quiet {
        for entry in items {
            if let Some(item) = entry.get("item") {
                println!("{}", text(item, "id"));
            }
        }
        return Ok(());
    }
    if items.is_empty() {
        println!("No matches.");
    } else {
        println!("{:<14} {:>7} {:<10} TITLE", "ID", "SCORE", "LIFECYCLE");
        for entry in items {
            let item = entry.get("item").unwrap_or(&Value::Null);
            println!(
                "{:<14} {:>7.3} {:<10} {}",
                short_id(text(item, "id")),
                entry.get("score").and_then(Value::as_f64).unwrap_or(0.0),
                text(item, "lifecycle"),
                text(item, "title"),
            );
        }
    }
    println!(
        "total={} shown={} has_more={} next_cursor={}",
        number(page, "total"),
        items.len(),
        page.get("has_more")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        page.get("next_cursor")
            .and_then(Value::as_str)
            .unwrap_or("-"),
    );
    Ok(())
}

pub fn print_history(versions: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(versions);
    }
    let versions = versions
        .as_array()
        .ok_or_else(|| anyhow!("history returned a non-array result"))?;
    if versions.is_empty() {
        println!("No history.");
        return Ok(());
    }
    println!("{:>3} {:<20} TITLE", "VER", "UPDATED");
    for version in versions {
        println!(
            "{:>3} {:<20} {}",
            number(version, "version"),
            text(version, "updated_at"),
            text(version, "title"),
        );
    }
    Ok(())
}

pub fn print_collections(collections: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(collections);
    }
    let collections = collections
        .as_array()
        .ok_or_else(|| anyhow!("collections.list returned a non-array result"))?;
    if collections.is_empty() {
        println!("No collections.");
        return Ok(());
    }
    println!("{:<28} NAME", "ID");
    for collection in collections {
        println!(
            "{:<28} {}",
            text(collection, "id"),
            text(collection, "name"),
        );
    }
    Ok(())
}

pub fn print_views(views: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(views);
    }
    let views = views
        .as_array()
        .ok_or_else(|| anyhow!("views.list returned a non-array result"))?;
    if views.is_empty() {
        println!("No saved views.");
        return Ok(());
    }
    println!("{:<28} {:<18} NAME", "ID", "SORT");
    for view in views {
        println!(
            "{:<28} {:<18} {}",
            text(view, "id"),
            text(view, "sort"),
            text(view, "name"),
        );
    }
    Ok(())
}

pub fn print_assets(assets: &Value, json: bool) -> Result<()> {
    if json {
        return print_json(assets);
    }
    let assets = assets
        .as_array()
        .ok_or_else(|| anyhow!("assets.list returned a non-array result"))?;
    if assets.is_empty() {
        println!("No assets.");
        return Ok(());
    }
    println!("{:<12} {:>10} {:<12} NAME", "ID", "SIZE", "MIME");
    for asset in assets {
        println!(
            "{:<12} {:>10} {:<12} {}",
            short_id(text(asset, "id")),
            number(asset, "size"),
            text(asset, "mime"),
            text(asset, "name"),
        );
    }
    Ok(())
}

pub fn short_id(id: &str) -> String {
    if id.chars().count() <= 12 {
        id.to_owned()
    } else {
        format!("{}…", id.chars().take(12).collect::<String>())
    }
}
