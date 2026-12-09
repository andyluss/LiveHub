//! SQLite adapter: append-only event journal + item projection.
//!
//! P0 uses a single-writer model (one short-lived connection per operation).
//! SQLite WAL + busy_timeout keeps reads/writes safe for a local daemon.

#![forbid(unsafe_code)]

use lh_domain::{Item, ItemEvent};
use lh_ports::{
    AuditEvent, ImportReport, ItemStore, SNAPSHOT_SCHEMA_VERSION, Snapshot, Stats, StoreError,
    StoredEvent,
};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct SqliteStore {
    path: PathBuf,
}

impl SqliteStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| StoreError::Backend(err.to_string()))?;
        }

        let conn = Connection::open(&path).map_err(db_error)?;
        conn.busy_timeout(Duration::from_secs(5))
            .map_err(db_error)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS events (
                global_seq     INTEGER PRIMARY KEY AUTOINCREMENT,
                event_id       TEXT NOT NULL UNIQUE,
                stream_id      TEXT NOT NULL,
                stream_seq     INTEGER NOT NULL,
                event_type     TEXT NOT NULL,
                payload_json   TEXT NOT NULL,
                recorded_at    TEXT NOT NULL,
                prev_hash      TEXT NOT NULL,
                hash           TEXT NOT NULL,
                UNIQUE (stream_id, stream_seq)
            );

            CREATE INDEX IF NOT EXISTS idx_events_stream
                ON events (stream_id, stream_seq);
            CREATE INDEX IF NOT EXISTS idx_events_recorded
                ON events (recorded_at);

            CREATE TABLE IF NOT EXISTS items (
                id          TEXT PRIMARY KEY,
                title       TEXT NOT NULL,
                body        TEXT NOT NULL,
                created_at  TEXT NOT NULL,
                updated_at  TEXT NOT NULL,
                version     INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_items_created
                ON items (created_at DESC, id DESC);
            "#,
        )
        .map_err(db_error)?;

        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn connect(&self) -> Result<Connection, StoreError> {
        let conn = Connection::open(&self.path).map_err(db_error)?;
        conn.busy_timeout(Duration::from_secs(5))
            .map_err(db_error)?;
        Ok(conn)
    }

    fn all_items(&self) -> Result<Vec<Item>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, body, created_at, updated_at, version
                 FROM items
                 ORDER BY created_at ASC, id ASC",
            )
            .map_err(db_error)?;
        let rows = stmt.query_map([], row_to_item).map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn all_events(&self) -> Result<Vec<StoredEvent>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT global_seq, event_id, stream_id, stream_seq, event_type,
                        payload_json, recorded_at, prev_hash, hash
                 FROM events
                 ORDER BY global_seq ASC",
            )
            .map_err(db_error)?;
        let rows = stmt.query_map([], row_to_event).map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }
}

impl ItemStore for SqliteStore {
    fn append_created(&self, event: &ItemEvent, item: &Item) -> Result<(), StoreError> {
        let payload = serde_json::to_string(event)
            .map_err(|err| StoreError::Serialization(err.to_string()))?;

        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;

        let stream_seq: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(stream_seq), 0) + 1
                 FROM events WHERE stream_id = ?1",
                params![item.id],
                |row| row.get(0),
            )
            .map_err(db_error)?;

        let prev_hash: String = tx
            .query_row(
                "SELECT hash FROM events ORDER BY global_seq DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?
            .unwrap_or_else(|| "genesis".to_owned());

        let event_id = ulid::Ulid::new().to_string();
        let recorded_at = item.created_at.clone();
        let event_type = event_type(event);
        let hash = event_hash(&prev_hash, &event_id, &payload, &recorded_at);

        tx.execute(
            "INSERT INTO events
                (event_id, stream_id, stream_seq, event_type, payload_json,
                 recorded_at, prev_hash, hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                event_id,
                item.id,
                stream_seq,
                event_type,
                payload,
                recorded_at,
                prev_hash,
                hash
            ],
        )
        .map_err(db_error)?;

        tx.execute(
            "INSERT INTO items (id, title, body, created_at, updated_at, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                body = excluded.body,
                updated_at = excluded.updated_at,
                version = excluded.version",
            params![
                item.id,
                item.title,
                item.body,
                item.created_at,
                item.updated_at,
                item.version as i64
            ],
        )
        .map_err(db_error)?;

        tx.commit().map_err(db_error)
    }

    fn list_items(&self, limit: usize) -> Result<Vec<Item>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, body, created_at, updated_at, version
                 FROM items
                 ORDER BY created_at DESC, id DESC
                 LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![limit_to_i64(limit)], row_to_item)
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn search_items(&self, query: &str, limit: usize) -> Result<Vec<Item>, StoreError> {
        let pattern = format!("%{}%", escape_like(query));
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                r"SELECT id, title, body, created_at, updated_at, version
                  FROM items
                  WHERE title LIKE ?1 ESCAPE '\'
                     OR body  LIKE ?1 ESCAPE '\'
                  ORDER BY updated_at DESC, id DESC
                  LIMIT ?2",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![pattern, limit_to_i64(limit)], row_to_item)
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn get_item(&self, id: &str) -> Result<Option<Item>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, title, body, created_at, updated_at, version
             FROM items WHERE id = ?1",
            params![id],
            row_to_item,
        )
        .optional()
        .map_err(db_error)
    }

    fn recent_events(&self, limit: usize) -> Result<Vec<AuditEvent>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT global_seq, event_id, event_type, payload_json,
                        recorded_at, hash
                 FROM events
                 ORDER BY global_seq DESC
                 LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![limit_to_i64(limit)], |row| {
                let payload: String = row.get(3)?;
                let item_id = serde_json::from_str::<ItemEvent>(&payload)
                    .ok()
                    .map(|event| match event {
                        ItemEvent::Created { item } => item.id,
                    });
                Ok(AuditEvent {
                    seq: row.get(0)?,
                    event_id: row.get(1)?,
                    event_type: row.get(2)?,
                    item_id,
                    recorded_at: row.get(4)?,
                    hash: row.get(5)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn stats(&self) -> Result<Stats, StoreError> {
        let conn = self.connect()?;
        let items = conn
            .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
            .map_err(db_error)?;
        let events = conn
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .map_err(db_error)?;
        Ok(Stats { items, events })
    }

    fn export_snapshot(&self, exported_at: &str) -> Result<Snapshot, StoreError> {
        Ok(Snapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            exported_at: exported_at.to_owned(),
            items: self.all_items()?,
            events: self.all_events()?,
        })
    }

    fn import_snapshot(&self, snapshot: &Snapshot) -> Result<ImportReport, StoreError> {
        if snapshot.schema_version != SNAPSHOT_SCHEMA_VERSION {
            return Err(StoreError::InvalidSnapshot(format!(
                "unsupported schema_version {} (expected {})",
                snapshot.schema_version, SNAPSHOT_SCHEMA_VERSION
            )));
        }

        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;

        let item_count: i64 = tx
            .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
            .map_err(db_error)?;
        let event_count: i64 = tx
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .map_err(db_error)?;
        if item_count > 0 || event_count > 0 {
            return Err(StoreError::NotEmpty);
        }

        for event in &snapshot.events {
            tx.execute(
                "INSERT INTO events
                    (global_seq, event_id, stream_id, stream_seq, event_type,
                     payload_json, recorded_at, prev_hash, hash)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    event.global_seq,
                    event.event_id,
                    event.stream_id,
                    event.stream_seq,
                    event.event_type,
                    event.payload_json,
                    event.recorded_at,
                    event.prev_hash,
                    event.hash
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }

        for item in &snapshot.items {
            tx.execute(
                "INSERT INTO items (id, title, body, created_at, updated_at, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    item.id,
                    item.title,
                    item.body,
                    item.created_at,
                    item.updated_at,
                    item.version as i64
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }

        tx.commit().map_err(db_error)?;
        Ok(ImportReport {
            items: snapshot.items.len(),
            events: snapshot.events.len(),
        })
    }
}

fn event_type(event: &ItemEvent) -> &'static str {
    match event {
        ItemEvent::Created { .. } => "item.created",
    }
}

fn event_hash(prev_hash: &str, event_id: &str, payload: &str, recorded_at: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(prev_hash.as_bytes());
    hasher.update(b"|");
    hasher.update(event_id.as_bytes());
    hasher.update(b"|");
    hasher.update(recorded_at.as_bytes());
    hasher.update(b"|");
    hasher.update(payload.as_bytes());
    hasher.finalize().to_hex().to_string()
}

fn row_to_item(row: &Row<'_>) -> rusqlite::Result<Item> {
    Ok(Item {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        version: row.get::<_, i64>(5)? as u64,
    })
}

fn row_to_event(row: &Row<'_>) -> rusqlite::Result<StoredEvent> {
    Ok(StoredEvent {
        global_seq: row.get(0)?,
        event_id: row.get(1)?,
        stream_id: row.get(2)?,
        stream_seq: row.get(3)?,
        event_type: row.get(4)?,
        payload_json: row.get(5)?,
        recorded_at: row.get(6)?,
        prev_hash: row.get(7)?,
        hash: row.get(8)?,
    })
}

fn limit_to_i64(limit: usize) -> i64 {
    limit.min(i64::MAX as usize) as i64
}

fn escape_like(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '%' => out.push_str("\\%"),
            '_' => out.push_str("\\_"),
            _ => out.push(ch),
        }
    }
    out
}

fn db_error(err: rusqlite::Error) -> StoreError {
    StoreError::Backend(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lh_domain::{CommandContext, ItemCommand, decide};
    use tempfile::tempdir;

    fn make_item(title: &str, id: &str) -> (Item, ItemEvent) {
        let decision = decide(
            ItemCommand::Create {
                title: title.to_owned(),
                body: "hello world".to_owned(),
            },
            &CommandContext {
                id: id.to_owned(),
                now: "2026-12-09T07:00:00Z".to_owned(),
            },
        )
        .expect("valid command");
        let event = decision.events[0].clone();
        let ItemEvent::Created { item } = &event;
        (item.clone(), event)
    }

    #[test]
    fn append_list_search_and_audit() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open store");
        let (item, event) = make_item("  Local-first notes  ", "01JTESTITEM000000000000001");

        store.append_created(&event, &item).expect("append");

        let items = store.list_items(10).expect("list");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Local-first notes");

        let hits = store.search_items("local", 10).expect("search");
        assert_eq!(hits.len(), 1);

        let misses = store.search_items("nomatch", 10).expect("search");
        assert!(misses.is_empty());

        let audit = store.recent_events(10).expect("audit");
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].event_type, "item.created");
        assert_eq!(
            audit[0].item_id.as_deref(),
            Some("01JTESTITEM000000000000001")
        );

        let stats = store.stats().expect("stats");
        assert_eq!(stats.items, 1);
        assert_eq!(stats.events, 1);
    }

    #[test]
    fn export_and_restore_into_empty_vault() {
        let dir = tempdir().expect("temp dir");
        let source = SqliteStore::open(dir.path().join("source.sqlite")).expect("open source");
        let (item, event) = make_item("Portable", "01JTESTITEM000000000000002");
        source.append_created(&event, &item).expect("append");

        let snapshot = source
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("export");
        assert_eq!(snapshot.schema_version, 1);
        assert_eq!(snapshot.items.len(), 1);
        assert_eq!(snapshot.events.len(), 1);
        assert_eq!(snapshot.events[0].prev_hash, "genesis");
        assert_eq!(snapshot.events[0].hash.len(), 64);
        let expected = event_hash(
            "genesis",
            &snapshot.events[0].event_id,
            &snapshot.events[0].payload_json,
            &snapshot.events[0].recorded_at,
        );
        assert_eq!(snapshot.events[0].hash, expected);

        let target = SqliteStore::open(dir.path().join("target.sqlite")).expect("open target");
        let report = target.import_snapshot(&snapshot).expect("import");
        assert_eq!(report.items, 1);
        assert_eq!(report.events, 1);
        assert_eq!(target.list_items(10).expect("list").len(), 1);

        let second = target.import_snapshot(&snapshot);
        assert!(matches!(second, Err(StoreError::NotEmpty)));
    }

    #[test]
    fn rejects_invalid_snapshot_version() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let mut snapshot = Snapshot {
            schema_version: 1,
            exported_at: "2026-12-09T08:00:00Z".to_owned(),
            items: vec![],
            events: vec![],
        };
        snapshot.schema_version = 99;
        let result = store.import_snapshot(&snapshot);
        assert!(matches!(result, Err(StoreError::InvalidSnapshot(_))));
    }
}
