//! Ports (traits and DTOs) between the application and storage adapters.

#![forbid(unsafe_code)]

use lh_domain::{Item, ItemEvent, Lifecycle};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 6;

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
    #[serde(default)]
    pub hlc: String,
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
/// vault so that the exported journal hash chain stays intact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub exported_at: String,
    pub items: Vec<Item>,
    pub events: Vec<StoredEvent>,
    #[serde(default)]
    pub assets: Vec<SnapshotAsset>,
    #[serde(default)]
    pub bookmarks: SnapshotBookmarks,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotBookmarks {
    #[serde(default)]
    pub sources: Vec<ImportSource>,
    #[serde(default)]
    pub runs: Vec<ImportRun>,
    #[serde(default)]
    pub entries: Vec<StagedBookmark>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotAsset {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: usize,
    pub created_at: String,
    pub data_base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub items: i64,
    pub events: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backup {
    pub name: String,
    pub created_at: String,
    pub size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestoreChangeKind {
    New,
    Same,
    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreChange {
    pub id: String,
    pub title: String,
    pub current_title: Option<String>,
    pub kind: RestoreChangeKind,
    pub title_changed: bool,
    pub body_changed: bool,
    pub changed_fields: Vec<String>,
    pub current_body: Option<String>,
    pub backup_body: Option<String>,
    pub current_blocks: Option<String>,
    pub backup_blocks: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedItem {
    pub id: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreManifest {
    pub name: String,
    pub created_at: String,
    pub schema_version: u32,
    pub items: usize,
    pub events: usize,
    pub assets: usize,
    pub asset_bytes: u64,
    pub new_items: usize,
    pub existing_items: usize,
    pub new_titles: Vec<String>,
    pub existing_titles: Vec<String>,
    pub changes: Vec<RestoreChange>,
    pub removed_items: usize,
    pub removed_titles: Vec<String>,
    pub removed: Vec<RemovedItem>,
    pub plan_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPeer {
    pub id: String,
    pub name: String,
    pub url: String,
    pub token: String,
    pub since_seq: i64,
    #[serde(default)]
    pub remote_head: i64,
    pub enabled: bool,
    pub last_synced_at: Option<String>,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPack {
    pub device_id: String,
    pub from_seq: i64,
    pub to_seq: i64,
    pub items: Vec<Item>,
    pub events: Vec<StoredEvent>,
    #[serde(default)]
    pub vector_clock: std::collections::BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatus {
    pub device_id: String,
    pub items: i64,
    pub events: i64,
    pub head_seq: i64,
    pub head_hash: String,
    #[serde(default)]
    pub vector_clock: std::collections::BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventSyncPlan {
    pub backup_events: usize,
    pub current_events: usize,
    pub missing_events: usize,
    pub duplicate_events: usize,
    pub conflicting_events: usize,
    pub missing_items: usize,
    pub conflicting_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncApplyReport {
    pub applied_streams: usize,
    pub applied_events: usize,
    pub skipped_streams: usize,
    pub conflicted_streams: usize,
    pub resolved_conflicts: usize,
    pub skipped_events: usize,
    pub conflicts: Vec<SyncConflict>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncFieldSide {
    Ours,
    Theirs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFieldChoice {
    pub stream_id: String,
    pub field: String,
    pub side: SyncFieldSide,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncConflict {
    pub stream_id: String,
    pub title: String,
    pub fields: Vec<String>,
    pub current_title: Option<String>,
    pub backup_title: String,
    pub current_body: Option<String>,
    pub backup_body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncConflictPolicy {
    Skip,
    Theirs,
    Fields,
    Lww,
    FieldLww,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeReport {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MergeConflict {
    Skip,
    Overwrite,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostics {
    pub items: i64,
    pub events: i64,
    pub assets: i64,
    pub asset_bytes: u64,
    pub backups: i64,
    pub db_bytes: u64,
    pub vault_bytes: u64,
    pub index_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemVersion {
    pub version: u64,
    pub title: String,
    pub body: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    pub query: String,
    pub lifecycle: Option<Lifecycle>,
    pub tag: Option<String>,
    pub collection: Option<String>,
    pub sort: String,
    pub layout: Option<String>,
    pub columns: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backlink {
    pub source_id: String,
    pub source_title: String,
    pub predicate: String,
    pub target_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub items: usize,
    pub events: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditIssueKind {
    PrevHashMismatch,
    HashMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditCheckpoint {
    pub schema_version: u32,
    pub checkpoint_id: String,
    pub created_at: String,
    pub head_seq: i64,
    pub head_hash: String,
    pub event_count: usize,
    pub note: Option<String>,
    pub checkpoint_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointVerification {
    pub checkpoint_id: String,
    pub valid: bool,
    pub checkpoint_hash_valid: bool,
    pub chain_valid: bool,
    pub anchor_found: bool,
    pub current_head_seq: Option<i64>,
    pub current_head_hash: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditIssue {
    pub seq: i64,
    pub event_id: String,
    pub kind: AuditIssueKind,
    pub expected: String,
    pub actual: String,
}

/// Result of recomputing the local event hash chain. A valid chain proves
/// internal consistency, not authenticity: an attacker with write access could
/// rewrite the whole chain. Compare `head_hash` with an external checkpoint for
/// stronger tamper evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditVerification {
    pub checked: usize,
    pub valid: bool,
    pub head_seq: Option<i64>,
    pub head_hash: Option<String>,
    pub errors: Vec<AuditIssue>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextRange {
    /// 以 Unicode 标量（char）为单位的起始位置，便于前端按字符渲染。
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHighlight {
    pub field: String,
    pub snippet: String,
    pub ranges: Vec<TextRange>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub score: f32,
    pub highlights: Vec<SearchHighlight>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SearchCursor {
    pub generation: u64,
    pub score: f32,
    pub segment_ord: u32,
    pub doc_id: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
    pub has_more: bool,
    pub generation: u64,
    pub next_cursor: Option<SearchCursor>,
}

#[derive(Debug, Error)]
pub enum SearchError {
    #[error("search backend error: {0}")]
    Backend(String),
    #[error("search index is invalid: {0}")]
    InvalidIndex(String),
    #[error("invalid query: {0}")]
    InvalidQuery(String),
}

/// Derived full-text index. Implementations may be rebuilt from `ItemStore`
/// at any time; the event journal remains the source of truth.
pub trait SearchIndex: Send + Sync {
    fn index_item(&self, item: &Item) -> Result<(), SearchError>;
    fn index_items(&self, items: &[Item]) -> Result<(), SearchError> {
        for item in items {
            self.index_item(item)?;
        }
        Ok(())
    }
    fn remove_item(&self, id: &str) -> Result<(), SearchError>;
    fn rebuild(&self, items: &[Item]) -> Result<(), SearchError>;
    fn rebuild_with_progress(
        &self,
        items: &[Item],
        progress: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<(), SearchError> {
        let _ = progress;
        self.rebuild(items)
    }
    fn search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        offset: usize,
        limit: usize,
    ) -> Result<SearchPage, SearchError>;
    fn search_after(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        after: SearchCursor,
        limit: usize,
    ) -> Result<SearchPage, SearchError>;
    fn is_empty(&self) -> Result<bool, SearchError>;
    fn generation(&self) -> u64;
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportSource {
    pub id: String,
    pub kind: String,
    pub source_key: String,
    pub profile_label: String,
    pub profile_name: Option<String>,
    pub created_at: String,
    pub last_scanned_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRun {
    pub id: String,
    pub source_id: String,
    pub status: String,
    pub total: i64,
    pub processed: i64,
    pub inserted: i64,
    pub updated: i64,
    pub skipped: i64,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedBookmarkInput {
    pub external_id: String,
    pub root: String,
    pub folder_path: Vec<String>,
    pub title: String,
    pub url: String,
    pub url_key: String,
    pub domain: String,
    pub date_added: Option<String>,
    pub date_last_used: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedBookmark {
    pub id: String,
    pub source_id: String,
    pub external_id: String,
    pub root: String,
    pub folder_path: Vec<String>,
    pub title: String,
    pub url_raw: String,
    pub url_key: String,
    #[serde(default)]
    pub domain: String,
    pub date_added: Option<String>,
    pub date_last_used: Option<String>,
    pub status: String,
    pub target_tags: Vec<String>,
    pub target_collections: Vec<String>,
    pub item_id: Option<String>,
    pub imported_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportBatchReport {
    pub inserted: usize,
    pub updated: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkFilter {
    pub source_id: Option<String>,
    pub folder_path: Vec<String>,
    pub domain: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub duplicate_only: bool,
    pub query: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkFacet {
    pub value: String,
    pub label: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkFacets {
    #[serde(default)]
    pub profiles: Vec<BookmarkFacet>,
    #[serde(default)]
    pub folders: Vec<BookmarkFacet>,
    #[serde(default)]
    pub domains: Vec<BookmarkFacet>,
    #[serde(default)]
    pub statuses: Vec<BookmarkFacet>,
    #[serde(default)]
    pub duplicate_groups: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkListResult {
    pub bookmarks: Vec<StagedBookmark>,
    pub total: i64,
}

pub trait BookmarkStore: Send + Sync {
    fn ensure_import_source(
        &self,
        kind: &str,
        source_key: &str,
        profile_label: &str,
        profile_name: Option<&str>,
        now: &str,
    ) -> Result<ImportSource, StoreError>;
    fn start_import_run(
        &self,
        source_id: &str,
        total: usize,
        now: &str,
    ) -> Result<ImportRun, StoreError>;
    fn import_bookmark_batch(
        &self,
        run_id: &str,
        entries: &[StagedBookmarkInput],
        now: &str,
    ) -> Result<ImportBatchReport, StoreError>;
    fn finish_import_run(
        &self,
        run_id: &str,
        status: &str,
        error: Option<&str>,
        now: &str,
    ) -> Result<ImportRun, StoreError>;
    fn list_import_runs(&self, limit: usize) -> Result<Vec<ImportRun>, StoreError>;
    fn list_staged_bookmarks(
        &self,
        source_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<StagedBookmark>, StoreError>;
    fn query_staged_bookmarks(
        &self,
        filter: &BookmarkFilter,
    ) -> Result<BookmarkListResult, StoreError>;
    fn bookmark_facets(&self) -> Result<BookmarkFacets, StoreError>;
    fn update_staged_bookmarks(
        &self,
        ids: &[String],
        status: Option<&str>,
        target_tags: Option<Vec<String>>,
        target_collections: Option<Vec<String>>,
        now: &str,
    ) -> Result<usize, StoreError>;
    fn get_staged_bookmark(&self, id: &str) -> Result<Option<StagedBookmark>, StoreError>;
    fn mark_bookmark_promoted(
        &self,
        id: &str,
        item_id: &str,
        now: &str,
    ) -> Result<Option<StagedBookmark>, StoreError>;
    fn bookmark_for_item(&self, item_id: &str) -> Result<Option<StagedBookmark>, StoreError>;
}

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
    fn verify_audit(&self) -> Result<AuditVerification, StoreError>;
    fn event_hash_at(&self, seq: i64) -> Result<Option<String>, StoreError>;
    fn create_collection(&self, name: &str, now: &str) -> Result<Collection, StoreError>;
    fn list_collections(&self) -> Result<Vec<Collection>, StoreError>;
    fn collection_by_id(&self, id: &str) -> Result<Option<Collection>, StoreError>;
    fn rename_collection(
        &self,
        id: &str,
        name: &str,
        now: &str,
    ) -> Result<Option<Collection>, StoreError>;
    fn delete_collection(&self, id: &str) -> Result<bool, StoreError>;
    fn ensure_collections(&self, names: &[String], now: &str) -> Result<(), StoreError>;
    fn backlinks(&self, item_id: &str) -> Result<Vec<Backlink>, StoreError>;
    fn put_asset(
        &self,
        name: &str,
        mime: &str,
        bytes: &[u8],
        now: &str,
    ) -> Result<Asset, StoreError>;
    fn get_asset(&self, id: &str) -> Result<Option<(Asset, Vec<u8>)>, StoreError>;
    fn thumbnail(&self, id: &str) -> Result<Option<Vec<u8>>, StoreError>;
    fn list_assets(&self, limit: usize) -> Result<Vec<Asset>, StoreError>;
    fn gc_assets(&self) -> Result<usize, StoreError>;
    fn create_view(&self, view: &SavedView) -> Result<(), StoreError>;
    fn list_views(&self) -> Result<Vec<SavedView>, StoreError>;
    fn item_history(&self, id: &str) -> Result<Vec<ItemVersion>, StoreError>;
    fn item_at_version(&self, id: &str, version: u64) -> Result<Option<Item>, StoreError>;
    fn create_backup(&self, now: &str, keep: usize) -> Result<Backup, StoreError>;
    fn list_backups(&self) -> Result<Vec<Backup>, StoreError>;
    fn restore_backup(&self, name: &str) -> Result<ImportReport, StoreError>;
    fn merge_backup(&self, name: &str, conflict: MergeConflict) -> Result<MergeReport, StoreError>;
    fn inspect_backup(&self, name: &str) -> Result<RestoreManifest, StoreError>;
    fn sync_plan(&self, name: &str) -> Result<EventSyncPlan, StoreError>;
    fn sync_status(&self) -> Result<SyncStatus, StoreError>;
    fn sync_pack(&self, since: i64) -> Result<SyncPack, StoreError>;
    fn list_sync_peers(&self) -> Result<Vec<SyncPeer>, StoreError>;
    fn get_sync_peer(&self, id: &str) -> Result<Option<SyncPeer>, StoreError>;
    fn collection_ids(&self, item_id: &str) -> Result<Vec<String>, StoreError>;
    fn save_sync_peer(&self, peer: &SyncPeer) -> Result<(), StoreError>;
    fn delete_sync_peer(&self, id: &str) -> Result<bool, StoreError>;
    fn update_sync_peer_progress(
        &self,
        id: &str,
        since_seq: i64,
        synced_at: &str,
        error: Option<&str>,
    ) -> Result<(), StoreError>;
    fn update_sync_peer_remote_head(&self, id: &str, remote_head: i64) -> Result<(), StoreError>;
    fn sync_apply(
        &self,
        name: &str,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, StoreError>;
    fn sync_apply_snapshot(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, StoreError>;
    fn sync_apply_snapshot_choices(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
        choices: &[SyncFieldChoice],
    ) -> Result<SyncApplyReport, StoreError>;
    fn clear_data(&self) -> Result<(), StoreError>;
    fn diagnostics(&self) -> Result<Diagnostics, StoreError>;
    fn update_view(&self, view: &SavedView) -> Result<bool, StoreError>;
    fn delete_view(&self, id: &str) -> Result<bool, StoreError>;
    fn insert_checkpoint(&self, checkpoint: &AuditCheckpoint) -> Result<(), StoreError>;
    fn list_checkpoints(&self, limit: usize) -> Result<Vec<AuditCheckpoint>, StoreError>;
    fn export_snapshot(&self, exported_at: &str) -> Result<Snapshot, StoreError>;
    fn import_snapshot(&self, snapshot: &Snapshot) -> Result<ImportReport, StoreError>;
}
