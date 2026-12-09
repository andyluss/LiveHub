//! Ports (traits and DTOs) between the application and storage adapters.

#![forbid(unsafe_code)]

use lh_domain::{Item, ItemEvent, Lifecycle};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 2;

/// A raw event as stored in the append-only journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredEvent {
    pub global_seq: i64,
    pub event_id: String,
    pub stream_id: String,
    pub stream_seq: i64,
    pub event_type: String,
    pub payload_json: String,
    pub recorded_at: String,
    pub prev_hash: String,
    pub hash: String,
}

/// A user-facing audit row. It intentionally excludes the full payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub seq: i64,
    pub event_id: String,
    pub event_type: String,
    pub item_id: Option<String>,
    pub recorded_at: String,
    pub hash: String,
}

/// Portable, human-readable export. Restoring is only allowed into an empty
/// vault in P0 so that the exported journal hash chain stays intact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub exported_at: String,
    pub items: Vec<Item>,
    pub events: Vec<StoredEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub items: i64,
    pub events: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub items: usize,
    pub events: usize,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("storage backend error: {0}")]
    Backend(String),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("snapshot is invalid: {0}")]
    InvalidSnapshot(String),
    #[error("invalid event: {0}")]
    InvalidEvent(String),
    #[error("target vault is not empty; restore requires an empty vault")]
    NotEmpty,
}

/// Storage port. Implementations must make appending an event and updating the
/// item projection atomic.
pub trait ItemStore: Send + Sync {
    fn append_event(&self, event: &ItemEvent, item: &Item) -> Result<(), StoreError>;
    fn list_items(
        &self,
        lifecycle: Option<Lifecycle>,
        limit: usize,
    ) -> Result<Vec<Item>, StoreError>;
    fn search_items(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        limit: usize,
    ) -> Result<Vec<Item>, StoreError>;
    fn get_item(&self, id: &str) -> Result<Option<Item>, StoreError>;
    fn recent_events(&self, limit: usize) -> Result<Vec<AuditEvent>, StoreError>;
    fn stats(&self) -> Result<Stats, StoreError>;
    fn export_snapshot(&self, exported_at: &str) -> Result<Snapshot, StoreError>;
    fn import_snapshot(&self, snapshot: &Snapshot) -> Result<ImportReport, StoreError>;
}
