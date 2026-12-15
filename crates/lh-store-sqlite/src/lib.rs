//! SQLite adapter: append-only event journal + item projection.
//!
//! P0/P1 use a single-writer model (one short-lived connection per operation).
//! SQLite WAL + busy_timeout keeps reads/writes safe for a local daemon.

#![forbid(unsafe_code)]

use base64::Engine;
use lh_domain::{Item, ItemEvent, Lifecycle, evolve, replay};
use lh_ports::{
    Asset, AuditCheckpoint, AuditEvent, AuditIssue, AuditIssueKind, AuditVerification, Backlink,
    Backup, BookmarkFacet, BookmarkFacets, BookmarkFilter, BookmarkListResult, BookmarkStore,
    Collection, Diagnostics, EventSyncPlan, ImportBatchReport, ImportReport, ImportRun,
    ImportSource, ItemStore, ItemVersion, MergeConflict, MergeReport, RemovedItem, RestoreChange,
    RestoreChangeKind, RestoreManifest, SNAPSHOT_SCHEMA_VERSION, SavedView, Snapshot,
    SnapshotAsset, SnapshotBookmarks, StagedBookmark, StagedBookmarkInput, Stats, StoreError,
    StoredEvent, SyncApplyReport, SyncConflict, SyncConflictPolicy, SyncFieldChoice, SyncFieldSide,
    SyncPack, SyncPeer, SyncStatus,
};
use rusqlite::types::{Type, Value as SqlValue};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX_AUDIT_ERRORS: usize = 50;

#[derive(Debug, Clone)]
pub struct SqliteStore {
    path: PathBuf,
    device_id: String,
    hlc: Arc<Mutex<HlcState>>,
}

#[derive(Debug, Default)]
struct HlcState {
    last_ms: u64,
    counter: u32,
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
                hlc            TEXT NOT NULL DEFAULT '',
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
                version     INTEGER NOT NULL,
                lifecycle   TEXT NOT NULL DEFAULT 'active',
                tags_json        TEXT NOT NULL DEFAULT '[]',
                collections_json TEXT NOT NULL DEFAULT '[]',
                relations_json   TEXT NOT NULL DEFAULT '[]',
                blocks_json      TEXT NOT NULL DEFAULT '{}'
            );

            CREATE TABLE IF NOT EXISTS audit_checkpoints (
                checkpoint_id   TEXT PRIMARY KEY,
                schema_version  INTEGER NOT NULL,
                created_at      TEXT NOT NULL,
                head_seq        INTEGER NOT NULL,
                head_hash       TEXT NOT NULL,
                event_count     INTEGER NOT NULL,
                note            TEXT,
                checkpoint_hash TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS collections (
                id         TEXT PRIMARY KEY,
                name       TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sync_peers (
                id              TEXT PRIMARY KEY,
                name            TEXT NOT NULL,
                url             TEXT NOT NULL,
                token           TEXT NOT NULL,
                since_seq       INTEGER NOT NULL DEFAULT 0,
                remote_head     INTEGER NOT NULL DEFAULT 0,
                enabled         INTEGER NOT NULL DEFAULT 1,
                last_synced_at  TEXT,
                last_error      TEXT,
                created_at      TEXT NOT NULL,
                updated_at      TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS item_collections (
                item_id       TEXT NOT NULL,
                collection_id TEXT NOT NULL,
                PRIMARY KEY (item_id, collection_id)
            );

            CREATE TABLE IF NOT EXISTS item_relations (
                from_id   TEXT NOT NULL,
                predicate TEXT NOT NULL,
                to_id     TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY (from_id, predicate, to_id)
            );

            CREATE INDEX IF NOT EXISTS idx_item_relations_target
                ON item_relations (to_id);

            CREATE TABLE IF NOT EXISTS assets (
                id         TEXT PRIMARY KEY,
                name       TEXT NOT NULL,
                mime       TEXT NOT NULL,
                size       INTEGER NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS saved_views (
                id         TEXT PRIMARY KEY,
                name       TEXT NOT NULL,
                query      TEXT NOT NULL,
                lifecycle  TEXT,
                tag        TEXT,
                collection TEXT,
                sort       TEXT NOT NULL,
                layout     TEXT,
                columns    TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS import_sources (
                id                TEXT PRIMARY KEY,
                kind              TEXT NOT NULL,
                source_key        TEXT NOT NULL,
                profile_label     TEXT NOT NULL,
                profile_name      TEXT,
                created_at        TEXT NOT NULL,
                last_scanned_at   TEXT NOT NULL,
                UNIQUE (kind, source_key)
            );

            CREATE TABLE IF NOT EXISTS import_runs (
                id          TEXT PRIMARY KEY,
                source_id   TEXT NOT NULL,
                status      TEXT NOT NULL,
                total       INTEGER NOT NULL DEFAULT 0,
                processed   INTEGER NOT NULL DEFAULT 0,
                inserted    INTEGER NOT NULL DEFAULT 0,
                updated     INTEGER NOT NULL DEFAULT 0,
                skipped     INTEGER NOT NULL DEFAULT 0,
                started_at  TEXT NOT NULL,
                finished_at TEXT,
                error       TEXT
            );

            CREATE TABLE IF NOT EXISTS bookmark_entries (
                id                    TEXT PRIMARY KEY,
                source_id             TEXT NOT NULL,
                external_id           TEXT NOT NULL,
                root                  TEXT NOT NULL,
                folder_path_json      TEXT NOT NULL,
                title                 TEXT NOT NULL,
                url_raw               TEXT NOT NULL,
                url_key               TEXT NOT NULL,
                domain                TEXT NOT NULL DEFAULT '',
                date_added            TEXT,
                date_last_used        TEXT,
                status                TEXT NOT NULL DEFAULT 'new',
                target_tags_json      TEXT NOT NULL DEFAULT '[]',
                target_collections_json TEXT NOT NULL DEFAULT '[]',
                item_id               TEXT,
                imported_at           TEXT NOT NULL,
                updated_at            TEXT NOT NULL,
                UNIQUE (source_id, external_id)
            );

            CREATE INDEX IF NOT EXISTS idx_bookmark_entries_source
                ON bookmark_entries (source_id, updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_bookmark_entries_url
                ON bookmark_entries (url_key);
            CREATE INDEX IF NOT EXISTS idx_bookmark_entries_item
                ON bookmark_entries (item_id);
            CREATE INDEX IF NOT EXISTS idx_import_runs_started
                ON import_runs (started_at DESC);

            CREATE INDEX IF NOT EXISTS idx_items_created
                ON items (created_at DESC, id DESC);
            "#,
        )
        .map_err(db_error)?;

        ensure_event_columns(&conn)?;
        ensure_item_columns(&conn)?;
        ensure_collection_columns(&conn)?;
        ensure_saved_view_columns(&conn)?;
        ensure_sync_peer_columns(&conn)?;
        ensure_bookmark_columns(&conn)?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_items_lifecycle ON items (lifecycle)",
            [],
        )
        .map_err(db_error)?;

        let device_id = load_or_create_device_id(&path);
        let store = Self {
            path,
            device_id,
            hlc: Arc::new(Mutex::new(HlcState::default())),
        };
        store.sync_derived_indexes()?;
        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn sync_derived_indexes(&self) -> Result<(), StoreError> {
        self.ensure_collections_from_items()?;
        let conn = self.connect()?;
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM item_relations", [], |row| row.get(0))
            .map_err(db_error)?;
        if count == 0 {
            self.rebuild_relation_index()?;
        }
        Ok(())
    }

    fn ensure_collections_from_items(&self) -> Result<(), StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT collections_json FROM items")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(db_error)?;
        let mut names = Vec::new();
        for row in rows {
            let json = row.map_err(db_error)?;
            let values: Vec<String> = serde_json::from_str(&json).unwrap_or_default();
            names.extend(values);
        }
        drop(stmt);
        if names.is_empty() {
            return Ok(());
        }
        let now = now_rfc3339();
        self.ensure_collections(&names, &now)?;
        self.rebuild_item_collection_links()
    }

    fn rebuild_item_collection_links(&self) -> Result<(), StoreError> {
        let items = self.all_items()?;
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        tx.execute("DELETE FROM item_collections", [])
            .map_err(db_error)?;
        for item in &items {
            sync_item_collections(&tx, item)?;
        }
        tx.commit().map_err(db_error)
    }

    fn rebuild_relation_index(&self) -> Result<(), StoreError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        let mut stmt = tx
            .prepare("SELECT id, relations_json FROM items")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db_error)?;
        let mut relations = Vec::new();
        for row in rows {
            let (id, relations_json) = row.map_err(db_error)?;
            let values: Vec<lh_domain::ItemRelation> =
                serde_json::from_str(&relations_json).unwrap_or_default();
            for relation in values {
                relations.push((id.clone(), relation.predicate, relation.target_id));
            }
        }
        drop(stmt);
        tx.execute("DELETE FROM item_relations", [])
            .map_err(db_error)?;
        let now = now_rfc3339();
        for (from_id, predicate, to_id) in relations {
            tx.execute(
                "INSERT OR IGNORE INTO item_relations (from_id, predicate, to_id, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![from_id, predicate, to_id, now],
            )
            .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)
    }

    fn item_states(&self, id: &str) -> Result<Vec<(u64, Item)>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT payload_json FROM events WHERE stream_id = ?1 ORDER BY stream_seq")
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![id], |row| row.get::<_, String>(0))
            .map_err(db_error)?;
        let mut state: Option<Item> = None;
        let mut versions = Vec::new();
        for row in rows {
            let payload = row.map_err(db_error)?;
            let event: ItemEvent = serde_json::from_str(&payload)
                .map_err(|e| StoreError::InvalidEvent(e.to_string()))?;
            state = evolve(state.as_ref(), &event);
            if let Some(item) = state.as_ref() {
                versions.push((item.version, item.clone()));
            }
        }
        Ok(versions)
    }

    fn backups_dir(&self) -> PathBuf {
        self.path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("backups")
    }

    fn assets_dir(&self) -> PathBuf {
        self.path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("assets")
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
                "SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
                 FROM items
                 ORDER BY created_at ASC, id ASC",
            )
            .map_err(db_error)?;
        let rows = stmt.query_map([], row_to_item).map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn next_hlc(&self) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        let mut state = self
            .hlc
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if now > state.last_ms {
            state.last_ms = now;
            state.counter = 0;
        } else {
            state.counter = state.counter.saturating_add(1);
        }
        format!(
            "{:013}-{:05}-{}",
            state.last_ms, state.counter, self.device_id
        )
    }

    fn observe_hlc(&self, hlc: &str) {
        let mut parts = hlc.split('-');
        let Some(ms) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
            return;
        };
        let Some(counter) = parts.next().and_then(|value| value.parse::<u32>().ok()) else {
            return;
        };
        let mut state = self
            .hlc
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if ms > state.last_ms {
            state.last_ms = ms;
            state.counter = counter;
        } else if ms == state.last_ms {
            state.counter = state.counter.max(counter);
        }
    }

    fn current_head(&self) -> Result<(i64, String), StoreError> {
        let conn = self.connect()?;
        let head: Option<(i64, String)> = conn
            .query_row(
                "SELECT global_seq, hash FROM events ORDER BY global_seq DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db_error)?;
        Ok(head.unwrap_or((0, "genesis".to_owned())))
    }

    fn all_snapshot_assets(&self) -> Result<Vec<SnapshotAsset>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT id, name, mime, size, created_at FROM assets ORDER BY created_at, id")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)? as usize,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(db_error)?;
        let mut assets = Vec::new();
        for row in rows {
            let (id, name, mime, size, created_at) = row.map_err(db_error)?;
            let bytes = std::fs::read(self.assets_dir().join(&id))
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            assets.push(SnapshotAsset {
                id,
                name,
                mime,
                size,
                created_at,
                data_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
            });
        }
        Ok(assets)
    }

    fn all_events(&self) -> Result<Vec<StoredEvent>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT global_seq, event_id, stream_id, stream_seq, event_type,
                        payload_json, recorded_at, hlc, prev_hash, hash
                 FROM events
                 ORDER BY global_seq ASC",
            )
            .map_err(db_error)?;
        let rows = stmt.query_map([], row_to_event).map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }
}

impl ItemStore for SqliteStore {
    fn append_event(&self, event: &ItemEvent, item: &Item) -> Result<(), StoreError> {
        if event.item_id() != &item.id {
            return Err(StoreError::InvalidEvent(format!(
                "event item id {} does not match projection id {}",
                event.item_id(),
                item.id
            )));
        }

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
        let recorded_at = event.occurred_at().to_owned();
        let event_type = event_type(event);
        let hlc = self.next_hlc();
        let hash = event_hash(&prev_hash, &event_id, &payload, &recorded_at);

        tx.execute(
            "INSERT INTO events
                (event_id, stream_id, stream_seq, event_type, payload_json,
                 recorded_at, hlc, prev_hash, hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                event_id,
                item.id,
                stream_seq,
                event_type,
                payload,
                recorded_at,
                hlc,
                prev_hash,
                hash
            ],
        )
        .map_err(db_error)?;

        tx.execute(
            "INSERT INTO items
                (id, title, body, created_at, updated_at, version, lifecycle,
                 tags_json, collections_json, relations_json, blocks_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                body = excluded.body,
                updated_at = excluded.updated_at,
                version = excluded.version,
                lifecycle = excluded.lifecycle,
                tags_json = excluded.tags_json,
                collections_json = excluded.collections_json,
                relations_json = excluded.relations_json,
                blocks_json = excluded.blocks_json",
            params![
                item.id,
                item.title,
                item.body,
                item.created_at,
                item.updated_at,
                item.version as i64,
                item.lifecycle.as_str(),
                serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".to_owned()),
                serde_json::to_string(&item.collections).unwrap_or_else(|_| "[]".to_owned()),
                serde_json::to_string(&item.relations).unwrap_or_else(|_| "[]".to_owned()),
                serde_json::to_string(&item.blocks).unwrap_or_else(|_| "{}".to_owned())
            ],
        )
        .map_err(db_error)?;

        sync_item_collections(&tx, item)?;

        tx.execute(
            "DELETE FROM item_relations WHERE from_id = ?1",
            params![item.id],
        )
        .map_err(db_error)?;
        for relation in &item.relations {
            tx.execute(
                "INSERT OR IGNORE INTO item_relations
                    (from_id, predicate, to_id, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    item.id,
                    relation.predicate,
                    relation.target_id,
                    item.updated_at
                ],
            )
            .map_err(db_error)?;
        }

        tx.commit().map_err(db_error)
    }

    fn list_items(
        &self,
        lifecycle: Option<Lifecycle>,
        limit: usize,
    ) -> Result<Vec<Item>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = if lifecycle.is_some() {
            conn.prepare(
                "SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
                 FROM items
                 WHERE lifecycle = ?1
                 ORDER BY created_at DESC, id DESC
                 LIMIT ?2",
            )
        } else {
            conn.prepare(
                "SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
                 FROM items
                 ORDER BY created_at DESC, id DESC
                 LIMIT ?1",
            )
        }
        .map_err(db_error)?;

        let rows = match lifecycle {
            Some(lifecycle) => stmt.query_map(
                params![lifecycle.as_str(), limit_to_i64(limit)],
                row_to_item,
            ),
            None => stmt.query_map(params![limit_to_i64(limit)], row_to_item),
        }
        .map_err(db_error)?;

        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn search_items(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        limit: usize,
    ) -> Result<Vec<Item>, StoreError> {
        let pattern = format!("%{}%", escape_like(query));
        let conn = self.connect()?;
        let mut stmt = if lifecycle.is_some() {
            conn.prepare(
                r"SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
                  FROM items
                  WHERE (title LIKE ?1 ESCAPE '\' OR body LIKE ?1 ESCAPE '\')
                    AND lifecycle = ?2
                  ORDER BY updated_at DESC, id DESC
                  LIMIT ?3",
            )
        } else {
            conn.prepare(
                r"SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
                  FROM items
                  WHERE title LIKE ?1 ESCAPE '\' OR body LIKE ?1 ESCAPE '\'
                  ORDER BY updated_at DESC, id DESC
                  LIMIT ?2",
            )
        }
        .map_err(db_error)?;

        let rows = match lifecycle {
            Some(lifecycle) => stmt.query_map(
                params![pattern, lifecycle.as_str(), limit_to_i64(limit)],
                row_to_item,
            ),
            None => stmt.query_map(params![pattern, limit_to_i64(limit)], row_to_item),
        }
        .map_err(db_error)?;

        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn get_item(&self, id: &str) -> Result<Option<Item>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, title, body, created_at, updated_at, version, lifecycle,
                        tags_json, collections_json, relations_json, blocks_json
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
                    .map(|event| event.item_id().clone());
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

    fn verify_audit(&self) -> Result<AuditVerification, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT global_seq, event_id, payload_json, recorded_at, prev_hash, hash
                 FROM events
                 ORDER BY global_seq ASC",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(db_error)?;

        let mut checked = 0usize;
        let mut expected_prev = "genesis".to_owned();
        let mut head_seq = None;
        let mut head_hash = None;
        let mut errors = Vec::new();
        let mut truncated = false;

        for row in rows {
            let (seq, event_id, payload, recorded_at, prev_hash, hash) = row.map_err(db_error)?;
            checked += 1;

            if prev_hash != expected_prev {
                record_audit_issue(
                    &mut errors,
                    &mut truncated,
                    AuditIssue {
                        seq,
                        event_id: event_id.clone(),
                        kind: AuditIssueKind::PrevHashMismatch,
                        expected: expected_prev.clone(),
                        actual: prev_hash.clone(),
                    },
                );
            }

            let expected_hash = event_hash(&prev_hash, &event_id, &payload, &recorded_at);
            if hash != expected_hash {
                record_audit_issue(
                    &mut errors,
                    &mut truncated,
                    AuditIssue {
                        seq,
                        event_id,
                        kind: AuditIssueKind::HashMismatch,
                        expected: expected_hash,
                        actual: hash.clone(),
                    },
                );
            }

            expected_prev = hash.clone();
            head_seq = Some(seq);
            head_hash = Some(hash);
        }

        Ok(AuditVerification {
            checked,
            valid: errors.is_empty(),
            head_seq,
            head_hash,
            errors,
            truncated,
        })
    }

    fn event_hash_at(&self, seq: i64) -> Result<Option<String>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT hash FROM events WHERE global_seq = ?1",
            params![seq],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_error)
    }

    fn put_asset(
        &self,
        name: &str,
        mime: &str,
        bytes: &[u8],
        now: &str,
    ) -> Result<Asset, StoreError> {
        let id = blake3::hash(bytes).to_hex().to_string();
        let dir = self.assets_dir();
        std::fs::create_dir_all(&dir).map_err(|error| StoreError::Backend(error.to_string()))?;
        let path = dir.join(&id);
        if !path.exists() {
            let tmp = dir.join(format!("{id}.tmp"));
            std::fs::write(&tmp, bytes).map_err(|e| StoreError::Backend(e.to_string()))?;
            std::fs::rename(&tmp, &path).map_err(|e| StoreError::Backend(e.to_string()))?;
        }
        let conn = self.connect()?;
        conn.execute(
            "INSERT OR IGNORE INTO assets (id, name, mime, size, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, name, mime, bytes.len() as i64, now],
        )
        .map_err(db_error)?;
        conn.query_row(
            "SELECT id, name, mime, size, created_at FROM assets WHERE id = ?1",
            params![id],
            |row| {
                Ok(Asset {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    mime: row.get(2)?,
                    size: row.get::<_, i64>(3)? as usize,
                    created_at: row.get(4)?,
                })
            },
        )
        .map_err(db_error)
    }

    fn get_asset(&self, id: &str) -> Result<Option<(Asset, Vec<u8>)>, StoreError> {
        let conn = self.connect()?;
        let asset = conn
            .query_row(
                "SELECT id, name, mime, size, created_at FROM assets WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Asset {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        mime: row.get(2)?,
                        size: row.get::<_, i64>(3)? as usize,
                        created_at: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(db_error)?;
        let Some(asset) = asset else {
            return Ok(None);
        };
        let bytes = std::fs::read(self.assets_dir().join(id))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        Ok(Some((asset, bytes)))
    }

    fn thumbnail(&self, id: &str) -> Result<Option<Vec<u8>>, StoreError> {
        let original = self.assets_dir().join(id);
        if !original.is_file() {
            return Ok(None);
        }
        let directory = self
            .assets_dir()
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("thumbnails");
        let cache = directory.join(format!("{id}.jpg"));
        if let Ok(bytes) = std::fs::read(&cache) {
            return Ok(Some(bytes));
        }
        let reader = match image::ImageReader::open(&original)
            .and_then(|reader| reader.with_guessed_format())
        {
            Ok(reader) => reader,
            Err(_) => return Ok(None),
        };
        let image = match reader.decode() {
            Ok(image) => image,
            Err(_) => return Ok(None),
        };
        let thumb = if image.width() > 320 || image.height() > 320 {
            image.thumbnail(320, 320)
        } else {
            image
        }
        .to_rgb8();
        let mut bytes = Vec::new();
        if image::DynamicImage::ImageRgb8(thumb)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Jpeg,
            )
            .is_err()
        {
            return Ok(None);
        }
        std::fs::create_dir_all(&directory).map_err(|e| StoreError::Backend(e.to_string()))?;
        std::fs::write(&cache, &bytes).map_err(|e| StoreError::Backend(e.to_string()))?;
        Ok(Some(bytes))
    }

    fn list_assets(&self, limit: usize) -> Result<Vec<Asset>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, mime, size, created_at FROM assets
                 ORDER BY created_at DESC, id LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![limit_to_i64(limit)], |row| {
                Ok(Asset {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    mime: row.get(2)?,
                    size: row.get::<_, i64>(3)? as usize,
                    created_at: row.get(4)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn item_history(&self, id: &str) -> Result<Vec<ItemVersion>, StoreError> {
        Ok(self
            .item_states(id)?
            .into_iter()
            .map(|(version, item)| ItemVersion {
                version,
                title: item.title,
                body: item.body,
                updated_at: item.updated_at,
            })
            .collect())
    }

    fn item_at_version(&self, id: &str, version: u64) -> Result<Option<Item>, StoreError> {
        Ok(self
            .item_states(id)?
            .into_iter()
            .find(|(candidate, _)| *candidate == version)
            .map(|(_, item)| item))
    }

    fn gc_assets(&self) -> Result<usize, StoreError> {
        let mut referenced = std::collections::HashSet::new();
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT body, blocks_json FROM items")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(db_error)?;
        for row in rows {
            let (body, blocks) = row.map_err(db_error)?;
            collect_asset_ids(&body, &mut referenced);
            collect_asset_ids(&blocks, &mut referenced);
        }
        drop(stmt);
        let mut stmt = conn.prepare("SELECT id FROM assets").map_err(db_error)?;
        let ids: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        drop(stmt);
        let mut removed = 0usize;
        for id in ids {
            if referenced.contains(&id) {
                continue;
            }
            conn.execute("DELETE FROM assets WHERE id = ?1", params![id])
                .map_err(db_error)?;
            let _ = std::fs::remove_file(self.assets_dir().join(&id));
            removed += 1;
        }
        Ok(removed)
    }

    fn merge_backup(&self, name: &str, conflict: MergeConflict) -> Result<MergeReport, StoreError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return Err(StoreError::InvalidSnapshot(
                "invalid backup name".to_owned(),
            ));
        }
        let bytes = std::fs::read(self.backups_dir().join(name))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        let snapshot: Snapshot =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Serialization(e.to_string()))?;
        let mut added = 0usize;
        let mut updated = 0usize;
        let mut skipped = 0usize;
        for item in snapshot.items {
            if let Some(current) = self.get_item(&item.id)? {
                if conflict == MergeConflict::Skip {
                    skipped += 1;
                    continue;
                }
                let at = now_rfc3339();
                let version = current.version + 1;
                let event = ItemEvent::Updated {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    body: item.body.clone(),
                    at: at.clone(),
                    version,
                    tags: Some(item.tags.clone()),
                    collections: Some(item.collections.clone()),
                    relations: Some(item.relations.clone()),
                    blocks: Some(item.blocks.clone()),
                };
                let mut next = current;
                next.title = item.title;
                next.body = item.body;
                next.updated_at = at;
                next.version = version;
                next.tags = item.tags;
                next.collections = item.collections;
                next.relations = item.relations;
                next.blocks = item.blocks;
                self.append_event(&event, &next)?;
                updated += 1;
                continue;
            }
            self.append_event(&ItemEvent::Created { item: item.clone() }, &item)?;
            added += 1;
        }
        for asset in &snapshot.assets {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&asset.data_base64)
                .map_err(|e| StoreError::InvalidSnapshot(e.to_string()))?;
            if bytes.len() != asset.size || blake3::hash(&bytes).to_hex().to_string() != asset.id {
                return Err(StoreError::InvalidSnapshot(format!(
                    "asset {} content does not match metadata",
                    asset.id
                )));
            }
            let dir = self.assets_dir();
            std::fs::create_dir_all(&dir).map_err(|e| StoreError::Backend(e.to_string()))?;
            std::fs::write(dir.join(&asset.id), &bytes)
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            let conn = self.connect()?;
            conn.execute(
                "INSERT OR REPLACE INTO assets (id, name, mime, size, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    asset.id,
                    asset.name,
                    asset.mime,
                    asset.size as i64,
                    asset.created_at
                ],
            )
            .map_err(db_error)?;
        }
        self.rebuild_relation_index()?;
        self.ensure_collections_from_items()?;
        Ok(MergeReport {
            added,
            updated,
            skipped,
        })
    }

    fn create_backup(&self, now: &str, keep: usize) -> Result<Backup, StoreError> {
        let snapshot = self.export_snapshot(now)?;
        let dir = self.backups_dir();
        std::fs::create_dir_all(&dir).map_err(|e| StoreError::Backend(e.to_string()))?;
        let safe: String = now
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let name = format!("livehub-{safe}.json");
        let bytes = serde_json::to_vec_pretty(&snapshot)
            .map_err(|e| StoreError::Serialization(e.to_string()))?;
        std::fs::write(dir.join(&name), &bytes).map_err(|e| StoreError::Backend(e.to_string()))?;

        let mut backups = self.list_backups()?;
        backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        for backup in backups.into_iter().skip(keep.max(1)) {
            let _ = std::fs::remove_file(dir.join(backup.name));
        }
        Ok(Backup {
            name,
            created_at: now.to_owned(),
            size: bytes.len(),
        })
    }

    fn list_backups(&self) -> Result<Vec<Backup>, StoreError> {
        let dir = self.backups_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut backups = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(|e| StoreError::Backend(e.to_string()))? {
            let entry = entry.map_err(|e| StoreError::Backend(e.to_string()))?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let bytes = std::fs::read(&path).map_err(|e| StoreError::Backend(e.to_string()))?;
            let snapshot: Snapshot = serde_json::from_slice(&bytes)
                .map_err(|e| StoreError::Serialization(e.to_string()))?;
            backups.push(Backup {
                name: entry.file_name().to_string_lossy().to_string(),
                created_at: snapshot.exported_at,
                size: bytes.len(),
            });
        }
        backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(backups)
    }

    fn inspect_backup(&self, name: &str) -> Result<RestoreManifest, StoreError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return Err(StoreError::InvalidSnapshot(
                "invalid backup name".to_owned(),
            ));
        }
        let bytes = std::fs::read(self.backups_dir().join(name))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        let snapshot: Snapshot =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Serialization(e.to_string()))?;

        let current: std::collections::HashMap<String, Item> = self
            .all_items()?
            .into_iter()
            .map(|item| (item.id.clone(), item))
            .collect();
        let mut new_titles = Vec::new();
        let mut existing_titles = Vec::new();
        let mut new_items = 0usize;
        let mut existing_items = 0usize;
        let mut changes = Vec::new();
        for item in &snapshot.items {
            let Some(current_item) = current.get(&item.id) else {
                new_items += 1;
                if new_titles.len() < 50 {
                    new_titles.push(item.title.clone());
                }
                changes.push(RestoreChange {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    current_title: None,
                    kind: RestoreChangeKind::New,
                    title_changed: false,
                    body_changed: false,
                    changed_fields: Vec::new(),
                    current_body: None,
                    backup_body: Some(preview_body(&item.body)),
                    current_blocks: None,
                    backup_blocks: Some(blocks_json(&item.blocks)),
                });
                continue;
            };
            existing_items += 1;
            if existing_titles.len() < 50 {
                existing_titles.push(current_item.title.clone());
            }
            let mut changed_fields = Vec::new();
            if current_item.title != item.title {
                changed_fields.push("title".to_owned());
            }
            if current_item.body != item.body {
                changed_fields.push("body".to_owned());
            }
            if current_item.tags != item.tags {
                changed_fields.push("tags".to_owned());
            }
            if current_item.collections != item.collections {
                changed_fields.push("collections".to_owned());
            }
            if current_item.relations != item.relations {
                changed_fields.push("relations".to_owned());
            }
            if current_item.blocks != item.blocks {
                changed_fields.push("blocks".to_owned());
            }
            if current_item.lifecycle != item.lifecycle {
                changed_fields.push("lifecycle".to_owned());
            }
            changes.push(RestoreChange {
                id: item.id.clone(),
                title: item.title.clone(),
                current_title: Some(current_item.title.clone()),
                kind: if changed_fields.is_empty() {
                    RestoreChangeKind::Same
                } else {
                    RestoreChangeKind::Changed
                },
                title_changed: current_item.title != item.title,
                body_changed: current_item.body != item.body,
                changed_fields,
                current_body: Some(preview_body(&current_item.body)),
                backup_body: Some(preview_body(&item.body)),
                current_blocks: Some(blocks_json(&current_item.blocks)),
                backup_blocks: Some(blocks_json(&item.blocks)),
            });
        }

        let snapshot_ids: std::collections::HashSet<&str> =
            snapshot.items.iter().map(|item| item.id.as_str()).collect();
        let mut removed_titles = Vec::new();
        let mut removed = Vec::new();
        let mut removed_items = 0usize;
        for item in current.values() {
            if !snapshot_ids.contains(item.id.as_str()) {
                removed_items += 1;
                if removed_titles.len() < 50 {
                    removed_titles.push(item.title.clone());
                }
                if removed.len() < 50 {
                    removed.push(RemovedItem {
                        id: item.id.clone(),
                        title: item.title.clone(),
                        body: preview_body(&item.body),
                    });
                }
            }
        }

        let (head_seq, head_hash) = self.current_head()?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(name.as_bytes());
        hasher.update(b"\0");
        hasher.update(snapshot.exported_at.as_bytes());
        hasher.update(b"\0");
        hasher.update(head_seq.to_string().as_bytes());
        hasher.update(b"\0");
        hasher.update(head_hash.as_bytes());
        for item in &snapshot.items {
            hasher.update(b"\0");
            hasher.update(item.id.as_bytes());
            hasher.update(item.version.to_string().as_bytes());
            hasher.update(item.updated_at.as_bytes());
        }
        for asset in &snapshot.assets {
            hasher.update(b"\0");
            hasher.update(asset.id.as_bytes());
            hasher.update(asset.size.to_string().as_bytes());
        }

        Ok(RestoreManifest {
            name: name.to_owned(),
            created_at: snapshot.exported_at,
            schema_version: snapshot.schema_version,
            items: snapshot.items.len(),
            events: snapshot.events.len(),
            assets: snapshot.assets.len(),
            asset_bytes: snapshot.assets.iter().map(|asset| asset.size as u64).sum(),
            new_items,
            existing_items,
            new_titles,
            existing_titles,
            changes,
            removed_items,
            removed_titles,
            removed,
            plan_token: hasher.finalize().to_hex().to_string(),
        })
    }

    fn list_sync_peers(&self) -> Result<Vec<SyncPeer>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, url, token, since_seq, remote_head, enabled,
                        last_synced_at, last_error, created_at, updated_at
                 FROM sync_peers ORDER BY name",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(SyncPeer {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    url: row.get(2)?,
                    token: row.get(3)?,
                    since_seq: row.get(4)?,
                    remote_head: row.get(5)?,
                    enabled: row.get::<_, i64>(6)? != 0,
                    last_synced_at: row.get(7)?,
                    last_error: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn collection_ids(&self, item_id: &str) -> Result<Vec<String>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT collection_id FROM item_collections
                 WHERE item_id = ?1 ORDER BY collection_id",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![item_id], |row| row.get(0))
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<String>>>()
            .map_err(db_error)
    }

    fn get_sync_peer(&self, id: &str) -> Result<Option<SyncPeer>, StoreError> {
        Ok(self
            .list_sync_peers()?
            .into_iter()
            .find(|peer| peer.id == id))
    }

    fn save_sync_peer(&self, peer: &SyncPeer) -> Result<(), StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO sync_peers
                (id, name, url, token, since_seq, remote_head, enabled,
                 last_synced_at, last_error, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                url = excluded.url,
                token = excluded.token,
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
            params![
                peer.id,
                peer.name,
                peer.url,
                peer.token,
                peer.since_seq,
                peer.remote_head,
                if peer.enabled { 1 } else { 0 },
                peer.last_synced_at,
                peer.last_error,
                peer.created_at,
                peer.updated_at
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    fn delete_sync_peer(&self, id: &str) -> Result<bool, StoreError> {
        let conn = self.connect()?;
        Ok(conn
            .execute("DELETE FROM sync_peers WHERE id = ?1", params![id])
            .map_err(db_error)?
            > 0)
    }

    fn update_sync_peer_progress(
        &self,
        id: &str,
        since_seq: i64,
        synced_at: &str,
        error: Option<&str>,
    ) -> Result<(), StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE sync_peers
             SET since_seq = ?2, last_synced_at = ?3, last_error = ?4
             WHERE id = ?1",
            params![id, since_seq, synced_at, error],
        )
        .map_err(db_error)?;
        Ok(())
    }

    fn update_sync_peer_remote_head(&self, id: &str, remote_head: i64) -> Result<(), StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "UPDATE sync_peers SET remote_head = ?2 WHERE id = ?1",
            params![id, remote_head],
        )
        .map_err(db_error)?;
        Ok(())
    }

    fn sync_pack(&self, since: i64) -> Result<SyncPack, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT global_seq, event_id, stream_id, stream_seq, event_type,
                        payload_json, recorded_at, hlc, prev_hash, hash
                 FROM events WHERE global_seq > ?1 ORDER BY global_seq ASC",
            )
            .map_err(db_error)?;
        let events = stmt
            .query_map(params![since], row_to_event)
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        let to_seq = events.last().map_or(since, |event| event.global_seq);
        Ok(SyncPack {
            device_id: self.device_id.clone(),
            from_seq: since,
            to_seq,
            items: self.all_items()?,
            vector_clock: vector_clock(events.iter().map(|event| event.hlc.as_str())),
            events,
        })
    }

    fn sync_status(&self) -> Result<SyncStatus, StoreError> {
        let stats = self.stats()?;
        let (head_seq, head_hash) = self.current_head()?;
        Ok(SyncStatus {
            device_id: self.device_id.clone(),
            items: stats.items,
            events: stats.events,
            head_seq,
            head_hash,
            vector_clock: {
                let conn = self.connect()?;
                let mut stmt = conn
                    .prepare("SELECT hlc FROM events WHERE hlc <> ''")
                    .map_err(db_error)?;
                let hlcs = stmt
                    .query_map([], |row| row.get::<_, String>(0))
                    .map_err(db_error)?
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .map_err(db_error)?;
                vector_clock(hlcs.iter().map(String::as_str))
            },
        })
    }

    fn sync_plan(&self, name: &str) -> Result<EventSyncPlan, StoreError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return Err(StoreError::InvalidSnapshot(
                "invalid backup name".to_owned(),
            ));
        }
        let bytes = std::fs::read(self.backups_dir().join(name))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        let snapshot: Snapshot =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Serialization(e.to_string()))?;
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT event_id, payload_json FROM events")
            .map_err(db_error)?;
        let current_events: std::collections::HashMap<String, String> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db_error)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db_error)?;
        drop(stmt);

        let mut missing_events = 0;
        let mut duplicate_events = 0;
        let mut conflicting_events = 0;
        for event in &snapshot.events {
            match current_events.get(&event.event_id) {
                None => missing_events += 1,
                Some(payload) => {
                    duplicate_events += 1;
                    if payload != &event.payload_json {
                        conflicting_events += 1;
                    }
                }
            }
        }

        let current_items: std::collections::HashMap<String, Item> = self
            .all_items()?
            .into_iter()
            .map(|item| (item.id.clone(), item))
            .collect();
        let mut missing_items = 0;
        let mut conflicting_items = 0;
        for item in &snapshot.items {
            match current_items.get(&item.id) {
                None => missing_items += 1,
                Some(current) => {
                    if current.title != item.title
                        || current.body != item.body
                        || current.tags != item.tags
                        || current.collections != item.collections
                        || current.relations != item.relations
                        || current.blocks != item.blocks
                        || current.lifecycle != item.lifecycle
                    {
                        conflicting_items += 1;
                    }
                }
            }
        }

        Ok(EventSyncPlan {
            backup_events: snapshot.events.len(),
            current_events: current_events.len(),
            missing_events,
            duplicate_events,
            conflicting_events,
            missing_items,
            conflicting_items,
        })
    }

    fn sync_apply(
        &self,
        name: &str,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, StoreError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return Err(StoreError::InvalidSnapshot(
                "invalid backup name".to_owned(),
            ));
        }
        let bytes = std::fs::read(self.backups_dir().join(name))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        let snapshot: Snapshot =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Serialization(e.to_string()))?;
        self.sync_apply_snapshot(&snapshot, policy)
    }

    fn sync_apply_snapshot(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, StoreError> {
        self.sync_apply_snapshot_choices(snapshot, policy, &[])
    }

    fn sync_apply_snapshot_choices(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
        choices: &[SyncFieldChoice],
    ) -> Result<SyncApplyReport, StoreError> {
        let choices_by_stream: std::collections::HashMap<&str, Vec<&SyncFieldChoice>> = choices
            .iter()
            .fold(std::collections::HashMap::new(), |mut map, choice| {
                map.entry(choice.stream_id.as_str())
                    .or_insert_with(Vec::new)
                    .push(choice);
                map
            });
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT stream_id, event_id, payload_json, recorded_at, hlc
                 FROM events ORDER BY stream_id, stream_seq",
            )
            .map_err(db_error)?;
        let mut current: std::collections::HashMap<String, Vec<(String, String, String, String)>> =
            std::collections::HashMap::new();
        for row in stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(db_error)?
        {
            let (stream, event_id, payload, recorded_at, hlc) = row.map_err(db_error)?;
            current
                .entry(stream)
                .or_default()
                .push((event_id, payload, recorded_at, hlc));
        }
        let current_event_ids: std::collections::HashSet<String> = conn
            .prepare("SELECT event_id FROM events")
            .map_err(db_error)?
            .query_map([], |row| row.get(0))
            .map_err(db_error)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db_error)?;
        drop(stmt);
        drop(conn);

        let mut streams: std::collections::BTreeMap<String, Vec<StoredEvent>> =
            std::collections::BTreeMap::new();
        for event in &snapshot.events {
            streams
                .entry(event.stream_id.clone())
                .or_default()
                .push(event.clone());
        }
        let items: std::collections::HashMap<String, Item> = snapshot
            .items
            .iter()
            .cloned()
            .map(|item| (item.id.clone(), item))
            .collect();

        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        let mut applied_streams = 0usize;
        let mut applied_events = 0usize;
        let mut skipped_streams = 0usize;
        let mut conflicted_streams = 0usize;
        let mut resolved_conflicts = 0usize;
        let mut skipped_events = 0usize;
        let mut conflicts = Vec::new();
        for (stream_id, events) in streams {
            let existing = current.get(&stream_id);
            let prefix = existing.map_or(0, Vec::len);
            let compatible = match existing {
                None => true,
                Some(existing) => {
                    prefix <= events.len()
                        && existing
                            .iter()
                            .enumerate()
                            .all(|(index, (_, payload, _, _))| {
                                events[index].payload_json == *payload
                            })
                }
            };
            if !compatible {
                if policy == SyncConflictPolicy::Skip {
                    conflicted_streams += 1;
                    if let (Some(current_item), Some(item)) =
                        (self.get_item(&stream_id)?, items.get(&stream_id))
                    {
                        conflicts.push(SyncConflict {
                            stream_id: stream_id.clone(),
                            title: item.title.clone(),
                            fields: conflict_fields(&current_item, item),
                            current_title: Some(current_item.title.clone()),
                            backup_title: item.title.clone(),
                            current_body: Some(preview_body(&current_item.body)),
                            backup_body: preview_body(&item.body),
                        });
                    } else {
                        conflicts.push(SyncConflict {
                            stream_id: stream_id.clone(),
                            title: stream_id.clone(),
                            fields: vec!["missing".to_owned()],
                            current_title: None,
                            backup_title: String::new(),
                            current_body: None,
                            backup_body: String::new(),
                        });
                    }
                    skipped_events += events.len();
                    continue;
                }
                let (Some(current_item), Some(item)) =
                    (self.get_item(&stream_id)?, items.get(&stream_id))
                else {
                    conflicted_streams += 1;
                    conflicts.push(SyncConflict {
                        stream_id: stream_id.clone(),
                        title: stream_id.clone(),
                        fields: vec!["missing".to_owned()],
                        current_title: None,
                        backup_title: String::new(),
                        current_body: None,
                        backup_body: String::new(),
                    });
                    skipped_events += events.len();
                    continue;
                };
                let common = existing.map_or(0, |existing| {
                    existing
                        .iter()
                        .zip(events.iter())
                        .take_while(|((_, payload, _, _), event)| payload == &event.payload_json)
                        .count()
                });
                let ours_history: Option<(Vec<ItemEvent>, Vec<String>, Vec<String>)> = existing
                    .and_then(|existing| {
                        let parsed: Option<Vec<ItemEvent>> = existing
                            .iter()
                            .map(|(_, payload, _, _)| serde_json::from_str(payload).ok())
                            .collect();
                        parsed.map(|parsed| {
                            (
                                parsed,
                                existing
                                    .iter()
                                    .map(|(_, _, recorded_at, hlc)| {
                                        if hlc.is_empty() {
                                            recorded_at.clone()
                                        } else {
                                            hlc.clone()
                                        }
                                    })
                                    .collect(),
                                existing
                                    .iter()
                                    .map(|(event_id, _, _, _)| event_id.clone())
                                    .collect(),
                            )
                        })
                    });
                let theirs_history: Option<(Vec<ItemEvent>, Vec<String>, Vec<String>)> = events
                    .iter()
                    .map(|event| serde_json::from_str(&event.payload_json).ok())
                    .collect::<Option<Vec<ItemEvent>>>()
                    .map(|parsed| {
                        (
                            parsed,
                            events
                                .iter()
                                .map(|event| {
                                    if event.hlc.is_empty() {
                                        event.recorded_at.clone()
                                    } else {
                                        event.hlc.clone()
                                    }
                                })
                                .collect(),
                            events.iter().map(|event| event.event_id.clone()).collect(),
                        )
                    });
                let merged = if let Some(stream_choices) = choices_by_stream.get(stream_id.as_str())
                {
                    merge_item_manual(&current_item, item, &stream_id, stream_choices)
                } else if policy == SyncConflictPolicy::Theirs {
                    Some(item.clone())
                } else if policy == SyncConflictPolicy::FieldLww {
                    match (&ours_history, &theirs_history) {
                        (
                            Some((ours_events, ours_times, _)),
                            Some((theirs_events, theirs_times, _)),
                        ) => merge_field_lww(
                            &current_item,
                            item,
                            ours_events,
                            ours_times,
                            theirs_events,
                            theirs_times,
                        ),
                        _ => None,
                    }
                } else if policy == SyncConflictPolicy::Lww {
                    if item.updated_at > current_item.updated_at {
                        Some(item.clone())
                    } else {
                        resolved_conflicts += 1;
                        skipped_events += events.len();
                        continue;
                    }
                } else if common > 0 {
                    let base_events: Option<Vec<ItemEvent>> = events[..common]
                        .iter()
                        .map(|event| serde_json::from_str(&event.payload_json).ok())
                        .collect();
                    base_events
                        .and_then(|events| replay(&events))
                        .and_then(|base| merge_item_three_way(&base, &current_item, item))
                } else {
                    None
                };
                let Some(mut merged) = merged else {
                    conflicted_streams += 1;
                    conflicts.push(SyncConflict {
                        stream_id: stream_id.clone(),
                        title: item.title.clone(),
                        fields: conflict_fields(&current_item, item),
                        current_title: Some(current_item.title.clone()),
                        backup_title: item.title.clone(),
                        current_body: Some(preview_body(&current_item.body)),
                        backup_body: preview_body(&item.body),
                    });
                    skipped_events += events.len();
                    continue;
                };
                if matches!(
                    policy,
                    SyncConflictPolicy::Fields | SyncConflictPolicy::FieldLww
                ) {
                    if let (
                        Some((ours_events, _, ours_ids)),
                        Some((theirs_events, _, theirs_ids)),
                    ) = (&ours_history, &theirs_history)
                    {
                        merged.tags = merge_set_history(
                            &set_history(ours_events, ours_ids, false),
                            &set_history(theirs_events, theirs_ids, false),
                        );
                        merged.collections = merge_set_history(
                            &set_history(ours_events, ours_ids, true),
                            &set_history(theirs_events, theirs_ids, true),
                        );
                    }
                }
                append_item_update(&tx, &current_item, &merged, &self.next_hlc())?;
                applied_streams += 1;
                applied_events += 1;
                resolved_conflicts += 1;
                skipped_events += events.len();
                continue;
            }
            let missing = &events[prefix..];
            if missing.is_empty() {
                skipped_streams += 1;
                continue;
            }
            let Some(item) = items.get(&stream_id) else {
                skipped_streams += 1;
                skipped_events += missing.len();
                continue;
            };
            for event in missing {
                self.observe_hlc(&event.hlc);
                if current_event_ids.contains(&event.event_id) {
                    skipped_events += 1;
                    continue;
                }
                let prev_hash: String = tx
                    .query_row(
                        "SELECT hash FROM events ORDER BY global_seq DESC LIMIT 1",
                        [],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(db_error)?
                    .unwrap_or_else(|| "genesis".to_owned());
                let hash = event_hash(
                    &prev_hash,
                    &event.event_id,
                    &event.payload_json,
                    &event.recorded_at,
                );
                tx.execute(
                    "INSERT INTO events
                        (event_id, stream_id, stream_seq, event_type, payload_json,
                         recorded_at, hlc, prev_hash, hash)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        event.event_id,
                        event.stream_id,
                        event.stream_seq,
                        event.event_type,
                        event.payload_json,
                        event.recorded_at,
                        if event.hlc.is_empty() {
                            self.next_hlc()
                        } else {
                            event.hlc.clone()
                        },
                        prev_hash,
                        hash
                    ],
                )
                .map_err(db_error)?;
                applied_events += 1;
            }
            tx.execute(
                "INSERT OR REPLACE INTO items
                    (id, title, body, created_at, updated_at, version, lifecycle,
                     tags_json, collections_json, relations_json, blocks_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    item.id,
                    item.title,
                    item.body,
                    item.created_at,
                    item.updated_at,
                    item.version as i64,
                    item.lifecycle.as_str(),
                    serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.collections).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.relations).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.blocks).unwrap_or_else(|_| "{}".to_owned())
                ],
            )
            .map_err(db_error)?;
            applied_streams += 1;
        }
        tx.commit().map_err(db_error)?;
        self.rebuild_relation_index()?;
        self.ensure_collections_from_items()?;
        Ok(SyncApplyReport {
            applied_streams,
            applied_events,
            skipped_streams,
            conflicted_streams,
            resolved_conflicts,
            skipped_events,
            conflicts,
        })
    }

    fn clear_data(&self) -> Result<(), StoreError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        for table in [
            "events",
            "items",
            "item_relations",
            "item_collections",
            "collections",
            "saved_views",
            "audit_checkpoints",
            "import_sources",
            "import_runs",
            "bookmark_entries",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])
                .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)
    }

    fn restore_backup(&self, name: &str) -> Result<ImportReport, StoreError> {
        if name.contains('/') || name.contains('\\') || name.contains("..") {
            return Err(StoreError::InvalidSnapshot(
                "invalid backup name".to_owned(),
            ));
        }
        let bytes = std::fs::read(self.backups_dir().join(name))
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        let snapshot: Snapshot =
            serde_json::from_slice(&bytes).map_err(|e| StoreError::Serialization(e.to_string()))?;
        self.import_snapshot(&snapshot)
    }

    fn diagnostics(&self) -> Result<Diagnostics, StoreError> {
        let conn = self.connect()?;
        let items: i64 = conn
            .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
            .map_err(db_error)?;
        let events: i64 = conn
            .query_row("SELECT COUNT(*) FROM events", [], |row| row.get(0))
            .map_err(db_error)?;
        let assets: i64 = conn
            .query_row("SELECT COUNT(*) FROM assets", [], |row| row.get(0))
            .map_err(db_error)?;
        let db_bytes = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        let asset_bytes = std::fs::read_dir(self.assets_dir())
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| entry.metadata().ok())
                    .map(|metadata| metadata.len())
                    .sum()
            })
            .unwrap_or(0);
        let vault = self
            .path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let vault_bytes = directory_size(vault);
        let index_bytes = directory_size(&vault.join("search"));
        Ok(Diagnostics {
            items,
            events,
            assets,
            asset_bytes,
            backups: self.list_backups()?.len() as i64,
            db_bytes,
            vault_bytes,
            index_bytes,
        })
    }

    fn create_view(&self, view: &SavedView) -> Result<(), StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO saved_views
                (id, name, query, lifecycle, tag, collection, sort, layout, columns,
                 created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                view.id,
                view.name,
                view.query,
                view.lifecycle.map(|lifecycle| lifecycle.as_str()),
                view.tag,
                view.collection,
                view.sort,
                view.layout,
                view.columns,
                view.created_at,
                view.updated_at
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    fn list_views(&self) -> Result<Vec<SavedView>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, query, lifecycle, tag, collection, sort, layout, columns,
                        created_at, updated_at
                 FROM saved_views ORDER BY name",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                let lifecycle: Option<String> = row.get(3)?;
                Ok(SavedView {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    query: row.get(2)?,
                    lifecycle: lifecycle.and_then(|value| value.parse().ok()),
                    tag: row.get(4)?,
                    collection: row.get(5)?,
                    sort: row.get(6)?,
                    layout: row.get(7)?,
                    columns: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn update_view(&self, view: &SavedView) -> Result<bool, StoreError> {
        let conn = self.connect()?;
        let changed = conn
            .execute(
                "UPDATE saved_views SET name=?2, query=?3, lifecycle=?4, tag=?5,
                    collection=?6, sort=?7, layout=?8, columns=?9, updated_at=?10 WHERE id=?1",
                params![
                    view.id,
                    view.name,
                    view.query,
                    view.lifecycle.map(|lifecycle| lifecycle.as_str()),
                    view.tag,
                    view.collection,
                    view.sort,
                    view.layout,
                    view.columns,
                    view.updated_at
                ],
            )
            .map_err(db_error)?;
        Ok(changed > 0)
    }

    fn delete_view(&self, id: &str) -> Result<bool, StoreError> {
        let conn = self.connect()?;
        let changed = conn
            .execute("DELETE FROM saved_views WHERE id = ?1", params![id])
            .map_err(db_error)?;
        Ok(changed > 0)
    }

    fn insert_checkpoint(&self, checkpoint: &AuditCheckpoint) -> Result<(), StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO audit_checkpoints
                (checkpoint_id, schema_version, created_at, head_seq, head_hash,
                 event_count, note, checkpoint_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                checkpoint.checkpoint_id,
                checkpoint.schema_version,
                checkpoint.created_at,
                checkpoint.head_seq,
                checkpoint.head_hash,
                checkpoint.event_count as i64,
                checkpoint.note,
                checkpoint.checkpoint_hash
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    fn list_checkpoints(&self, limit: usize) -> Result<Vec<AuditCheckpoint>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT checkpoint_id, schema_version, created_at, head_seq, head_hash,
                        event_count, note, checkpoint_hash
                 FROM audit_checkpoints
                 ORDER BY created_at DESC, checkpoint_id DESC
                 LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![limit_to_i64(limit)], |row| {
                Ok(AuditCheckpoint {
                    checkpoint_id: row.get(0)?,
                    schema_version: row.get(1)?,
                    created_at: row.get(2)?,
                    head_seq: row.get(3)?,
                    head_hash: row.get(4)?,
                    event_count: row.get::<_, i64>(5)? as usize,
                    note: row.get(6)?,
                    checkpoint_hash: row.get(7)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn create_collection(&self, name: &str, now: &str) -> Result<Collection, StoreError> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO collections (id, name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?3)",
            params![ulid::Ulid::new().to_string(), name, now],
        )
        .map_err(db_error)?;
        conn.query_row(
            "SELECT id, name, created_at, updated_at FROM collections WHERE name = ?1",
            params![name],
            |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .map_err(db_error)
    }

    fn list_collections(&self) -> Result<Vec<Collection>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT id, name, created_at, updated_at FROM collections ORDER BY name")
            .map_err(db_error)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn collection_by_id(&self, id: &str) -> Result<Option<Collection>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, name, created_at, updated_at FROM collections WHERE id = ?1",
            params![id],
            |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(db_error)
    }

    fn rename_collection(
        &self,
        id: &str,
        name: &str,
        now: &str,
    ) -> Result<Option<Collection>, StoreError> {
        let conn = self.connect()?;
        let old: Option<String> = conn
            .query_row(
                "SELECT name FROM collections WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        let Some(old) = old else {
            return Ok(None);
        };
        let conflict: Option<String> = conn
            .query_row(
                "SELECT id FROM collections WHERE name = ?1 AND id <> ?2",
                params![name, id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        if conflict.is_some() {
            return Ok(None);
        }
        let changed = conn
            .execute(
                "UPDATE collections SET name = ?2, updated_at = ?3 WHERE id = ?1",
                params![id, name, now],
            )
            .map_err(db_error)?;
        if changed == 0 {
            return Ok(None);
        }
        if old != name {
            let item_ids: Vec<String> = conn
                .prepare("SELECT item_id FROM item_collections WHERE collection_id = ?1")
                .map_err(db_error)?
                .query_map(params![id], |row| row.get(0))
                .map_err(db_error)?
                .collect::<rusqlite::Result<_>>()
                .map_err(db_error)?;
            for item_id in item_ids {
                let json: String = conn
                    .query_row(
                        "SELECT collections_json FROM items WHERE id = ?1",
                        params![item_id],
                        |row| row.get(0),
                    )
                    .map_err(db_error)?;
                let mut names: Vec<String> = serde_json::from_str(&json).unwrap_or_default();
                for value in &mut names {
                    if value == &old {
                        *value = name.to_owned();
                    }
                }
                conn.execute(
                    "UPDATE items SET collections_json = ?2 WHERE id = ?1",
                    params![item_id, serde_json::to_string(&names).unwrap_or_default()],
                )
                .map_err(db_error)?;
            }
        }
        self.collection_by_id(id)
    }

    fn delete_collection(&self, id: &str) -> Result<bool, StoreError> {
        let conn = self.connect()?;
        let old: Option<String> = conn
            .query_row(
                "SELECT name FROM collections WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        let Some(old) = old else {
            return Ok(false);
        };
        let item_ids: Vec<String> = conn
            .prepare("SELECT item_id FROM item_collections WHERE collection_id = ?1")
            .map_err(db_error)?
            .query_map(params![id], |row| row.get(0))
            .map_err(db_error)?
            .collect::<rusqlite::Result<_>>()
            .map_err(db_error)?;
        for item_id in item_ids {
            let json: String = conn
                .query_row(
                    "SELECT collections_json FROM items WHERE id = ?1",
                    params![item_id],
                    |row| row.get(0),
                )
                .map_err(db_error)?;
            let names: Vec<String> = serde_json::from_str(&json).unwrap_or_default();
            let next: Vec<String> = names.into_iter().filter(|value| value != &old).collect();
            conn.execute(
                "UPDATE items SET collections_json = ?2 WHERE id = ?1",
                params![item_id, serde_json::to_string(&next).unwrap_or_default()],
            )
            .map_err(db_error)?;
        }
        conn.execute(
            "DELETE FROM item_collections WHERE collection_id = ?1",
            params![id],
        )
        .map_err(db_error)?;
        let changed = conn
            .execute("DELETE FROM collections WHERE id = ?1", params![id])
            .map_err(db_error)?;
        Ok(changed > 0)
    }

    fn ensure_collections(&self, names: &[String], now: &str) -> Result<(), StoreError> {
        if names.is_empty() {
            return Ok(());
        }
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        for name in names {
            if name.trim().is_empty() {
                continue;
            }
            tx.execute(
                "INSERT INTO collections (id, name, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?3)
                 ON CONFLICT(name) DO UPDATE SET updated_at = excluded.updated_at",
                params![ulid::Ulid::new().to_string(), name.trim(), now],
            )
            .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)
    }

    fn backlinks(&self, item_id: &str) -> Result<Vec<Backlink>, StoreError> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT r.from_id, i.title, r.predicate, r.to_id
                 FROM item_relations r
                 JOIN items i ON i.id = r.from_id
                 WHERE r.to_id = ?1
                 ORDER BY r.predicate, i.title",
            )
            .map_err(db_error)?;
        let rows = stmt
            .query_map(params![item_id], |row| {
                Ok(Backlink {
                    source_id: row.get(0)?,
                    source_title: row.get(1)?,
                    predicate: row.get(2)?,
                    target_id: row.get(3)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn export_snapshot(&self, exported_at: &str) -> Result<Snapshot, StoreError> {
        Ok(Snapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            exported_at: exported_at.to_owned(),
            items: self.all_items()?,
            events: self.all_events()?,
            assets: self.all_snapshot_assets()?,
            bookmarks: self.export_bookmarks()?,
        })
    }

    fn import_snapshot(&self, snapshot: &Snapshot) -> Result<ImportReport, StoreError> {
        if snapshot.schema_version == 0 || snapshot.schema_version > SNAPSHOT_SCHEMA_VERSION {
            return Err(StoreError::InvalidSnapshot(format!(
                "unsupported schema_version {} (supported: 1..={})",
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
        let bookmark_count: i64 = tx
            .query_row(
                "SELECT
                    (SELECT COUNT(*) FROM import_sources) +
                    (SELECT COUNT(*) FROM import_runs) +
                    (SELECT COUNT(*) FROM bookmark_entries)",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        if item_count > 0 || event_count > 0 || bookmark_count > 0 {
            return Err(StoreError::NotEmpty);
        }

        for event in &snapshot.events {
            self.observe_hlc(&event.hlc);
            tx.execute(
                "INSERT INTO events
                    (global_seq, event_id, stream_id, stream_seq, event_type,
                     payload_json, recorded_at, hlc, prev_hash, hash)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    event.global_seq,
                    event.event_id,
                    event.stream_id,
                    event.stream_seq,
                    event.event_type,
                    event.payload_json,
                    event.recorded_at,
                    event.hlc,
                    event.prev_hash,
                    event.hash
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }

        for item in &snapshot.items {
            tx.execute(
                "INSERT INTO items
                    (id, title, body, created_at, updated_at, version, lifecycle,
                     tags_json, collections_json, relations_json, blocks_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    item.id,
                    item.title,
                    item.body,
                    item.created_at,
                    item.updated_at,
                    item.version as i64,
                    item.lifecycle.as_str(),
                    serde_json::to_string(&item.tags).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.collections).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.relations).unwrap_or_else(|_| "[]".to_owned()),
                    serde_json::to_string(&item.blocks).unwrap_or_else(|_| "{}".to_owned())
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }

        for asset in &snapshot.assets {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&asset.data_base64)
                .map_err(|e| StoreError::InvalidSnapshot(e.to_string()))?;
            if bytes.len() != asset.size || blake3::hash(&bytes).to_hex().to_string() != asset.id {
                return Err(StoreError::InvalidSnapshot(format!(
                    "asset {} content does not match metadata",
                    asset.id
                )));
            }
            let dir = self.assets_dir();
            std::fs::create_dir_all(&dir).map_err(|e| StoreError::Backend(e.to_string()))?;
            std::fs::write(dir.join(&asset.id), &bytes)
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            tx.execute(
                "INSERT OR REPLACE INTO assets (id, name, mime, size, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    asset.id,
                    asset.name,
                    asset.mime,
                    asset.size as i64,
                    asset.created_at
                ],
            )
            .map_err(db_error)?;
        }

        for source in &snapshot.bookmarks.sources {
            tx.execute(
                "INSERT INTO import_sources
                 (id, kind, source_key, profile_label, profile_name, created_at, last_scanned_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    source.id,
                    source.kind,
                    source.source_key,
                    source.profile_label,
                    source.profile_name,
                    source.created_at,
                    source.last_scanned_at
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }
        for run in &snapshot.bookmarks.runs {
            tx.execute(
                "INSERT INTO import_runs
                 (id, source_id, status, total, processed, inserted, updated, skipped,
                  started_at, finished_at, error)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    run.id,
                    run.source_id,
                    run.status,
                    run.total,
                    run.processed,
                    run.inserted,
                    run.updated,
                    run.skipped,
                    run.started_at,
                    run.finished_at,
                    run.error
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }
        for entry in &snapshot.bookmarks.entries {
            tx.execute(
                "INSERT INTO bookmark_entries
                 (id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                  domain, date_added, date_last_used, status, target_tags_json,
                  target_collections_json, item_id, imported_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                params![
                    entry.id,
                    entry.source_id,
                    entry.external_id,
                    entry.root,
                    serde_json::to_string(&entry.folder_path)
                        .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?,
                    entry.title,
                    entry.url_raw,
                    entry.url_key,
                    entry.domain,
                    entry.date_added,
                    entry.date_last_used,
                    entry.status,
                    serde_json::to_string(&entry.target_tags)
                        .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?,
                    serde_json::to_string(&entry.target_collections)
                        .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?,
                    entry.item_id,
                    entry.imported_at,
                    entry.updated_at
                ],
            )
            .map_err(|err| StoreError::InvalidSnapshot(err.to_string()))?;
        }

        tx.commit().map_err(db_error)?;
        self.rebuild_relation_index()?;
        self.ensure_collections_from_items()?;
        Ok(ImportReport {
            items: snapshot.items.len(),
            events: snapshot.events.len(),
        })
    }
}

impl SqliteStore {
    fn export_bookmarks(&self) -> Result<SnapshotBookmarks, StoreError> {
        let conn = self.connect()?;
        let mut sources_stmt = conn
            .prepare(
                "SELECT id, kind, source_key, profile_label, profile_name, created_at, last_scanned_at
                 FROM import_sources ORDER BY id",
            )
            .map_err(db_error)?;
        let sources = sources_stmt
            .query_map([], |row| {
                Ok(ImportSource {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    source_key: row.get(2)?,
                    profile_label: row.get(3)?,
                    profile_name: row.get(4)?,
                    created_at: row.get(5)?,
                    last_scanned_at: row.get(6)?,
                })
            })
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        let mut runs_stmt = conn
            .prepare(
                "SELECT id, source_id, status, total, processed, inserted, updated, skipped,
                        started_at, finished_at, error
                 FROM import_runs ORDER BY id",
            )
            .map_err(db_error)?;
        let runs = runs_stmt
            .query_map([], row_to_import_run)
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        let mut entries_stmt = conn
            .prepare(
                "SELECT id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                        domain, date_added, date_last_used, status, target_tags_json,
                        target_collections_json, item_id, imported_at, updated_at
                 FROM bookmark_entries ORDER BY id",
            )
            .map_err(db_error)?;
        let entries = entries_stmt
            .query_map([], row_to_staged_bookmark)
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        Ok(SnapshotBookmarks {
            sources,
            runs,
            entries,
        })
    }
}

impl BookmarkStore for SqliteStore {
    fn ensure_import_source(
        &self,
        kind: &str,
        source_key: &str,
        profile_label: &str,
        profile_name: Option<&str>,
        now: &str,
    ) -> Result<ImportSource, StoreError> {
        let conn = self.connect()?;
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM import_sources WHERE kind = ?1 AND source_key = ?2",
                params![kind, source_key],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        let id = if let Some(id) = existing {
            conn.execute(
                "UPDATE import_sources
                 SET profile_label = ?1, profile_name = ?2, last_scanned_at = ?3
                 WHERE id = ?4",
                params![profile_label, profile_name, now, id],
            )
            .map_err(db_error)?;
            id
        } else {
            let id = ulid::Ulid::new().to_string();
            conn.execute(
                "INSERT INTO import_sources
                 (id, kind, source_key, profile_label, profile_name, created_at, last_scanned_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
                params![id, kind, source_key, profile_label, profile_name, now],
            )
            .map_err(db_error)?;
            id
        };
        read_import_source(&conn, &id)
    }

    fn start_import_run(
        &self,
        source_id: &str,
        total: usize,
        now: &str,
    ) -> Result<ImportRun, StoreError> {
        let conn = self.connect()?;
        let id = ulid::Ulid::new().to_string();
        conn.execute(
            "INSERT INTO import_runs (id, source_id, status, total, started_at)
             VALUES (?1, ?2, 'running', ?3, ?4)",
            params![id, source_id, total as i64, now],
        )
        .map_err(db_error)?;
        read_import_run(&conn, &id)
    }

    fn import_bookmark_batch(
        &self,
        run_id: &str,
        entries: &[StagedBookmarkInput],
        now: &str,
    ) -> Result<ImportBatchReport, StoreError> {
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        let source_id: String = tx
            .query_row(
                "SELECT source_id FROM import_runs WHERE id = ?1",
                params![run_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?
            .ok_or_else(|| StoreError::Backend(format!("import run not found: {run_id}")))?;
        let mut inserted = 0usize;
        let mut updated = 0usize;
        let mut skipped = 0usize;
        for entry in entries {
            if entry.external_id.trim().is_empty() {
                skipped += 1;
                continue;
            }
            let folder_path_json = serde_json::to_string(&entry.folder_path)
                .map_err(|error| StoreError::Serialization(error.to_string()))?;
            let inserted_rows = tx
                .execute(
                    "INSERT OR IGNORE INTO bookmark_entries
                     (id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                      domain, date_added, date_last_used, status, imported_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'new', ?12, ?12)",
                    params![
                        ulid::Ulid::new().to_string(),
                        source_id,
                        entry.external_id,
                        entry.root,
                        folder_path_json,
                        entry.title,
                        entry.url,
                        entry.url_key,
                        entry.domain,
                        entry.date_added,
                        entry.date_last_used,
                        now,
                    ],
                )
                .map_err(db_error)?;
            if inserted_rows > 0 {
                inserted += 1;
            } else {
                tx.execute(
                    "UPDATE bookmark_entries
                     SET root = ?1, folder_path_json = ?2, title = ?3, url_raw = ?4,
                         url_key = ?5, domain = ?6, date_added = ?7, date_last_used = ?8,
                         updated_at = ?9
                     WHERE source_id = ?10 AND external_id = ?11",
                    params![
                        entry.root,
                        folder_path_json,
                        entry.title,
                        entry.url,
                        entry.url_key,
                        entry.domain,
                        entry.date_added,
                        entry.date_last_used,
                        now,
                        source_id,
                        entry.external_id,
                    ],
                )
                .map_err(db_error)?;
                updated += 1;
            }
        }
        tx.execute(
            "UPDATE import_runs
             SET processed = processed + ?1, inserted = inserted + ?2,
                 updated = updated + ?3, skipped = skipped + ?4
             WHERE id = ?5",
            params![
                (inserted + updated + skipped) as i64,
                inserted as i64,
                updated as i64,
                skipped as i64,
                run_id
            ],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        Ok(ImportBatchReport {
            inserted,
            updated,
            skipped,
        })
    }

    fn finish_import_run(
        &self,
        run_id: &str,
        status: &str,
        error: Option<&str>,
        now: &str,
    ) -> Result<ImportRun, StoreError> {
        let conn = self.connect()?;
        let changed = conn
            .execute(
                "UPDATE import_runs SET status = ?1, finished_at = ?2, error = ?3 WHERE id = ?4",
                params![status, now, error, run_id],
            )
            .map_err(db_error)?;
        if changed == 0 {
            return Err(StoreError::Backend(format!(
                "import run not found: {run_id}"
            )));
        }
        read_import_run(&conn, run_id)
    }

    fn list_import_runs(&self, limit: usize) -> Result<Vec<ImportRun>, StoreError> {
        let conn = self.connect()?;
        let mut statement = conn
            .prepare(
                "SELECT id, source_id, status, total, processed, inserted, updated, skipped,
                        started_at, finished_at, error
                 FROM import_runs ORDER BY started_at DESC, id DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(params![limit as i64], row_to_import_run)
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn list_staged_bookmarks(
        &self,
        source_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<StagedBookmark>, StoreError> {
        let conn = self.connect()?;
        let mut statement = conn
            .prepare(
                "SELECT id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                        domain, date_added, date_last_used, status, target_tags_json,
                        target_collections_json, item_id, imported_at, updated_at
                 FROM bookmark_entries
                 WHERE (?1 IS NULL OR source_id = ?1)
                 ORDER BY updated_at DESC, id DESC LIMIT ?2",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(params![source_id, limit as i64], row_to_staged_bookmark)
            .map_err(db_error)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)
    }

    fn query_staged_bookmarks(
        &self,
        filter: &BookmarkFilter,
    ) -> Result<BookmarkListResult, StoreError> {
        let conn = self.connect()?;
        let folder_prefix = if filter.folder_path.is_empty() {
            None
        } else {
            Some(
                serde_json::to_string(&filter.folder_path)
                    .map_err(|error| StoreError::Serialization(error.to_string()))?
                    .trim_end_matches(']')
                    .to_owned(),
            )
        };
        let query = filter
            .query
            .as_deref()
            .map(str::trim)
            .filter(|query| !query.is_empty())
            .map(|query| format!("%{query}%"));
        let base_params = vec![
            filter
                .source_id
                .clone()
                .map(SqlValue::Text)
                .unwrap_or(SqlValue::Null),
            filter
                .status
                .clone()
                .map(SqlValue::Text)
                .unwrap_or(SqlValue::Null),
            filter
                .domain
                .clone()
                .map(SqlValue::Text)
                .unwrap_or(SqlValue::Null),
            SqlValue::Integer(i64::from(filter.duplicate_only)),
            query.map(SqlValue::Text).unwrap_or(SqlValue::Null),
            folder_prefix.map(SqlValue::Text).unwrap_or(SqlValue::Null),
        ];
        let filter_sql = "WHERE (?1 IS NULL OR be.source_id = ?1)
             AND (?2 IS NULL OR be.status = ?2)
             AND (?3 IS NULL OR be.domain = ?3)
             AND (?4 = 0 OR EXISTS (
                 SELECT 1 FROM bookmark_entries duplicate
                 WHERE duplicate.url_key = be.url_key AND duplicate.id <> be.id
             ))
             AND (?5 IS NULL OR be.title LIKE ?5 OR be.url_raw LIKE ?5)
             AND (?6 IS NULL OR be.folder_path_json LIKE ?6 || '%')";
        let total: i64 = conn
            .query_row(
                &format!("SELECT COUNT(*) FROM bookmark_entries be {filter_sql}"),
                rusqlite::params_from_iter(base_params.iter()),
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut params = base_params;
        params.push(SqlValue::Integer(filter.limit.min(500) as i64));
        params.push(SqlValue::Integer(filter.offset as i64));
        let mut statement = conn
            .prepare(&format!(
                "SELECT id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                        domain, date_added, date_last_used, status, target_tags_json,
                        target_collections_json, item_id, imported_at, updated_at
                 FROM bookmark_entries be {filter_sql}
                 ORDER BY be.updated_at DESC, be.id DESC
                 LIMIT ?7 OFFSET ?8"
            ))
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                rusqlite::params_from_iter(params.iter()),
                row_to_staged_bookmark,
            )
            .map_err(db_error)?;
        let bookmarks = rows
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;
        Ok(BookmarkListResult { bookmarks, total })
    }

    fn bookmark_facets(&self) -> Result<BookmarkFacets, StoreError> {
        let conn = self.connect()?;
        let mut profiles_stmt = conn
            .prepare(
                "SELECT s.id, COALESCE(NULLIF(s.profile_name, ''), s.profile_label), COUNT(be.id)
                 FROM import_sources s
                 LEFT JOIN bookmark_entries be ON be.source_id = s.id
                 GROUP BY s.id ORDER BY s.profile_label",
            )
            .map_err(db_error)?;
        let profiles = profiles_stmt
            .query_map([], |row| {
                Ok(BookmarkFacet {
                    value: row.get(0)?,
                    label: row.get(1)?,
                    count: row.get(2)?,
                })
            })
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;

        let mut folders_stmt = conn
            .prepare(
                "SELECT folder_path_json, COUNT(*)
                 FROM bookmark_entries GROUP BY folder_path_json
                 ORDER BY COUNT(*) DESC, folder_path_json LIMIT 200",
            )
            .map_err(db_error)?;
        let folders = folders_stmt
            .query_map([], |row| {
                let value: String = row.get(0)?;
                let label = serde_json::from_str::<Vec<String>>(&value)
                    .map(|path| path.join(" / "))
                    .unwrap_or_else(|_| value.clone());
                Ok(BookmarkFacet {
                    value,
                    label,
                    count: row.get(1)?,
                })
            })
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;

        let mut domains_stmt = conn
            .prepare(
                "SELECT domain, COUNT(*) FROM bookmark_entries
                 WHERE domain <> '' GROUP BY domain
                 ORDER BY COUNT(*) DESC, domain LIMIT 200",
            )
            .map_err(db_error)?;
        let domains = domains_stmt
            .query_map([], |row| {
                Ok(BookmarkFacet {
                    value: row.get(0)?,
                    label: row.get(0)?,
                    count: row.get(1)?,
                })
            })
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;

        let mut statuses_stmt = conn
            .prepare(
                "SELECT status, COUNT(*) FROM bookmark_entries GROUP BY status ORDER BY status",
            )
            .map_err(db_error)?;
        let statuses = statuses_stmt
            .query_map([], |row| {
                Ok(BookmarkFacet {
                    value: row.get(0)?,
                    label: row.get(0)?,
                    count: row.get(1)?,
                })
            })
            .map_err(db_error)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_error)?;

        let duplicate_groups: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM (
                    SELECT url_key FROM bookmark_entries
                    GROUP BY url_key HAVING COUNT(*) > 1
                 )",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;

        Ok(BookmarkFacets {
            profiles,
            folders,
            domains,
            statuses,
            duplicate_groups,
        })
    }

    fn update_staged_bookmarks(
        &self,
        ids: &[String],
        status: Option<&str>,
        target_tags: Option<Vec<String>>,
        target_collections: Option<Vec<String>>,
        now: &str,
    ) -> Result<usize, StoreError> {
        if ids.is_empty()
            || (status.is_none() && target_tags.is_none() && target_collections.is_none())
        {
            return Ok(0);
        }
        let mut conn = self.connect()?;
        let tx = conn.transaction().map_err(db_error)?;
        let tags_json = target_tags
            .map(|tags| serde_json::to_string(&tags))
            .transpose()
            .map_err(|error| StoreError::Serialization(error.to_string()))?;
        let collections_json = target_collections
            .map(|collections| serde_json::to_string(&collections))
            .transpose()
            .map_err(|error| StoreError::Serialization(error.to_string()))?;
        let mut changed = 0usize;
        for id in ids {
            changed += tx
                .execute(
                    "UPDATE bookmark_entries
                     SET status = COALESCE(?1, status),
                         target_tags_json = COALESCE(?2, target_tags_json),
                         target_collections_json = COALESCE(?3, target_collections_json),
                         updated_at = ?4
                     WHERE id = ?5",
                    params![status, tags_json, collections_json, now, id],
                )
                .map_err(db_error)?;
        }
        tx.commit().map_err(db_error)?;
        Ok(changed)
    }

    fn get_staged_bookmark(&self, id: &str) -> Result<Option<StagedBookmark>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                    domain, date_added, date_last_used, status, target_tags_json,
                    target_collections_json, item_id, imported_at, updated_at
             FROM bookmark_entries WHERE id = ?1",
            params![id],
            row_to_staged_bookmark,
        )
        .optional()
        .map_err(db_error)
    }

    fn mark_bookmark_promoted(
        &self,
        id: &str,
        item_id: &str,
        now: &str,
    ) -> Result<Option<StagedBookmark>, StoreError> {
        let conn = self.connect()?;
        let changed = conn
            .execute(
                "UPDATE bookmark_entries
                 SET status = 'promoted', item_id = ?1, updated_at = ?2
                 WHERE id = ?3",
                params![item_id, now, id],
            )
            .map_err(db_error)?;
        if changed == 0 {
            return Ok(None);
        }
        self.get_staged_bookmark(id)
    }

    fn bookmark_for_item(&self, item_id: &str) -> Result<Option<StagedBookmark>, StoreError> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, source_id, external_id, root, folder_path_json, title, url_raw, url_key,
                    domain, date_added, date_last_used, status, target_tags_json,
                    target_collections_json, item_id, imported_at, updated_at
             FROM bookmark_entries WHERE item_id = ?1 LIMIT 1",
            params![item_id],
            row_to_staged_bookmark,
        )
        .optional()
        .map_err(db_error)
    }
}

fn read_import_source(conn: &Connection, id: &str) -> Result<ImportSource, StoreError> {
    conn.query_row(
        "SELECT id, kind, source_key, profile_label, profile_name, created_at, last_scanned_at
         FROM import_sources WHERE id = ?1",
        params![id],
        |row| {
            Ok(ImportSource {
                id: row.get(0)?,
                kind: row.get(1)?,
                source_key: row.get(2)?,
                profile_label: row.get(3)?,
                profile_name: row.get(4)?,
                created_at: row.get(5)?,
                last_scanned_at: row.get(6)?,
            })
        },
    )
    .map_err(db_error)
}

fn read_import_run(conn: &Connection, id: &str) -> Result<ImportRun, StoreError> {
    conn.query_row(
        "SELECT id, source_id, status, total, processed, inserted, updated, skipped,
                started_at, finished_at, error
         FROM import_runs WHERE id = ?1",
        params![id],
        row_to_import_run,
    )
    .map_err(db_error)
}

fn row_to_import_run(row: &Row<'_>) -> rusqlite::Result<ImportRun> {
    Ok(ImportRun {
        id: row.get(0)?,
        source_id: row.get(1)?,
        status: row.get(2)?,
        total: row.get(3)?,
        processed: row.get(4)?,
        inserted: row.get(5)?,
        updated: row.get(6)?,
        skipped: row.get(7)?,
        started_at: row.get(8)?,
        finished_at: row.get(9)?,
        error: row.get(10)?,
    })
}

fn row_to_staged_bookmark(row: &Row<'_>) -> rusqlite::Result<StagedBookmark> {
    let folder_path_json: String = row.get(4)?;
    let target_tags_json: String = row.get(12)?;
    let target_collections_json: String = row.get(13)?;
    Ok(StagedBookmark {
        id: row.get(0)?,
        source_id: row.get(1)?,
        external_id: row.get(2)?,
        root: row.get(3)?,
        folder_path: serde_json::from_str(&folder_path_json).unwrap_or_default(),
        title: row.get(5)?,
        url_raw: row.get(6)?,
        url_key: row.get(7)?,
        domain: row.get(8)?,
        date_added: row.get(9)?,
        date_last_used: row.get(10)?,
        status: row.get(11)?,
        target_tags: serde_json::from_str(&target_tags_json).unwrap_or_default(),
        target_collections: serde_json::from_str(&target_collections_json).unwrap_or_default(),
        item_id: row.get(14)?,
        imported_at: row.get(15)?,
        updated_at: row.get(16)?,
    })
}

fn ensure_event_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(events)")
        .map_err(db_error)?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_error)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db_error)?;
    if !names.iter().any(|existing| existing == "hlc") {
        conn.execute(
            "ALTER TABLE events ADD COLUMN hlc TEXT NOT NULL DEFAULT ''",
            [],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

fn ensure_saved_view_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(saved_views)")
        .map_err(db_error)?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_error)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db_error)?;
    for (name, ddl) in [
        ("layout", "ALTER TABLE saved_views ADD COLUMN layout TEXT"),
        ("columns", "ALTER TABLE saved_views ADD COLUMN columns TEXT"),
    ] {
        if !names.iter().any(|existing| existing == name) {
            conn.execute(ddl, []).map_err(db_error)?;
        }
    }
    Ok(())
}

fn ensure_sync_peer_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(sync_peers)")
        .map_err(db_error)?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_error)?
        .collect::<rusqlite::Result<_>>()
        .map_err(db_error)?;
    if !names.iter().any(|existing| existing == "remote_head") {
        conn.execute(
            "ALTER TABLE sync_peers ADD COLUMN remote_head INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

fn ensure_bookmark_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut statement = conn
        .prepare("PRAGMA table_info(bookmark_entries)")
        .map_err(db_error)?;
    let has_domain = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(db_error)?
        .filter_map(Result::ok)
        .any(|name| name == "domain");
    if !has_domain {
        conn.execute(
            "ALTER TABLE bookmark_entries ADD COLUMN domain TEXT NOT NULL DEFAULT ''",
            [],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

fn ensure_collection_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(collections)")
        .map_err(db_error)?;
    let columns: Vec<String> = stmt
        .query_map([], |row| row.get(1))
        .map_err(db_error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_error)?;
    drop(stmt);

    if !columns.iter().any(|name| name == "id") {
        conn.execute("ALTER TABLE collections ADD COLUMN id TEXT", [])
            .map_err(db_error)?;
    }
    let mut stmt = conn
        .prepare("SELECT name FROM collections WHERE id IS NULL OR id = ''")
        .map_err(db_error)?;
    let missing: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(db_error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_error)?;
    drop(stmt);
    for name in missing {
        conn.execute(
            "UPDATE collections SET id = ?1 WHERE name = ?2",
            params![ulid::Ulid::new().to_string(), name],
        )
        .map_err(db_error)?;
    }
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_collections_id ON collections(id)",
        [],
    )
    .map_err(db_error)?;
    Ok(())
}

fn ensure_item_columns(conn: &Connection) -> Result<(), StoreError> {
    let mut stmt = conn.prepare("PRAGMA table_info(items)").map_err(db_error)?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get(1))
        .map_err(db_error)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_error)?;
    drop(stmt);

    let columns = [
        (
            "lifecycle",
            "ALTER TABLE items ADD COLUMN lifecycle TEXT NOT NULL DEFAULT 'active'",
        ),
        (
            "tags_json",
            "ALTER TABLE items ADD COLUMN tags_json TEXT NOT NULL DEFAULT '[]'",
        ),
        (
            "collections_json",
            "ALTER TABLE items ADD COLUMN collections_json TEXT NOT NULL DEFAULT '[]'",
        ),
        (
            "relations_json",
            "ALTER TABLE items ADD COLUMN relations_json TEXT NOT NULL DEFAULT '[]'",
        ),
        (
            "blocks_json",
            "ALTER TABLE items ADD COLUMN blocks_json TEXT NOT NULL DEFAULT '{}'",
        ),
    ];

    for (name, ddl) in columns {
        if !names.iter().any(|existing| existing == name) {
            conn.execute(ddl, []).map_err(db_error)?;
        }
    }
    Ok(())
}

fn record_audit_issue(errors: &mut Vec<AuditIssue>, truncated: &mut bool, issue: AuditIssue) {
    if errors.len() < MAX_AUDIT_ERRORS {
        errors.push(issue);
    } else {
        *truncated = true;
    }
}

fn event_type(event: &ItemEvent) -> &'static str {
    match event {
        ItemEvent::Created { .. } => "item.created",
        ItemEvent::Updated { .. } => "item.updated",
        ItemEvent::Archived { .. } => "item.archived",
        ItemEvent::Trashed { .. } => "item.trashed",
        ItemEvent::Restored { .. } => "item.restored",
    }
}

fn set_history(
    events: &[ItemEvent],
    event_ids: &[String],
    collections: bool,
) -> std::collections::HashMap<String, std::collections::HashSet<String>> {
    let mut state: std::collections::HashMap<String, std::collections::HashSet<String>> =
        std::collections::HashMap::new();
    let mut current: Vec<String> = Vec::new();
    for (event, event_id) in events.iter().zip(event_ids.iter()) {
        let ItemEvent::Updated {
            tags,
            collections: next_collections,
            ..
        } = event
        else {
            continue;
        };
        let next = if collections {
            next_collections.clone().unwrap_or_default()
        } else {
            tags.clone().unwrap_or_default()
        };
        for value in &next {
            if !current.contains(value) {
                state
                    .entry(value.clone())
                    .or_default()
                    .insert(event_id.clone());
            }
        }
        for value in &current {
            if !next.contains(value) {
                state.remove(value);
            }
        }
        current = next;
    }
    state
}

fn merge_set_history(
    ours: &std::collections::HashMap<String, std::collections::HashSet<String>>,
    theirs: &std::collections::HashMap<String, std::collections::HashSet<String>>,
) -> Vec<String> {
    let mut values: Vec<String> = ours
        .keys()
        .chain(theirs.keys())
        .cloned()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    values.sort();
    values
        .into_iter()
        .filter(|value| {
            ours.get(value).is_some_and(|dots| !dots.is_empty())
                || theirs.get(value).is_some_and(|dots| !dots.is_empty())
        })
        .collect()
}

fn merge_item_manual(
    ours: &Item,
    theirs: &Item,
    stream_id: &str,
    choices: &[&SyncFieldChoice],
) -> Option<Item> {
    let pick = |field: &str| {
        choices
            .iter()
            .find(|choice| choice.field == field && choice.stream_id == stream_id)
            .map(|choice| choice.side)
    };
    let mut merged = ours.clone();
    macro_rules! merge {
        ($field:ident, $name:literal) => {
            if ours.$field != theirs.$field {
                match pick($name)? {
                    SyncFieldSide::Ours => {}
                    SyncFieldSide::Theirs => merged.$field = theirs.$field.clone(),
                }
            }
        };
    }
    merge!(title, "title");
    merge!(body, "body");
    merge!(tags, "tags");
    merge!(collections, "collections");
    merge!(relations, "relations");
    merge!(blocks, "blocks");
    Some(merged)
}

fn conflict_fields(current: &Item, theirs: &Item) -> Vec<String> {
    let mut fields = Vec::new();
    if current.title != theirs.title {
        fields.push("title".to_owned());
    }
    if current.body != theirs.body {
        fields.push("body".to_owned());
    }
    if current.tags != theirs.tags {
        fields.push("tags".to_owned());
    }
    if current.collections != theirs.collections {
        fields.push("collections".to_owned());
    }
    if current.relations != theirs.relations {
        fields.push("relations".to_owned());
    }
    if current.blocks != theirs.blocks {
        fields.push("blocks".to_owned());
    }
    fields
}

fn merge_field<T: PartialEq + Clone>(base: &T, ours: &T, theirs: &T) -> Option<T> {
    if ours == theirs {
        Some(ours.clone())
    } else if ours == base {
        Some(theirs.clone())
    } else if theirs == base {
        Some(ours.clone())
    } else {
        None
    }
}

fn merge_item_three_way(base: &Item, ours: &Item, theirs: &Item) -> Option<Item> {
    let mut merged = ours.clone();
    merged.title = merge_field(&base.title, &ours.title, &theirs.title)?;
    merged.body = merge_field(&base.body, &ours.body, &theirs.body)?;
    let mut tags = ours.tags.clone();
    for tag in &theirs.tags {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    merged.tags = tags;
    let mut collections = ours.collections.clone();
    for collection in &theirs.collections {
        if !collections.contains(collection) {
            collections.push(collection.clone());
        }
    }
    merged.collections = collections;
    merged.relations = merge_field(&base.relations, &ours.relations, &theirs.relations)?;
    merged.blocks = merge_field(&base.blocks, &ours.blocks, &theirs.blocks)?;
    Some(merged)
}

#[derive(Default)]
struct FieldTimes {
    title: Option<String>,
    body: Option<String>,
    tags: Option<String>,
    collections: Option<String>,
    relations: Option<String>,
    blocks: Option<String>,
}

fn field_times(events: &[ItemEvent], times: &[String]) -> FieldTimes {
    let mut result = FieldTimes::default();
    let mut state: Option<Item> = None;
    for (event, at) in events.iter().zip(times.iter()) {
        let next = evolve(state.as_ref(), event);
        if let (Some(previous), Some(current)) = (state.as_ref(), next.as_ref()) {
            if previous.title != current.title {
                result.title = Some(at.clone());
            }
            if previous.body != current.body {
                result.body = Some(at.clone());
            }
            if previous.tags != current.tags {
                result.tags = Some(at.clone());
            }
            if previous.collections != current.collections {
                result.collections = Some(at.clone());
            }
            if previous.relations != current.relations {
                result.relations = Some(at.clone());
            }
            if previous.blocks != current.blocks {
                result.blocks = Some(at.clone());
            }
        }
        state = next;
    }
    result
}

fn choose_lww<T: PartialEq + Clone>(
    ours: &T,
    theirs: &T,
    ours_at: &Option<String>,
    theirs_at: &Option<String>,
) -> Option<T> {
    if ours == theirs {
        return Some(ours.clone());
    }
    match (ours_at, theirs_at) {
        (Some(ours_at), Some(theirs_at)) => {
            if ours_at > theirs_at {
                Some(ours.clone())
            } else if theirs_at > ours_at {
                Some(theirs.clone())
            } else {
                None
            }
        }
        (Some(_), None) => Some(ours.clone()),
        (None, Some(_)) => Some(theirs.clone()),
        (None, None) => None,
    }
}

fn merge_field_lww(
    ours: &Item,
    theirs: &Item,
    ours_events: &[ItemEvent],
    ours_times: &[String],
    theirs_events: &[ItemEvent],
    theirs_times: &[String],
) -> Option<Item> {
    let ours_meta = field_times(ours_events, ours_times);
    let theirs_meta = field_times(theirs_events, theirs_times);
    let mut merged = ours.clone();
    merged.title = choose_lww(
        &ours.title,
        &theirs.title,
        &ours_meta.title,
        &theirs_meta.title,
    )?;
    merged.body = choose_lww(&ours.body, &theirs.body, &ours_meta.body, &theirs_meta.body)?;
    merged.tags = ours.tags.clone();
    merged.collections = ours.collections.clone();
    merged.relations = choose_lww(
        &ours.relations,
        &theirs.relations,
        &ours_meta.relations,
        &theirs_meta.relations,
    )?;
    merged.blocks = choose_lww(
        &ours.blocks,
        &theirs.blocks,
        &ours_meta.blocks,
        &theirs_meta.blocks,
    )?;
    Some(merged)
}

fn append_item_update(
    tx: &rusqlite::Transaction<'_>,
    current: &Item,
    next: &Item,
    hlc: &str,
) -> Result<(), StoreError> {
    let at = now_rfc3339();
    let version = current.version + 1;
    let event = ItemEvent::Updated {
        id: next.id.clone(),
        title: next.title.clone(),
        body: next.body.clone(),
        at: at.clone(),
        version,
        tags: Some(next.tags.clone()),
        collections: Some(next.collections.clone()),
        relations: Some(next.relations.clone()),
        blocks: Some(next.blocks.clone()),
    };
    let payload =
        serde_json::to_string(&event).map_err(|err| StoreError::Serialization(err.to_string()))?;
    let next_seq: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(stream_seq), 0) + 1
             FROM events WHERE stream_id = ?1",
            params![next.id],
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
    let hash = event_hash(&prev_hash, &event_id, &payload, &at);
    tx.execute(
        "INSERT INTO events
            (event_id, stream_id, stream_seq, event_type, payload_json,
             recorded_at, hlc, prev_hash, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            event_id,
            next.id,
            next_seq,
            event_type(&event),
            payload,
            at,
            hlc,
            prev_hash,
            hash
        ],
    )
    .map_err(db_error)?;
    tx.execute(
        "INSERT OR REPLACE INTO items
            (id, title, body, created_at, updated_at, version, lifecycle,
             tags_json, collections_json, relations_json, blocks_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            current.id,
            next.title,
            next.body,
            current.created_at,
            at,
            version as i64,
            current.lifecycle.as_str(),
            serde_json::to_string(&next.tags).unwrap_or_else(|_| "[]".to_owned()),
            serde_json::to_string(&next.collections).unwrap_or_else(|_| "[]".to_owned()),
            serde_json::to_string(&next.relations).unwrap_or_else(|_| "[]".to_owned()),
            serde_json::to_string(&next.blocks).unwrap_or_else(|_| "{}".to_owned())
        ],
    )
    .map_err(db_error)?;
    Ok(())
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
    let lifecycle_raw: String = row.get(6)?;
    let lifecycle = lifecycle_raw
        .parse::<Lifecycle>()
        .map_err(|_| rusqlite::Error::InvalidColumnType(6, "lifecycle".to_owned(), Type::Text))?;
    let tags: Vec<String> = serde_json::from_str(&row.get::<_, String>(7)?).unwrap_or_default();
    let collections: Vec<String> =
        serde_json::from_str(&row.get::<_, String>(8)?).unwrap_or_default();
    let relations: Vec<lh_domain::ItemRelation> =
        serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default();
    let blocks: lh_blocks::BlockDocument =
        serde_json::from_str(&row.get::<_, String>(10)?).unwrap_or_default();
    Ok(Item {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        version: row.get::<_, i64>(5)? as u64,
        lifecycle,
        tags,
        collections,
        relations,
        blocks,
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
        hlc: row.get(7)?,
        prev_hash: row.get(8)?,
        hash: row.get(9)?,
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

fn collect_asset_ids(text: &str, out: &mut std::collections::HashSet<String>) {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index + 64 <= bytes.len() {
        if bytes[index].is_ascii_hexdigit()
            && bytes[index..index + 64]
                .iter()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            out.insert(text[index..index + 64].to_owned());
            index += 64;
        } else {
            index += 1;
        }
    }
}

fn load_or_create_device_id(db_path: &std::path::Path) -> String {
    let directory = db_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    let path = directory.join("device-id");
    if let Ok(value) = std::fs::read_to_string(&path) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    let id = ulid::Ulid::new().to_string();
    let _ = std::fs::write(&path, format!("{id}\n"));
    id
}

fn sync_item_collections(tx: &rusqlite::Transaction<'_>, item: &Item) -> Result<(), StoreError> {
    tx.execute(
        "DELETE FROM item_collections WHERE item_id = ?1",
        params![item.id],
    )
    .map_err(db_error)?;
    for name in &item.collections {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM collections WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        let id = if let Some(id) = existing {
            id
        } else {
            let id = ulid::Ulid::new().to_string();
            tx.execute(
                "INSERT INTO collections (id, name, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?3)",
                params![id, name, item.updated_at],
            )
            .map_err(db_error)?;
            id
        };
        tx.execute(
            "INSERT OR IGNORE INTO item_collections (item_id, collection_id)
             VALUES (?1, ?2)",
            params![item.id, id],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

fn vector_clock<'a>(
    hlcs: impl Iterator<Item = &'a str>,
) -> std::collections::BTreeMap<String, u64> {
    let mut clock = std::collections::BTreeMap::new();
    for hlc in hlcs {
        if let Some(device) = hlc.rsplit('-').next()
            && !device.is_empty()
        {
            *clock.entry(device.to_owned()).or_insert(0) += 1;
        }
    }
    clock
}

fn directory_size(path: &std::path::Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                directory_size(&path)
            } else {
                entry.metadata().map(|metadata| metadata.len()).unwrap_or(0)
            }
        })
        .sum()
}

fn preview_body(body: &str) -> String {
    body.chars().take(2_000).collect()
}

fn blocks_json(blocks: &lh_blocks::BlockDocument) -> String {
    serde_json::to_string_pretty(blocks).unwrap_or_else(|_| "{}".to_owned())
}

fn now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("UTC timestamps always format as RFC3339")
}

fn db_error(err: rusqlite::Error) -> StoreError {
    StoreError::Backend(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lh_domain::{CommandContext, ItemCommand, ItemRelation, decide, evolve, replay};
    use tempfile::tempdir;

    fn make_item(title: &str, id: &str) -> (Item, ItemEvent) {
        let decision = decide(
            None,
            ItemCommand::Create {
                title: title.to_owned(),
                body: "hello world".to_owned(),
                blocks: None,
            },
            &CommandContext {
                id: id.to_owned(),
                now: "2026-12-09T07:00:00Z".to_owned(),
            },
        )
        .expect("valid command");
        let event = decision.events[0].clone();
        let item = replay(&decision.events).expect("created item");
        (item, event)
    }

    fn append(store: &SqliteStore, current: &Item, command: ItemCommand) -> Item {
        let decision = decide(
            Some(current),
            command,
            &CommandContext {
                id: current.id.clone(),
                now: "2026-12-09T08:00:00Z".to_owned(),
            },
        )
        .expect("valid transition");
        let event = decision.events[0].clone();
        let item = evolve(Some(current), &event).expect("next item");
        store.append_event(&event, &item).expect("append");
        item
    }

    #[test]
    fn append_list_search_and_audit() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open store");
        let (item, event) = make_item("  Local-first notes  ", "01JTESTITEM000000000000001");

        store.append_event(&event, &item).expect("append");

        let items = store.list_items(Some(Lifecycle::Active), 10).expect("list");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Local-first notes");
        assert_eq!(items[0].lifecycle, Lifecycle::Active);

        let hits = store
            .search_items("local", Some(Lifecycle::Active), 10)
            .expect("search");
        assert_eq!(hits.len(), 1);

        let misses = store
            .search_items("nomatch", Some(Lifecycle::Active), 10)
            .expect("search");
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
    fn lifecycle_events_update_projection_and_filters() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open store");
        let (item, event) = make_item("Lifecycle", "01JTESTITEM000000000000003");
        store.append_event(&event, &item).expect("append created");

        let updated = append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Lifecycle v2".to_owned(),
                body: "updated body".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: 1,
            },
        );
        assert_eq!(updated.version, 2);
        assert_eq!(
            store
                .get_item(&item.id)
                .expect("get")
                .expect("exists")
                .title,
            "Lifecycle v2"
        );

        let archived = append(
            &store,
            &updated,
            ItemCommand::Archive {
                id: item.id.clone(),
                expected_version: 2,
            },
        );
        assert_eq!(archived.lifecycle, Lifecycle::Archived);
        assert!(
            store
                .list_items(Some(Lifecycle::Active), 10)
                .expect("active")
                .is_empty()
        );
        assert_eq!(
            store
                .list_items(Some(Lifecycle::Archived), 10)
                .expect("archived")
                .len(),
            1
        );

        let trashed = append(
            &store,
            &archived,
            ItemCommand::Trash {
                id: item.id.clone(),
                expected_version: 3,
            },
        );
        assert_eq!(trashed.lifecycle, Lifecycle::Trashed);
        assert_eq!(
            store
                .list_items(Some(Lifecycle::Trashed), 10)
                .expect("trashed")
                .len(),
            1
        );

        let restored = append(
            &store,
            &trashed,
            ItemCommand::Restore {
                id: item.id.clone(),
                expected_version: 4,
            },
        );
        assert_eq!(restored.lifecycle, Lifecycle::Active);
        assert_eq!(store.stats().expect("stats").events, 5);
    }

    #[test]
    fn collections_and_backlinks_are_derived() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let collection = store
            .create_collection("reading", "2026-12-09T07:00:00Z")
            .expect("create collection");
        assert_eq!(collection.name, "reading");
        assert!(!collection.id.is_empty());
        assert_eq!(store.list_collections().expect("list").len(), 1);
        let renamed = store
            .rename_collection(&collection.id, "reading-list", "2026-12-09T07:01:00Z")
            .expect("rename")
            .expect("exists");
        assert_eq!(renamed.name, "reading-list");
        assert_eq!(
            store
                .collection_by_id(&collection.id)
                .expect("get")
                .expect("exists")
                .name,
            "reading-list"
        );
        assert!(store.delete_collection(&collection.id).expect("delete"));
        assert!(store.list_collections().expect("list").is_empty());
        store
            .create_collection("reading", "2026-12-09T07:02:00Z")
            .expect("recreate collection");

        let (target, target_event) = make_item("Target", "01JTARGET0000000000000000");
        store.append_event(&target_event, &target).expect("target");
        let (source, source_event) = make_item("Source", "01JSOURCE00000000000000000");
        store.append_event(&source_event, &source).expect("source");
        let updated = append(
            &store,
            &source,
            ItemCommand::Update {
                id: source.id.clone(),
                title: "Source".to_owned(),
                body: "with relation".to_owned(),
                tags: Some(vec!["rust".to_owned()]),
                collections: Some(vec!["reading".to_owned()]),
                relations: Some(vec![ItemRelation {
                    predicate: "references".to_owned(),
                    target_id: target.id.clone(),
                }]),
                blocks: None,
                expected_version: 1,
            },
        );
        let backlinks = store.backlinks(&target.id).expect("backlinks");
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_id, updated.id);
        assert_eq!(backlinks[0].predicate, "references");
        assert_eq!(store.list_collections().expect("list").len(), 1);
    }

    #[test]
    fn backups_rotate_and_restore_into_empty_vault() {
        let dir = tempdir().expect("temp dir");
        let source = SqliteStore::open(dir.path().join("source.sqlite")).expect("source");
        let (item, event) = make_item("Backup", "01JTESTITEM000000000000010");
        source.append_event(&event, &item).expect("append");
        source.create_backup("2026-12-09T08:00:00Z", 2).expect("b1");
        source.create_backup("2026-12-09T08:01:00Z", 2).expect("b2");
        let latest = source.create_backup("2026-12-09T08:02:00Z", 2).expect("b3");
        let backups = source.list_backups().expect("list");
        assert_eq!(backups.len(), 2);
        assert_eq!(backups[0].name, latest.name);

        let target_dir = tempdir().expect("temp dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&latest.name),
            target.backups_dir().join(&latest.name),
        )
        .expect("copy");
        let report = target.restore_backup(&latest.name).expect("restore");
        assert_eq!(report.items, 1);
        assert!(target.get_item(&item.id).expect("get").is_some());

        let diagnostics = source.diagnostics().expect("diagnostics");
        assert_eq!(diagnostics.items, 1);
        assert_eq!(diagnostics.events, 1);
        assert_eq!(diagnostics.backups, 2);
    }

    #[test]
    fn item_history_replays_versions() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("History", "01JTESTITEM000000000000009");
        store.append_event(&event, &item).expect("append");
        append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "History v2".to_owned(),
                body: "two".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: 1,
            },
        );
        let history = store.item_history(&item.id).expect("history");
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].version, 1);
        assert_eq!(history[0].title, "History");
        let first = store
            .item_at_version(&item.id, 1)
            .expect("get")
            .expect("exists");
        assert_eq!(first.title, "History");
        assert_eq!(first.body, "hello world");
    }

    #[test]
    fn snapshot_round_trips_assets() {
        let dir = tempdir().expect("temp dir");
        let source = SqliteStore::open(dir.path().join("source.sqlite")).expect("source");
        let asset = source
            .put_asset(
                "hello.txt",
                "text/plain",
                b"snapshot asset",
                "2026-12-09T07:00:00Z",
            )
            .expect("asset");
        let snapshot = source
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("export");
        assert_eq!(snapshot.schema_version, SNAPSHOT_SCHEMA_VERSION);
        assert_eq!(snapshot.assets.len(), 1);
        assert_eq!(snapshot.assets[0].id, asset.id);

        let target_dir = tempdir().expect("temp dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        target.import_snapshot(&snapshot).expect("import");
        let (restored, bytes) = target.get_asset(&asset.id).expect("get").expect("exists");
        assert_eq!(restored.name, "hello.txt");
        assert_eq!(bytes, b"snapshot asset");
    }

    #[test]
    fn merge_backup_adds_missing_items_and_skips_existing() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000020");
        source.append_event(&a_event, &a).expect("a");
        let (b, b_event) = make_item("B", "01JTESTITEM000000000000021");
        source.append_event(&b_event, &b).expect("b");
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (c, c_event) = make_item("C", "01JTESTITEM000000000000022");
        target.append_event(&c_event, &c).expect("c");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let manifest = target.inspect_backup(&backup.name).expect("manifest");
        assert_eq!(manifest.new_items, 2);
        assert_eq!(manifest.existing_items, 0);
        assert_eq!(manifest.asset_bytes, 0);
        assert_eq!(manifest.changes.len(), 2);
        assert!(
            manifest
                .changes
                .iter()
                .all(|change| change.kind == RestoreChangeKind::New)
        );
        assert!(!manifest.plan_token.is_empty());
        let plan = target.sync_plan(&backup.name).expect("sync plan");
        assert_eq!(plan.missing_items, 2);
        assert_eq!(plan.missing_events, 2);
        assert_eq!(plan.conflicting_events, 0);

        let report = target
            .merge_backup(&backup.name, MergeConflict::Skip)
            .expect("merge");
        assert_eq!(report.added, 2);
        assert_eq!(report.updated, 0);
        assert_eq!(report.skipped, 0);
        assert_eq!(target.stats().expect("stats").items, 3);
        let after = target.inspect_backup(&backup.name).expect("manifest after");
        assert_eq!(after.new_items, 0);
        assert_eq!(after.existing_items, 2);
        assert!(
            after
                .changes
                .iter()
                .all(|change| change.kind == RestoreChangeKind::Same)
        );
        let (extra, extra_event) = make_item("D", "01JTESTITEM000000000000023");
        target.append_event(&extra_event, &extra).expect("d");
        let stale = target.inspect_backup(&backup.name).expect("stale manifest");
        assert_ne!(after.plan_token, stale.plan_token);
        let again = target
            .merge_backup(&backup.name, MergeConflict::Skip)
            .expect("merge again");
        assert_eq!(again.added, 0);
        assert_eq!(again.updated, 0);
        assert_eq!(again.skipped, 2);
    }

    #[test]
    fn sync_apply_extends_prefix_compatible_stream() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000050");
        source.append_event(&a_event, &a).expect("a");
        let updated = append(
            &source,
            &a,
            ItemCommand::Update {
                id: a.id.clone(),
                title: "A2".to_owned(),
                body: "hello world".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: a.version,
            },
        );
        assert_eq!(updated.title, "A2");
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (same, same_event) = make_item("A", "01JTESTITEM000000000000050");
        target.append_event(&same_event, &same).expect("same");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let report = target
            .sync_apply(&backup.name, SyncConflictPolicy::Skip)
            .expect("sync apply");
        assert_eq!(report.applied_streams, 1);
        assert_eq!(report.applied_events, 1);
        assert_eq!(report.conflicted_streams, 0);
        assert_eq!(
            target
                .get_item(&same.id)
                .expect("get")
                .expect("exists")
                .title,
            "A2"
        );
        assert!(target.verify_audit().expect("audit").valid);
    }

    #[test]
    fn sync_apply_skips_diverged_stream() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000051");
        source.append_event(&a_event, &a).expect("a");
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (different, different_event) = make_item("Other", "01JTESTITEM000000000000051");
        target
            .append_event(&different_event, &different)
            .expect("different");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let report = target
            .sync_apply(&backup.name, SyncConflictPolicy::Skip)
            .expect("sync apply");
        assert_eq!(report.applied_streams, 0);
        assert_eq!(report.conflicted_streams, 1);
        assert_eq!(
            target
                .get_item(&different.id)
                .expect("get")
                .expect("exists")
                .title,
            "Other"
        );

        let lww = target
            .sync_apply(&backup.name, SyncConflictPolicy::Lww)
            .expect("lww");
        assert_eq!(lww.resolved_conflicts, 1);
        assert_eq!(
            target
                .get_item(&different.id)
                .expect("get")
                .expect("exists")
                .title,
            "Other"
        );

        let resolved = target
            .sync_apply(&backup.name, SyncConflictPolicy::Theirs)
            .expect("theirs");
        assert_eq!(resolved.resolved_conflicts, 1);
        assert_eq!(
            target
                .get_item(&different.id)
                .expect("get")
                .expect("exists")
                .title,
            "A"
        );
        assert!(target.verify_audit().expect("audit").valid);
    }

    #[test]
    fn sync_peers_round_trip_and_cursor() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let peer = SyncPeer {
            id: "peer-1".to_owned(),
            name: "local".to_owned(),
            url: "http://127.0.0.1:8787".to_owned(),
            token: "secret".to_owned(),
            since_seq: 0,
            remote_head: 0,
            enabled: true,
            last_synced_at: None,
            last_error: None,
            created_at: "2026-12-09T07:00:00Z".to_owned(),
            updated_at: "2026-12-09T07:00:00Z".to_owned(),
        };
        store.save_sync_peer(&peer).expect("save");
        assert_eq!(store.list_sync_peers().expect("list").len(), 1);
        store
            .update_sync_peer_progress("peer-1", 42, "2026-12-09T08:00:00Z", None)
            .expect("progress");
        store
            .update_sync_peer_remote_head("peer-1", 99)
            .expect("remote head");
        let peers = store.list_sync_peers().expect("list");
        assert_eq!(peers[0].since_seq, 42);
        assert_eq!(peers[0].remote_head, 99);
        assert!(store.delete_sync_peer("peer-1").expect("delete"));
        assert!(store.list_sync_peers().expect("list").is_empty());
    }

    #[test]
    fn sync_pack_filters_by_cursor_and_applies() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("Pack A", "01JTESTITEM000000000000080");
        source.append_event(&a_event, &a).expect("a");
        let (b, b_event) = make_item("Pack B", "01JTESTITEM000000000000081");
        source.append_event(&b_event, &b).expect("b");

        let pack = source.sync_pack(0).expect("pack");
        assert_eq!(pack.events.len(), 2);
        assert_eq!(pack.from_seq, 0);
        assert_eq!(pack.to_seq, 2);
        let empty = source.sync_pack(pack.to_seq).expect("empty pack");
        assert!(empty.events.is_empty());

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let snapshot = Snapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            exported_at: "remote".to_owned(),
            items: pack.items,
            events: pack.events,
            assets: Vec::new(),
            bookmarks: Default::default(),
        };
        let report = target
            .sync_apply_snapshot(&snapshot, SyncConflictPolicy::Skip)
            .expect("apply pack");
        assert_eq!(report.applied_streams, 2);
        assert_eq!(target.stats().expect("stats").items, 2);
    }

    #[test]
    fn sync_apply_snapshot_accepts_remote_snapshot() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("Remote A", "01JTESTITEM000000000000070");
        source.append_event(&a_event, &a).expect("a");
        let snapshot = source
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("snapshot");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let report = target
            .sync_apply_snapshot(&snapshot, SyncConflictPolicy::Skip)
            .expect("apply snapshot");
        assert_eq!(report.applied_streams, 1);
        assert_eq!(target.stats().expect("stats").items, 1);
        assert!(target.verify_audit().expect("audit").valid);
    }

    #[test]
    fn sync_apply_fields_merges_disjoint_changes() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000060");
        source.append_event(&a_event, &a).expect("a");
        append(
            &source,
            &a,
            ItemCommand::Update {
                id: a.id.clone(),
                title: "A2".to_owned(),
                body: "hello world".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: a.version,
            },
        );
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (same, same_event) = make_item("A", "01JTESTITEM000000000000060");
        target.append_event(&same_event, &same).expect("same");
        append(
            &target,
            &same,
            ItemCommand::Update {
                id: same.id.clone(),
                title: "A".to_owned(),
                body: "ours body".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: same.version,
            },
        );
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let report = target
            .sync_apply(&backup.name, SyncConflictPolicy::Fields)
            .expect("fields");
        assert_eq!(report.resolved_conflicts, 1);
        assert_eq!(report.conflicted_streams, 0);
        let merged = target.get_item(&same.id).expect("get").expect("exists");
        assert_eq!(merged.title, "A2");
        assert_eq!(merged.body, "ours body");
        assert!(target.verify_audit().expect("audit").valid);
    }

    #[test]
    fn hlc_is_monotonic() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let first = store.next_hlc();
        let second = store.next_hlc();
        assert!(first < second);
        assert!(first.ends_with(&store.device_id));
        assert_eq!(first.len(), 13 + 1 + 5 + 1 + store.device_id.len());
    }

    #[test]
    fn hlc_observes_remote_clock() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        store.observe_hlc("9999999999999-00004-remote");
        let next = store.next_hlc();
        assert!(next.starts_with("9999999999999-00005-"));
    }

    #[test]
    fn manual_merge_uses_field_choices() {
        let (mut ours, _) = make_item("Ours", "01JTESTITEM000000000000130");
        ours.tags = vec!["ours-tag".to_owned()];
        let mut theirs = ours.clone();
        theirs.title = "Theirs".to_owned();
        theirs.tags = vec!["theirs-tag".to_owned()];
        let choices = [
            SyncFieldChoice {
                stream_id: ours.id.clone(),
                field: "title".to_owned(),
                side: SyncFieldSide::Theirs,
            },
            SyncFieldChoice {
                stream_id: ours.id.clone(),
                field: "tags".to_owned(),
                side: SyncFieldSide::Ours,
            },
        ];
        let refs: Vec<&SyncFieldChoice> = choices.iter().collect();
        let merged = merge_item_manual(&ours, &theirs, &ours.id, &refs).expect("merge");
        assert_eq!(merged.title, "Theirs");
        assert_eq!(merged.tags, vec!["ours-tag".to_owned()]);
    }

    #[test]
    fn set_history_keeps_concurrent_adds() {
        let (base, created) = make_item("A", "01JTESTITEM000000000000120");
        let add_x = ItemEvent::Updated {
            id: base.id.clone(),
            title: "A".to_owned(),
            body: "hello world".to_owned(),
            at: "2026-12-09T08:00:00Z".to_owned(),
            version: 2,
            tags: Some(vec!["x".to_owned()]),
            collections: None,
            relations: None,
            blocks: None,
        };
        let remove_x = ItemEvent::Updated {
            id: base.id.clone(),
            title: "A".to_owned(),
            body: "hello world".to_owned(),
            at: "2026-12-09T09:00:00Z".to_owned(),
            version: 3,
            tags: Some(Vec::new()),
            collections: None,
            relations: None,
            blocks: None,
        };
        let add_xy = ItemEvent::Updated {
            id: base.id.clone(),
            title: "A".to_owned(),
            body: "hello world".to_owned(),
            at: "2026-12-09T09:00:00Z".to_owned(),
            version: 3,
            tags: Some(vec!["x".to_owned(), "y".to_owned()]),
            collections: None,
            relations: None,
            blocks: None,
        };
        let ours = set_history(
            &[created.clone(), add_x.clone(), remove_x],
            &[
                "c".to_owned(),
                "ours-add".to_owned(),
                "ours-remove".to_owned(),
            ],
            false,
        );
        let concurrent = set_history(
            &[created.clone(), add_x.clone(), add_xy],
            &[
                "c".to_owned(),
                "theirs-add".to_owned(),
                "theirs-add-y".to_owned(),
            ],
            false,
        );
        let merged = merge_set_history(&ours, &concurrent);
        assert!(merged.contains(&"x".to_owned()));
        assert!(merged.contains(&"y".to_owned()));

        let sequential = set_history(&[created], &["c".to_owned()], false);
        let removed = merge_set_history(&ours, &sequential);
        assert!(!removed.contains(&"x".to_owned()));
    }

    #[test]
    fn field_lww_merges_newer_fields_and_conflicts_on_ties() {
        let (base, created) = make_item("A", "01JTESTITEM000000000000100");
        let ours_event = ItemEvent::Updated {
            id: base.id.clone(),
            title: "ours".to_owned(),
            body: base.body.clone(),
            at: "2026-12-09T09:00:00Z".to_owned(),
            version: 2,
            tags: None,
            collections: None,
            relations: None,
            blocks: None,
        };
        let theirs_event = ItemEvent::Updated {
            id: base.id.clone(),
            title: base.title.clone(),
            body: "theirs".to_owned(),
            at: "2026-12-09T09:00:00Z".to_owned(),
            version: 2,
            tags: None,
            collections: None,
            relations: None,
            blocks: None,
        };
        let ours = evolve(Some(&base), &ours_event).expect("ours");
        let theirs = evolve(Some(&base), &theirs_event).expect("theirs");
        let merged = merge_field_lww(
            &ours,
            &theirs,
            &[created.clone(), ours_event],
            &[
                "2026-12-09T07:00:00Z".to_owned(),
                "2026-12-09T09:00:00Z".to_owned(),
            ],
            &[created.clone(), theirs_event],
            &[
                "2026-12-09T07:00:00Z".to_owned(),
                "2026-12-09T09:00:00Z".to_owned(),
            ],
        )
        .expect("merged");
        assert_eq!(merged.title, "ours");
        assert_eq!(merged.body, "theirs");

        let tie_theirs = ItemEvent::Updated {
            id: base.id.clone(),
            title: "theirs tie".to_owned(),
            body: base.body.clone(),
            at: "2026-12-09T10:00:00Z".to_owned(),
            version: 2,
            tags: None,
            collections: None,
            relations: None,
            blocks: None,
        };
        let tie = evolve(Some(&base), &tie_theirs).expect("tie");
        assert!(
            merge_field_lww(
                &ours,
                &tie,
                &[
                    created.clone(),
                    ItemEvent::Updated {
                        id: base.id.clone(),
                        title: "ours tie".to_owned(),
                        body: base.body.clone(),
                        at: "2026-12-09T10:00:00Z".to_owned(),
                        version: 2,
                        tags: None,
                        collections: None,
                        relations: None,
                        blocks: None,
                    }
                ],
                &[
                    "2026-12-09T07:00:00Z".to_owned(),
                    "2026-12-09T10:00:00Z".to_owned(),
                ],
                &[created, tie_theirs],
                &[
                    "2026-12-09T07:00:00Z".to_owned(),
                    "2026-12-09T10:00:00Z".to_owned(),
                ],
            )
            .is_none()
        );
    }

    #[test]
    fn sync_apply_fields_union_tags() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000090");
        source.append_event(&a_event, &a).expect("a");
        append(
            &source,
            &a,
            ItemCommand::Update {
                id: a.id.clone(),
                title: "A".to_owned(),
                body: "hello world".to_owned(),
                tags: Some(vec!["theirs".to_owned()]),
                collections: None,
                relations: None,
                blocks: None,
                expected_version: a.version,
            },
        );
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (same, same_event) = make_item("A", "01JTESTITEM000000000000090");
        target.append_event(&same_event, &same).expect("same");
        append(
            &target,
            &same,
            ItemCommand::Update {
                id: same.id.clone(),
                title: "A".to_owned(),
                body: "hello world".to_owned(),
                tags: Some(vec!["ours".to_owned()]),
                collections: None,
                relations: None,
                blocks: None,
                expected_version: same.version,
            },
        );
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        target
            .sync_apply(&backup.name, SyncConflictPolicy::Fields)
            .expect("fields");
        let merged = target.get_item(&same.id).expect("get").expect("exists");
        assert!(merged.tags.contains(&"ours".to_owned()));
        assert!(merged.tags.contains(&"theirs".to_owned()));
    }

    #[test]
    fn sync_apply_fields_reports_conflicting_field() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000061");
        source.append_event(&a_event, &a).expect("a");
        append(
            &source,
            &a,
            ItemCommand::Update {
                id: a.id.clone(),
                title: "theirs".to_owned(),
                body: "hello world".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: a.version,
            },
        );
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (same, same_event) = make_item("A", "01JTESTITEM000000000000061");
        target.append_event(&same_event, &same).expect("same");
        append(
            &target,
            &same,
            ItemCommand::Update {
                id: same.id.clone(),
                title: "ours".to_owned(),
                body: "hello world".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: same.version,
            },
        );
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let report = target
            .sync_apply(&backup.name, SyncConflictPolicy::Fields)
            .expect("fields");
        assert_eq!(report.resolved_conflicts, 0);
        assert_eq!(report.conflicted_streams, 1);
        assert_eq!(
            target
                .get_item(&same.id)
                .expect("get")
                .expect("exists")
                .title,
            "ours"
        );
    }

    #[test]
    fn device_id_is_stable_across_reopen() {
        let dir = tempdir().expect("temp dir");
        let path = dir.path().join("vault.sqlite");
        let first = SqliteStore::open(&path).expect("open");
        let status = first.sync_status().expect("status");
        assert!(!status.device_id.is_empty());
        drop(first);
        let second = SqliteStore::open(&path).expect("reopen");
        assert_eq!(
            second.sync_status().expect("status").device_id,
            status.device_id
        );
    }

    #[test]
    fn sync_apply_rehashes_missing_streams() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (a, a_event) = make_item("A", "01JTESTITEM000000000000040");
        source.append_event(&a_event, &a).expect("a");
        let (b, b_event) = make_item("B", "01JTESTITEM000000000000041");
        source.append_event(&b_event, &b).expect("b");
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (c, c_event) = make_item("C", "01JTESTITEM000000000000042");
        target.append_event(&c_event, &c).expect("c");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let report = target
            .sync_apply(&backup.name, SyncConflictPolicy::Skip)
            .expect("sync apply");
        assert_eq!(report.applied_streams, 2);
        assert_eq!(report.applied_events, 2);
        assert_eq!(target.stats().expect("stats").items, 3);
        assert!(target.verify_audit().expect("audit").valid);
        let plan = target.sync_plan(&backup.name).expect("plan");
        assert_eq!(plan.missing_events, 0);
        assert_eq!(plan.conflicting_events, 0);
    }

    #[test]
    fn merge_overwrite_updates_existing_item() {
        let source_dir = tempdir().expect("source dir");
        let source = SqliteStore::open(source_dir.path().join("source.sqlite")).expect("source");
        let (source_item, source_event) = make_item("Source A", "01JTESTITEM000000000000030");
        source
            .append_event(&source_event, &source_item)
            .expect("source");
        let backup = source
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        let target_dir = tempdir().expect("target dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        let (target_item, target_event) = make_item("Target A", "01JTESTITEM000000000000030");
        target
            .append_event(&target_event, &target_item)
            .expect("target");
        std::fs::create_dir_all(target.backups_dir()).expect("backup dir");
        std::fs::copy(
            source.backups_dir().join(&backup.name),
            target.backups_dir().join(&backup.name),
        )
        .expect("copy");

        let skip = target
            .merge_backup(&backup.name, MergeConflict::Skip)
            .expect("skip");
        assert_eq!(skip.skipped, 1);
        assert_eq!(
            target
                .get_item(&target_item.id)
                .expect("get")
                .expect("exists")
                .title,
            "Target A"
        );

        let overwrite = target
            .merge_backup(&backup.name, MergeConflict::Overwrite)
            .expect("overwrite");
        assert_eq!(overwrite.updated, 1);
        assert_eq!(
            target
                .get_item(&target_item.id)
                .expect("get")
                .expect("exists")
                .title,
            "Source A"
        );
    }

    #[test]
    fn clear_data_empties_tables_but_keeps_backup_files() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("Clear", "01JTESTITEM000000000000012");
        store.append_event(&event, &item).expect("append");
        store
            .create_collection("reading", "2026-12-09T07:00:00Z")
            .expect("collection");
        let view = SavedView {
            id: "v1".to_owned(),
            name: "View".to_owned(),
            query: String::new(),
            lifecycle: None,
            tag: None,
            collection: None,
            sort: "updated".to_owned(),
            layout: None,
            columns: None,
            created_at: "2026-12-09T07:00:00Z".to_owned(),
            updated_at: "2026-12-09T07:00:00Z".to_owned(),
        };
        store.create_view(&view).expect("view");
        let backup = store
            .create_backup("2026-12-09T08:00:00Z", 10)
            .expect("backup");

        store.clear_data().expect("clear");
        assert_eq!(store.stats().expect("stats").items, 0);
        assert_eq!(store.list_views().expect("views").len(), 0);
        assert!(store.list_collections().expect("collections").is_empty());
        assert_eq!(store.list_backups().expect("backups").len(), 1);
        assert!(store.backups_dir().join(backup.name).is_file());
    }

    #[test]
    fn gc_removes_only_unreferenced_assets() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let kept = store
            .put_asset("kept.txt", "text/plain", b"kept", "2026-12-09T07:00:00Z")
            .expect("kept");
        let orphan = store
            .put_asset(
                "orphan.txt",
                "text/plain",
                b"orphan",
                "2026-12-09T07:00:00Z",
            )
            .expect("orphan");
        let (mut item, event) = make_item("GC", "01JTESTITEM000000000000011");
        item.body = format!("[kept](/api/assets/{})", kept.id);
        store.append_event(&event, &item).expect("append");

        let removed = store.gc_assets().expect("gc");
        assert_eq!(removed, 1);
        assert!(store.get_asset(&kept.id).expect("kept").is_some());
        assert!(store.get_asset(&orphan.id).expect("orphan").is_none());
    }

    #[test]
    fn saved_views_round_trip() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let view = SavedView {
            id: "v1".to_owned(),
            name: "Rust reading".to_owned(),
            query: "rust".to_owned(),
            lifecycle: Some(Lifecycle::Active),
            tag: Some("rust".to_owned()),
            collection: Some("reading".to_owned()),
            sort: "updated".to_owned(),
            layout: Some("board".to_owned()),
            columns: Some("active,archived".to_owned()),
            created_at: "2026-12-09T07:00:00Z".to_owned(),
            updated_at: "2026-12-09T07:00:00Z".to_owned(),
        };
        store.create_view(&view).expect("create");
        let views = store.list_views().expect("list");
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].lifecycle, Some(Lifecycle::Active));
        assert_eq!(views[0].tag.as_deref(), Some("rust"));
        assert_eq!(views[0].layout.as_deref(), Some("board"));
        assert_eq!(views[0].columns.as_deref(), Some("active,archived"));
        assert!(store.delete_view("v1").expect("delete"));
        assert!(store.list_views().expect("list").is_empty());
    }

    #[test]
    fn stores_and_deduplicates_assets() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let first = store
            .put_asset(
                "a.txt",
                "text/plain",
                b"hello asset",
                "2026-12-09T07:00:00Z",
            )
            .expect("first");
        let second = store
            .put_asset(
                "b.txt",
                "text/plain",
                b"hello asset",
                "2026-12-09T07:01:00Z",
            )
            .expect("second");
        assert_eq!(first.id, second.id);
        let (asset, bytes) = store.get_asset(&first.id).expect("get").expect("exists");
        assert_eq!(asset.name, "a.txt");
        assert_eq!(bytes, b"hello asset");
        assert_eq!(store.list_assets(10).expect("list").len(), 1);
        assert!(store.get_asset("missing").expect("missing").is_none());
    }

    #[test]
    fn blocks_round_trip_in_projection_and_snapshot() {
        use lh_blocks::{Block, BlockDocument, BlockKind};

        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("Blocks", "01JTESTITEM000000000000008");
        store.append_event(&event, &item).expect("append");
        let document = BlockDocument::new(vec![
            Block::new(BlockKind::Heading1, "Title").with_id("h1"),
            Block::new(BlockKind::Paragraph, "body").with_id("p1"),
        ]);
        let updated = append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Blocks".to_owned(),
                body: "ignored".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: Some(document),
                expected_version: 1,
            },
        );
        assert_eq!(updated.body, "# Title\n\nbody");
        let fetched = store.get_item(&item.id).expect("get").expect("exists");
        assert_eq!(fetched.blocks.blocks.len(), 2);
        assert_eq!(fetched.blocks.blocks[0].id, "h1");

        let snapshot = store
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("export");
        let target_dir = tempdir().expect("temp dir");
        let target = SqliteStore::open(target_dir.path().join("target.sqlite")).expect("target");
        target.import_snapshot(&snapshot).expect("import");
        let imported = target.get_item(&item.id).expect("get").expect("exists");
        assert_eq!(imported.blocks.blocks[0].id, "h1");
        assert_eq!(imported.body, "# Title\n\nbody");
    }

    #[test]
    fn metadata_projection_and_snapshot_round_trip() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("Metadata", "01JTESTITEM000000000000007");
        store.append_event(&event, &item).expect("append");
        let target = Item {
            id: "01JTARGET0000000000000000".to_owned(),
            title: "Target".to_owned(),
            body: String::new(),
            created_at: "2026-12-09T07:00:00Z".to_owned(),
            updated_at: "2026-12-09T07:00:00Z".to_owned(),
            version: 1,
            lifecycle: Lifecycle::Active,
            tags: Vec::new(),
            collections: Vec::new(),
            relations: Vec::new(),
            blocks: Default::default(),
        };
        store
            .append_event(
                &ItemEvent::Created {
                    item: target.clone(),
                },
                &target,
            )
            .expect("target");
        let updated = append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Metadata".to_owned(),
                body: "with tags".to_owned(),
                tags: Some(vec!["rust".to_owned(), "local-first".to_owned()]),
                collections: Some(vec!["reading".to_owned()]),
                relations: Some(vec![ItemRelation {
                    predicate: "references".to_owned(),
                    target_id: target.id,
                }]),
                blocks: None,
                expected_version: 1,
            },
        );
        let fetched = store.get_item(&updated.id).expect("get").expect("exists");
        assert_eq!(fetched.tags, vec!["rust", "local-first"]);
        assert_eq!(fetched.collections, vec!["reading"]);
        assert_eq!(fetched.relations.len(), 1);

        let snapshot = store
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("export");
        let target_dir = tempdir().expect("temp dir");
        let target_store =
            SqliteStore::open(target_dir.path().join("target.sqlite")).expect("open target");
        target_store.import_snapshot(&snapshot).expect("import");
        let imported = target_store
            .get_item(&updated.id)
            .expect("get")
            .expect("exists");
        assert_eq!(imported.tags, vec!["rust", "local-first"]);
        assert_eq!(imported.collections, vec!["reading"]);
    }

    #[test]
    fn export_and_restore_into_empty_vault() {
        let dir = tempdir().expect("temp dir");
        let source = SqliteStore::open(dir.path().join("source.sqlite")).expect("open source");
        let (item, event) = make_item("Portable", "01JTESTITEM000000000000002");
        source.append_event(&event, &item).expect("append");

        let snapshot = source
            .export_snapshot("2026-12-09T08:00:00Z")
            .expect("export");
        assert_eq!(snapshot.schema_version, SNAPSHOT_SCHEMA_VERSION);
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
        let restored = target
            .list_items(Some(Lifecycle::Active), 10)
            .expect("list");
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].lifecycle, Lifecycle::Active);

        let second = target.import_snapshot(&snapshot);
        assert!(matches!(second, Err(StoreError::NotEmpty)));
    }

    #[test]
    fn migrates_legacy_items_table_without_lifecycle() {
        let dir = tempdir().expect("temp dir");
        let path = dir.path().join("legacy.sqlite");
        let conn = Connection::open(&path).expect("legacy db");
        conn.execute_batch(
            "CREATE TABLE items (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                version INTEGER NOT NULL
            );
            INSERT INTO items VALUES ('legacy', 'Legacy', '', '2026-01-01', '2026-01-01', 1);",
        )
        .expect("legacy schema");
        drop(conn);

        let store = SqliteStore::open(&path).expect("migrate");
        let items = store.list_items(None, 10).expect("list");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].lifecycle, Lifecycle::Active);
    }

    #[test]
    fn rename_collection_updates_item_references() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("Reading item", "01JTESTITEM000000000000110");
        store.append_event(&event, &item).expect("append");
        append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: item.title.clone(),
                body: item.body.clone(),
                tags: None,
                collections: Some(vec!["reading".to_owned()]),
                relations: None,
                blocks: None,
                expected_version: item.version,
            },
        );
        let collection = store
            .list_collections()
            .expect("collections")
            .into_iter()
            .find(|value| value.name == "reading")
            .expect("reading");
        store
            .rename_collection(&collection.id, "reading-list", "2026-12-09T09:00:00Z")
            .expect("rename")
            .expect("collection");
        let items = store.list_items(None, 10).expect("list");
        assert!(
            items
                .iter()
                .any(|value| value.collections.iter().any(|name| name == "reading-list"))
        );
        assert!(
            items
                .iter()
                .all(|value| value.collections.iter().all(|name| name != "reading"))
        );
    }

    #[test]
    fn migrates_name_only_collections_to_ids() {
        let dir = tempdir().expect("temp dir");
        let path = dir.path().join("vault.sqlite");
        let store = SqliteStore::open(&path).expect("open");
        drop(store);
        let conn = Connection::open(&path).expect("raw open");
        conn.execute_batch(
            "DROP TABLE collections;
             CREATE TABLE collections (
               name TEXT PRIMARY KEY,
               created_at TEXT NOT NULL,
               updated_at TEXT NOT NULL
             );
             INSERT INTO collections (name, created_at, updated_at)
             VALUES ('legacy', '2026-12-09T07:00:00Z', '2026-12-09T07:00:00Z');",
        )
        .expect("legacy schema");
        drop(conn);

        let store = SqliteStore::open(&path).expect("reopen");
        let collections = store.list_collections().expect("list");
        assert_eq!(collections.len(), 1);
        assert_eq!(collections[0].name, "legacy");
        assert!(!collections[0].id.is_empty());
    }

    #[test]
    fn checkpoints_persist_and_event_hash_is_readable() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let (item, event) = make_item("Checkpoint", "01JTESTITEM000000000000006");
        store.append_event(&event, &item).expect("append");

        let head_hash = store
            .verify_audit()
            .expect("verify")
            .head_hash
            .expect("head");
        let checkpoint = AuditCheckpoint {
            schema_version: 1,
            checkpoint_id: "cp-1".to_owned(),
            created_at: "2026-12-09T08:00:00Z".to_owned(),
            head_seq: 1,
            head_hash: head_hash.clone(),
            event_count: 1,
            note: Some("external anchor".to_owned()),
            checkpoint_hash: "test-hash".to_owned(),
        };
        store.insert_checkpoint(&checkpoint).expect("insert");
        let checkpoints = store.list_checkpoints(10).expect("list");
        assert_eq!(checkpoints.len(), 1);
        assert_eq!(checkpoints[0].checkpoint_id, "cp-1");
        assert_eq!(
            store.event_hash_at(1).expect("hash").as_deref(),
            Some(head_hash.as_str())
        );
        assert!(store.event_hash_at(999).expect("missing").is_none());
    }

    #[test]
    fn verifies_empty_and_valid_audit_chains() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("vault.sqlite")).expect("open");
        let empty = store.verify_audit().expect("verify empty");
        assert!(empty.valid);
        assert_eq!(empty.checked, 0);
        assert!(empty.head_hash.is_none());

        let (item, event) = make_item("Audit", "01JTESTITEM000000000000004");
        store.append_event(&event, &item).expect("create");
        let updated = append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Audit v2".to_owned(),
                body: "two".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: 1,
            },
        );
        let _ = updated;

        let report = store.verify_audit().expect("verify");
        assert!(report.valid);
        assert_eq!(report.checked, 2);
        assert_eq!(report.head_seq, Some(2));
        assert_eq!(report.head_hash.as_deref().map(str::len), Some(64));
        assert!(report.errors.is_empty());
        assert!(!report.truncated);
    }

    #[test]
    fn detects_tampered_payload_or_hash_or_prev_link() {
        let dir = tempdir().expect("temp dir");
        let path = dir.path().join("vault.sqlite");
        let store = SqliteStore::open(&path).expect("open");
        let (item, event) = make_item("Tamper", "01JTESTITEM000000000000005");
        store.append_event(&event, &item).expect("create");
        append(
            &store,
            &item,
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Tamper v2".to_owned(),
                body: "two".to_owned(),
                tags: None,
                collections: None,
                relations: None,
                blocks: None,
                expected_version: 1,
            },
        );

        let conn = Connection::open(&path).expect("raw db");
        conn.execute(
            "UPDATE events SET payload_json = '{}' WHERE global_seq = 1",
            [],
        )
        .expect("tamper payload");
        drop(conn);
        let payload_report = store.verify_audit().expect("verify payload");
        assert!(!payload_report.valid);
        assert!(
            payload_report
                .errors
                .iter()
                .any(|issue| { issue.seq == 1 && issue.kind == AuditIssueKind::HashMismatch })
        );

        let conn = Connection::open(&path).expect("raw db");
        conn.execute(
            "UPDATE events SET prev_hash = 'tampered' WHERE global_seq = 2",
            [],
        )
        .expect("tamper prev");
        drop(conn);
        let prev_report = store.verify_audit().expect("verify prev");
        assert!(!prev_report.valid);
        assert!(
            prev_report
                .errors
                .iter()
                .any(|issue| { issue.seq == 2 && issue.kind == AuditIssueKind::PrevHashMismatch })
        );

        let conn = Connection::open(&path).expect("raw db");
        conn.execute(
            "UPDATE events SET hash = 'tampered' WHERE global_seq = 1",
            [],
        )
        .expect("tamper hash");
        drop(conn);
        let hash_report = store.verify_audit().expect("verify hash");
        assert!(!hash_report.valid);
        assert!(
            hash_report
                .errors
                .iter()
                .any(|issue| { issue.seq == 1 && issue.kind == AuditIssueKind::HashMismatch })
        );
    }

    #[test]
    fn imports_v1_snapshot_with_default_active_lifecycle() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("v1.sqlite")).expect("open");
        let snapshot: Snapshot = serde_json::from_value(serde_json::json!({
            "schema_version": 1,
            "exported_at": "2026-12-09T08:00:00Z",
            "items": [{
                "id": "legacy-1",
                "title": "Legacy P0 item",
                "body": "no lifecycle field",
                "created_at": "2026-12-09T07:00:00Z",
                "updated_at": "2026-12-09T07:00:00Z",
                "version": 1
            }],
            "events": []
        }))
        .expect("v1 snapshot");
        store.import_snapshot(&snapshot).expect("import v1");
        let items = store.list_items(Some(Lifecycle::Active), 10).expect("list");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].lifecycle, Lifecycle::Active);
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
            assets: vec![],
            bookmarks: Default::default(),
        };
        snapshot.schema_version = 99;
        let result = store.import_snapshot(&snapshot);
        assert!(matches!(result, Err(StoreError::InvalidSnapshot(_))));
    }

    #[test]
    fn bookmark_staging_is_idempotent_and_exported() {
        let dir = tempdir().expect("temp dir");
        let store = SqliteStore::open(dir.path().join("source.sqlite")).expect("open source");
        let source = store
            .ensure_import_source(
                "chrome-json",
                "Default",
                "Default",
                Some("Personal"),
                "2026-12-15T00:00:00Z",
            )
            .expect("source");
        let run = store
            .start_import_run(&source.id, 1, "2026-12-15T00:00:00Z")
            .expect("run");
        let entry = StagedBookmarkInput {
            external_id: "guid-1".to_owned(),
            root: "bookmark_bar".to_owned(),
            folder_path: vec!["Bookmarks bar".to_owned(), "Design".to_owned()],
            title: "A".to_owned(),
            url: "https://example.com/a".to_owned(),
            url_key: "https://example.com/a".to_owned(),
            domain: "example.com".to_owned(),
            date_added: Some("2026-12-15T00:00:00Z".to_owned()),
            date_last_used: None,
        };
        let first = store
            .import_bookmark_batch(
                &run.id,
                std::slice::from_ref(&entry),
                "2026-12-15T00:00:00Z",
            )
            .expect("first batch");
        assert_eq!(first.inserted, 1);
        assert_eq!(first.updated, 0);
        let mut changed = entry.clone();
        changed.title = "A changed".to_owned();
        let second = store
            .import_bookmark_batch(&run.id, &[changed], "2026-12-15T01:00:00Z")
            .expect("second batch");
        assert_eq!(second.inserted, 0);
        assert_eq!(second.updated, 1);
        let staged = store.list_staged_bookmarks(None, 10).expect("list");
        assert_eq!(staged.len(), 1);
        assert_eq!(staged[0].title, "A changed");
        let snapshot = store
            .export_snapshot("2026-12-15T02:00:00Z")
            .expect("export");
        assert_eq!(snapshot.bookmarks.sources.len(), 1);
        assert_eq!(snapshot.bookmarks.entries.len(), 1);
        let target = SqliteStore::open(dir.path().join("target.sqlite")).expect("open target");
        target.import_snapshot(&snapshot).expect("import snapshot");
        let restored = target.list_staged_bookmarks(None, 10).expect("restored");
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].title, "A changed");
    }
}
