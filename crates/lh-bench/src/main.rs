use std::{env, path::PathBuf, sync::Arc, time::Instant};

use lh_app::ItemService;
use lh_index_tantivy::TantivyIndex;
use lh_store_sqlite::SqliteStore;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut count = 100_000usize;
    let mut vault = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--count" => count = args.next().ok_or("missing --count")?.parse()?,
            "--vault" => vault = Some(PathBuf::from(args.next().ok_or("missing --vault")?)),
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let dir = match vault {
        Some(path) => {
            std::fs::create_dir_all(&path)?;
            tempfile::TempDir::new_in(path)?
        }
        None => tempfile::tempdir()?,
    };

    let store = SqliteStore::open(dir.path().join("vault.sqlite"))?;
    let search = TantivyIndex::open(dir.path().join("search"))?;
    let service = ItemService::with_search(store, Arc::new(search));

    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let title = format!("Benchmark item {index:06}");
        let body = format!(
            "LiveHub benchmark local-first knowledge item number {index}. 中文检索 审计 附件 关系。"
        );
        entries.push((title, body));
    }
    let started = Instant::now();
    service.import_items(entries)?;
    let insert_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let items = service.list_filtered(None, None, None, Some("updated"), Some(100))?;
    let list_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let page = service.search_page("benchmark 中文", None, 0, Some(20))?;
    let search_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let page_cursor = service.search_page_cursor(
        "benchmark 中文",
        None,
        page.next_cursor.as_deref().ok_or("missing cursor")?,
        Some(20),
    )?;
    let cursor_ms = started.elapsed().as_millis();

    println!(
        "{}",
        serde_json::json!({
            "count": count,
            "insert_ms": insert_ms,
            "list_ms": list_ms,
            "list_len": items.len(),
            "search_ms": search_ms,
            "search_total": page.total,
            "cursor_ms": cursor_ms,
            "cursor_total": page_cursor.total,
            "vault": dir.path().to_string_lossy(),
        })
    );
    Ok(())
}
