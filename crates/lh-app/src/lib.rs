//! Application services: orchestration, transactions, and time/ID injection.
//!
//! The domain stays pure; this layer is allowed to read the clock and call
//! storage ports.

#![forbid(unsafe_code)]

use lh_blocks::BlockDocument;
use lh_domain::{
    CommandContext, Decision, DomainError, Item, ItemCommand, ItemRelation, Lifecycle, decide,
    evolve,
};
use lh_ports::{
    Asset, AuditCheckpoint, AuditEvent, AuditVerification, Backlink, Backup,
    CheckpointVerification, Collection, Diagnostics, EventSyncPlan, ImportReport, ItemStore,
    ItemVersion, MergeConflict, RestoreManifest, SavedView, SearchCursor, SearchError,
    SearchHighlight, SearchIndex, SearchPage as PortSearchPage, Snapshot, Stats, StoreError,
    SyncApplyReport, SyncConflictPolicy, SyncFieldChoice, SyncPack, SyncPeer, SyncStatus,
};
use serde::Serialize;
use std::sync::Arc;
use thiserror::Error;

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 200;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Search(#[from] SearchError),
    #[error("item not found: {0}")]
    NotFound(String),
    #[error("query must not be empty")]
    EmptyQuery,
    #[error("invalid collection name")]
    InvalidCollection,
    #[error("collection already exists: {0}")]
    CollectionExists(String),
    #[error("invalid asset")]
    InvalidAsset,
    #[error("invalid saved view")]
    InvalidView,
    #[error("restore preview is stale")]
    StaleManifest,
    #[error("bundle encryption failed")]
    EncryptionFailed,
    #[error("item has no previous version")]
    NoHistory,
    #[error("domain decision produced no events")]
    EmptyDecision,
    #[error("invalid search cursor")]
    InvalidCursor,
    #[error("search index changed; cursor is stale")]
    StaleCursor,
}

#[derive(Debug, Clone, Default)]
pub struct MetadataUpdate {
    pub tags: Option<Vec<String>>,
    pub collections: Option<Vec<String>>,
    pub relations: Option<Vec<ItemRelation>>,
    pub blocks: Option<BlockDocument>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreBackupReport {
    pub items: usize,
    pub events: usize,
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub pre_backup: Option<String>,
    pub replaced: bool,
    pub merged: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchPageItem {
    pub item: Item,
    pub score: f32,
    pub highlights: Vec<SearchHighlight>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FacetCount {
    pub value: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Facets {
    pub lifecycle: Vec<FacetCount>,
    pub tags: Vec<FacetCount>,
    pub collections: Vec<FacetCount>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchRebuildReport {
    pub items: usize,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchPageResult {
    pub items: Vec<SearchPageItem>,
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
    pub has_more: bool,
    pub next_cursor: Option<String>,
}

#[derive(Clone)]
pub struct ItemService<S: ItemStore> {
    store: Arc<S>,
    search: Option<Arc<dyn SearchIndex>>,
    rebuild: Arc<std::sync::Mutex<RebuildState>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RebuildStatus {
    pub running: bool,
    pub total: usize,
    pub done: usize,
    pub progress: u8,
    pub error: Option<String>,
}

#[derive(Debug, Default)]
struct RebuildState {
    running: bool,
    total: usize,
    done: usize,
    error: Option<String>,
    cancel: bool,
}

impl<S: ItemStore + 'static> ItemService<S> {
    pub fn new(store: S) -> Self {
        Self {
            store: Arc::new(store),
            search: None,
            rebuild: Arc::new(std::sync::Mutex::new(RebuildState::default())),
        }
    }

    pub fn with_search(store: S, search: Arc<dyn SearchIndex>) -> Self {
        Self {
            store: Arc::new(store),
            search: Some(search),
            rebuild: Arc::new(std::sync::Mutex::new(RebuildState::default())),
        }
    }

    pub fn create(&self, title: String, body: String) -> Result<Item, AppError> {
        self.create_with_blocks(title, body, None)
    }

    pub fn import_items(&self, items: Vec<(String, String)>) -> Result<usize, AppError> {
        let count = items.len();
        let mut created = Vec::with_capacity(count);
        for (title, body) in items {
            let ctx = CommandContext {
                id: ulid::Ulid::new().to_string(),
                now: now_rfc3339(),
            };
            let decision = decide(
                None,
                ItemCommand::Create {
                    title,
                    body,
                    blocks: None,
                },
                &ctx,
            )?;
            let event = decision
                .events
                .into_iter()
                .next()
                .ok_or(AppError::EmptyDecision)?;
            let item = evolve(None, &event).ok_or(AppError::EmptyDecision)?;
            self.store.append_event(&event, &item)?;
            created.push(item);
        }
        if let Some(search) = &self.search {
            search.index_items(&created)?;
        }
        Ok(count)
    }

    pub fn create_with_blocks(
        &self,
        title: String,
        body: String,
        blocks: Option<BlockDocument>,
    ) -> Result<Item, AppError> {
        let ctx = CommandContext {
            id: ulid::Ulid::new().to_string(),
            now: now_rfc3339(),
        };
        let decision = decide(
            None,
            ItemCommand::Create {
                title,
                body,
                blocks,
            },
            &ctx,
        )?;
        self.persist(None, decision)
    }

    pub fn update(
        &self,
        id: &str,
        title: String,
        body: String,
        expected_version: u64,
    ) -> Result<Item, AppError> {
        self.update_with_metadata(id, title, body, MetadataUpdate::default(), expected_version)
    }

    pub fn update_with_metadata(
        &self,
        id: &str,
        title: String,
        body: String,
        metadata: MetadataUpdate,
        expected_version: u64,
    ) -> Result<Item, AppError> {
        if let Some(relations) = &metadata.relations {
            for relation in relations {
                if self.store.get_item(&relation.target_id)?.is_none() {
                    return Err(AppError::NotFound(relation.target_id.clone()));
                }
            }
        }
        if let Some(collections) = &metadata.collections {
            self.store.ensure_collections(collections, &now_rfc3339())?;
        }

        let current = self.get(id)?;
        let ctx = context_for(id);
        let decision = decide(
            Some(&current),
            ItemCommand::Update {
                id: id.to_owned(),
                title,
                body,
                tags: metadata.tags,
                collections: metadata.collections,
                relations: metadata.relations,
                blocks: metadata.blocks,
                expected_version,
            },
            &ctx,
        )?;
        self.persist(Some(&current), decision)
    }

    pub fn archive(&self, id: &str, expected_version: u64) -> Result<Item, AppError> {
        let current = self.get(id)?;
        let ctx = context_for(id);
        let decision = decide(
            Some(&current),
            ItemCommand::Archive {
                id: id.to_owned(),
                expected_version,
            },
            &ctx,
        )?;
        self.persist(Some(&current), decision)
    }

    pub fn trash(&self, id: &str, expected_version: u64) -> Result<Item, AppError> {
        let current = self.get(id)?;
        let ctx = context_for(id);
        let decision = decide(
            Some(&current),
            ItemCommand::Trash {
                id: id.to_owned(),
                expected_version,
            },
            &ctx,
        )?;
        self.persist(Some(&current), decision)
    }

    pub fn restore(&self, id: &str, expected_version: u64) -> Result<Item, AppError> {
        let current = self.get(id)?;
        let ctx = context_for(id);
        let decision = decide(
            Some(&current),
            ItemCommand::Restore {
                id: id.to_owned(),
                expected_version,
            },
            &ctx,
        )?;
        self.persist(Some(&current), decision)
    }

    pub fn create_collection(&self, name: &str) -> Result<Collection, AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 {
            return Err(AppError::InvalidCollection);
        }
        if self
            .store
            .list_collections()?
            .iter()
            .any(|existing| existing.name == name)
        {
            return Err(AppError::CollectionExists(name.to_owned()));
        }
        Ok(self.store.create_collection(name, &now_rfc3339())?)
    }

    pub fn list_collections(&self) -> Result<Vec<Collection>, AppError> {
        Ok(self.store.list_collections()?)
    }

    pub fn rename_collection(&self, id: &str, name: &str) -> Result<Collection, AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 {
            return Err(AppError::InvalidCollection);
        }
        let collection = self
            .store
            .collection_by_id(id)?
            .ok_or_else(|| AppError::NotFound(id.to_owned()))?;
        if collection.name == name {
            return Ok(collection);
        }
        if self
            .store
            .list_collections()?
            .iter()
            .any(|existing| existing.name == name && existing.id != id)
        {
            return Err(AppError::CollectionExists(name.to_owned()));
        }

        self.replace_collection_name(&collection.name, name)?;
        self.store
            .rename_collection(id, name, &now_rfc3339())?
            .ok_or(AppError::InvalidCollection)
    }

    pub fn delete_collection(&self, id: &str) -> Result<(), AppError> {
        let collection = self
            .store
            .collection_by_id(id)?
            .ok_or_else(|| AppError::NotFound(id.to_owned()))?;
        self.replace_collection_name(&collection.name, "")?;
        if !self.store.delete_collection(id)? {
            return Err(AppError::NotFound(id.to_owned()));
        }
        Ok(())
    }

    fn replace_collection_name(&self, old: &str, new: &str) -> Result<(), AppError> {
        let items = self.store.list_items(None, 1_000_000)?;
        for item in items {
            if !item.collections.iter().any(|name| name == old) {
                continue;
            }
            let collections: Vec<String> = item
                .collections
                .iter()
                .map(|name| {
                    if name == old {
                        new.to_owned()
                    } else {
                        name.clone()
                    }
                })
                .filter(|name| !name.is_empty())
                .collect();
            let current = self.get(&item.id)?;
            let decision = decide(
                Some(&current),
                ItemCommand::Update {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    body: item.body.clone(),
                    tags: None,
                    collections: Some(collections),
                    relations: None,
                    blocks: None,
                    expected_version: item.version,
                },
                &context_for(&item.id),
            )?;
            self.persist(Some(&current), decision)?;
        }
        Ok(())
    }

    pub fn backlinks(&self, item_id: &str) -> Result<Vec<Backlink>, AppError> {
        Ok(self.store.backlinks(item_id)?)
    }

    pub fn upload_asset(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<Asset, AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 255 || bytes.is_empty() {
            return Err(AppError::InvalidAsset);
        }
        if bytes.len() > 10 * 1024 * 1024 {
            return Err(AppError::InvalidAsset);
        }
        let mime = if mime.trim().is_empty() {
            "application/octet-stream"
        } else {
            mime.trim()
        };
        Ok(self.store.put_asset(name, mime, bytes, &now_rfc3339())?)
    }

    pub fn get_asset(&self, id: &str) -> Result<(Asset, Vec<u8>), AppError> {
        self.store
            .get_asset(id)?
            .ok_or_else(|| AppError::NotFound(id.to_owned()))
    }

    pub fn asset_thumbnail(&self, id: &str) -> Result<Option<Vec<u8>>, AppError> {
        Ok(self.store.thumbnail(id)?)
    }

    pub fn list_assets(&self, limit: Option<usize>) -> Result<Vec<Asset>, AppError> {
        Ok(self.store.list_assets(clamp_limit(limit))?)
    }

    pub fn gc_assets(&self) -> Result<usize, AppError> {
        Ok(self.store.gc_assets()?)
    }

    pub fn list(
        &self,
        lifecycle: Option<Lifecycle>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        Ok(self.store.list_items(lifecycle, clamp_limit(limit))?)
    }

    pub fn list_filtered(
        &self,
        lifecycle: Option<Lifecycle>,
        tag: Option<&str>,
        collection: Option<&str>,
        sort: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        let sort = sort.unwrap_or("updated");
        if !matches!(sort, "updated" | "created" | "title" | "relevance") {
            return Err(AppError::InvalidView);
        }
        let mut items = self.store.list_items(None, 1_000_000)?;
        items.retain(|item| {
            lifecycle.is_none_or(|expected| item.lifecycle == expected)
                && tag.is_none_or(|tag| item.tags.iter().any(|value| value == tag))
                && collection.is_none_or(|collection| {
                    item.collections.iter().any(|value| value == collection)
                })
        });
        match sort {
            "created" => items.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
            "title" => items.sort_by(|a, b| a.title.cmp(&b.title)),
            _ => items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
        }
        items.truncate(clamp_limit(limit));
        Ok(items)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn collection_ids(&self, item_id: &str) -> Result<Vec<String>, AppError> {
        Ok(self.store.collection_ids(item_id)?)
    }

    pub fn list_filtered_by_collection_id(
        &self,
        lifecycle: Option<Lifecycle>,
        tag: Option<&str>,
        collection_id: Option<&str>,
        sort: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        let collection_name = match collection_id {
            Some(id) => self
                .store
                .collection_by_id(id)?
                .map(|collection| collection.name),
            None => None,
        };
        self.list_filtered(lifecycle, tag, collection_name.as_deref(), sort, limit)
    }

    pub fn history(&self, id: &str) -> Result<Vec<ItemVersion>, AppError> {
        Ok(self.store.item_history(id)?)
    }

    pub fn undo(&self, id: &str) -> Result<Item, AppError> {
        let current = self.get(id)?;
        let versions = self.store.item_history(id)?;
        let previous_version = versions
            .iter()
            .filter(|version| version.version < current.version)
            .map(|version| version.version)
            .max()
            .ok_or(AppError::NoHistory)?;
        self.restore_version(id, previous_version)
    }

    pub fn restore_version(&self, id: &str, version: u64) -> Result<Item, AppError> {
        let current = self.get(id)?;
        if version == current.version {
            return Ok(current);
        }
        let previous = self
            .store
            .item_at_version(id, version)?
            .ok_or(AppError::NoHistory)?;
        let metadata = MetadataUpdate {
            tags: Some(previous.tags.clone()),
            collections: Some(previous.collections.clone()),
            relations: Some(previous.relations.clone()),
            blocks: (!previous.blocks.blocks.is_empty()).then(|| previous.blocks.clone()),
        };
        self.update_with_metadata(id, previous.title, previous.body, metadata, current.version)
    }

    pub fn facets(&self, lifecycle: Option<Lifecycle>) -> Result<Facets, AppError> {
        let items = self.store.list_items(None, 1_000_000)?;
        let filtered: Vec<&Item> = items
            .iter()
            .filter(|item| lifecycle.is_none_or(|expected| item.lifecycle == expected))
            .collect();
        // Lifecycle facets are navigation counts and must describe the whole
        // vault, not only the currently selected lifecycle. Otherwise selecting
        // "active" makes archived/trashed show zero.
        let lifecycle_counts = [Lifecycle::Active, Lifecycle::Archived, Lifecycle::Trashed]
            .into_iter()
            .map(|value| FacetCount {
                value: value.as_str().to_owned(),
                count: items.iter().filter(|item| item.lifecycle == value).count(),
            })
            .collect();
        let mut tags: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut collections: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for item in &filtered {
            for tag in &item.tags {
                *tags.entry(tag.clone()).or_default() += 1;
            }
            for collection in &item.collections {
                *collections.entry(collection.clone()).or_default() += 1;
            }
        }
        let mut tags: Vec<FacetCount> = tags
            .into_iter()
            .map(|(value, count)| FacetCount { value, count })
            .collect();
        tags.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
        let mut collections: Vec<FacetCount> = collections
            .into_iter()
            .map(|(value, count)| FacetCount { value, count })
            .collect();
        collections.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
        Ok(Facets {
            lifecycle: lifecycle_counts,
            tags,
            collections,
        })
    }

    pub fn list_views(&self) -> Result<Vec<SavedView>, AppError> {
        Ok(self.store.list_views()?)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_view(
        &self,
        name: &str,
        query: &str,
        lifecycle: Option<Lifecycle>,
        tag: Option<String>,
        collection: Option<String>,
        sort: &str,
        layout: Option<&str>,
        columns: Option<&str>,
    ) -> Result<SavedView, AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(AppError::InvalidView);
        }
        if !matches!(sort, "updated" | "created" | "title" | "relevance") {
            return Err(AppError::InvalidView);
        }
        let now = now_rfc3339();
        let view = SavedView {
            id: ulid::Ulid::new().to_string(),
            name: name.to_owned(),
            query: query.trim().to_owned(),
            lifecycle,
            tag,
            collection,
            sort: sort.to_owned(),
            layout: layout.map(str::to_owned),
            columns: columns.map(str::to_owned),
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.create_view(&view)?;
        Ok(view)
    }

    pub fn delete_view(&self, id: &str) -> Result<(), AppError> {
        if !self.store.delete_view(id)? {
            return Err(AppError::NotFound(id.to_owned()));
        }
        Ok(())
    }

    pub fn search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        let page = self.search_page(query, lifecycle, 0, limit)?;
        Ok(page.items.into_iter().map(|entry| entry.item).collect())
    }

    fn resolve_collection_id_query(&self, query: &str) -> String {
        query
            .split_whitespace()
            .map(|token| {
                let Some(id) = token.strip_prefix("collection_id:") else {
                    return token.to_owned();
                };
                match self.store.collection_by_id(id) {
                    Ok(Some(collection)) => format!("collection:{}", collection.name),
                    _ => token.to_owned(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn search_page(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        offset: usize,
        limit: Option<usize>,
    ) -> Result<SearchPageResult, AppError> {
        let query = self.resolve_collection_id_query(query);
        let query = query.trim();
        if query.is_empty() {
            return Err(AppError::EmptyQuery);
        }
        let limit = clamp_limit(limit);

        if let Some(search) = &self.search {
            let page = search.search(query, lifecycle, offset, limit)?;
            return self.hydrate_page(page);
        }

        let items = self.store.search_items(query, lifecycle, limit)?;
        let total = items.len();
        Ok(SearchPageResult {
            items: items
                .into_iter()
                .map(|item| SearchPageItem {
                    item,
                    score: 0.0,
                    highlights: Vec::new(),
                })
                .collect(),
            total,
            offset: 0,
            limit,
            has_more: false,
            next_cursor: None,
        })
    }

    pub fn search_page_sorted(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        offset: usize,
        limit: Option<usize>,
        sort: &str,
    ) -> Result<SearchPageResult, AppError> {
        if sort == "relevance" || sort.is_empty() {
            return self.search_page(query, lifecycle, offset, limit);
        }
        if !matches!(sort, "updated" | "created" | "title") {
            return Err(AppError::InvalidView);
        }
        let query = self.resolve_collection_id_query(query);
        let query = query.trim();
        if query.is_empty() {
            return Err(AppError::EmptyQuery);
        }
        let limit = clamp_limit(limit);
        let fetch_limit = limit.saturating_mul(20).clamp(200, 2_000);
        let mut page = if let Some(search) = &self.search {
            let hits = search.search(query, lifecycle, 0, fetch_limit)?;
            self.hydrate_page(hits)?
        } else {
            let items = self.store.search_items(query, lifecycle, fetch_limit)?;
            SearchPageResult {
                items: items
                    .into_iter()
                    .map(|item| SearchPageItem {
                        item,
                        score: 0.0,
                        highlights: Vec::new(),
                    })
                    .collect(),
                total: 0,
                offset: 0,
                limit: fetch_limit,
                has_more: false,
                next_cursor: None,
            }
        };
        page.total = page.total.max(page.items.len());
        match sort {
            "created" => page
                .items
                .sort_by(|a, b| b.item.created_at.cmp(&a.item.created_at)),
            "title" => page.items.sort_by(|a, b| a.item.title.cmp(&b.item.title)),
            _ => page
                .items
                .sort_by(|a, b| b.item.updated_at.cmp(&a.item.updated_at)),
        }
        let total = page.total;
        page.items = page.items.into_iter().skip(offset).take(limit).collect();
        page.offset = offset;
        page.limit = limit;
        page.has_more = offset + page.items.len() < total;
        page.next_cursor = None;
        Ok(page)
    }

    pub fn search_page_cursor(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        cursor: &str,
        limit: Option<usize>,
    ) -> Result<SearchPageResult, AppError> {
        let query = self.resolve_collection_id_query(query);
        let decoded = decode_cursor(cursor).ok_or(AppError::InvalidCursor)?;
        let Some(search) = &self.search else {
            return Err(AppError::StaleCursor);
        };
        match decoded {
            DecodedCursor::Keyset(cursor) => {
                if search.generation() != cursor.generation {
                    return Err(AppError::StaleCursor);
                }
                let page = search.search_after(&query, lifecycle, cursor, clamp_limit(limit))?;
                self.hydrate_page(page)
            }
            DecodedCursor::LegacyOffset { generation, offset } => {
                if search.generation() != generation {
                    return Err(AppError::StaleCursor);
                }
                self.search_page(&query, lifecycle, offset, limit)
            }
        }
    }

    fn hydrate_page(&self, page: PortSearchPage) -> Result<SearchPageResult, AppError> {
        let mut items = Vec::with_capacity(page.hits.len());
        for hit in page.hits {
            if let Some(item) = self.store.get_item(&hit.id)? {
                items.push(SearchPageItem {
                    item,
                    score: hit.score,
                    highlights: hit.highlights,
                });
            }
        }
        Ok(SearchPageResult {
            items,
            total: page.total,
            offset: page.offset,
            limit: page.limit,
            has_more: page.has_more,
            next_cursor: page.next_cursor.map(encode_cursor),
        })
    }

    pub fn get(&self, id: &str) -> Result<Item, AppError> {
        self.store
            .get_item(id)?
            .ok_or_else(|| AppError::NotFound(id.to_owned()))
    }

    pub fn recent_events(&self, limit: Option<usize>) -> Result<Vec<AuditEvent>, AppError> {
        Ok(self.store.recent_events(clamp_limit(limit))?)
    }

    pub fn stats(&self) -> Result<Stats, AppError> {
        Ok(self.store.stats()?)
    }

    pub fn verify_audit(&self) -> Result<AuditVerification, AppError> {
        Ok(self.store.verify_audit()?)
    }

    pub fn create_checkpoint(&self, note: Option<String>) -> Result<AuditCheckpoint, AppError> {
        let report = self.store.verify_audit()?;
        let (head_seq, head_hash) = if report.checked == 0 {
            (0, "genesis".to_owned())
        } else {
            (
                report.head_seq.unwrap_or(0),
                report.head_hash.unwrap_or_else(|| "genesis".to_owned()),
            )
        };
        let mut checkpoint = AuditCheckpoint {
            schema_version: 1,
            checkpoint_id: ulid::Ulid::new().to_string(),
            created_at: now_rfc3339(),
            head_seq,
            head_hash,
            event_count: report.checked,
            note,
            checkpoint_hash: String::new(),
        };
        checkpoint.checkpoint_hash = checkpoint_hash(&checkpoint);
        self.store.insert_checkpoint(&checkpoint)?;
        Ok(checkpoint)
    }

    pub fn list_checkpoints(&self, limit: Option<usize>) -> Result<Vec<AuditCheckpoint>, AppError> {
        Ok(self.store.list_checkpoints(clamp_limit(limit))?)
    }

    pub fn verify_checkpoint(
        &self,
        checkpoint: &AuditCheckpoint,
    ) -> Result<CheckpointVerification, AppError> {
        let hash_valid = checkpoint_hash(checkpoint) == checkpoint.checkpoint_hash;
        let schema_valid = checkpoint.schema_version == 1;
        let chain = self.store.verify_audit()?;
        let anchor_found = if checkpoint.head_seq == 0 {
            checkpoint.head_hash == "genesis"
        } else {
            self.store.event_hash_at(checkpoint.head_seq)?.as_deref()
                == Some(checkpoint.head_hash.as_str())
        };
        let valid = hash_valid && schema_valid && chain.valid && anchor_found;
        let message = if valid {
            "checkpoint is valid and still anchored in the event chain".to_owned()
        } else if !hash_valid {
            "checkpoint hash does not match its contents".to_owned()
        } else if !schema_valid {
            "unsupported checkpoint schema version".to_owned()
        } else if !chain.valid {
            "event chain verification failed".to_owned()
        } else if !anchor_found {
            "checkpoint head is no longer present in the event chain".to_owned()
        } else {
            "checkpoint verification failed".to_owned()
        };
        Ok(CheckpointVerification {
            checkpoint_id: checkpoint.checkpoint_id.clone(),
            valid,
            checkpoint_hash_valid: hash_valid,
            chain_valid: chain.valid,
            anchor_found,
            current_head_seq: chain.head_seq,
            current_head_hash: chain.head_hash,
            message,
        })
    }

    pub fn create_backup(&self, keep: Option<usize>) -> Result<Backup, AppError> {
        Ok(self
            .store
            .create_backup(&now_rfc3339(), keep.unwrap_or(10))?)
    }

    pub fn list_backups(&self) -> Result<Vec<Backup>, AppError> {
        Ok(self.store.list_backups()?)
    }

    pub fn inspect_backup(&self, name: &str) -> Result<RestoreManifest, AppError> {
        Ok(self.store.inspect_backup(name)?)
    }

    pub fn list_sync_peers(&self) -> Result<Vec<SyncPeer>, AppError> {
        Ok(self.store.list_sync_peers()?)
    }

    pub fn get_sync_peer(&self, id: &str) -> Result<Option<SyncPeer>, AppError> {
        Ok(self.store.get_sync_peer(id)?)
    }

    pub fn save_sync_peer(&self, peer: &SyncPeer) -> Result<(), AppError> {
        self.store.save_sync_peer(peer)?;
        Ok(())
    }

    pub fn delete_sync_peer(&self, id: &str) -> Result<(), AppError> {
        if !self.store.delete_sync_peer(id)? {
            return Err(AppError::NotFound(id.to_owned()));
        }
        Ok(())
    }

    pub fn update_sync_peer_progress(
        &self,
        id: &str,
        since_seq: i64,
        synced_at: &str,
        error: Option<&str>,
    ) -> Result<(), AppError> {
        self.store
            .update_sync_peer_progress(id, since_seq, synced_at, error)?;
        Ok(())
    }

    pub fn update_sync_peer_remote_head(&self, id: &str, remote_head: i64) -> Result<(), AppError> {
        self.store.update_sync_peer_remote_head(id, remote_head)?;
        Ok(())
    }

    pub fn sync_pack(&self, since: i64) -> Result<SyncPack, AppError> {
        Ok(self.store.sync_pack(since)?)
    }

    pub fn sync_status(&self) -> Result<SyncStatus, AppError> {
        Ok(self.store.sync_status()?)
    }

    pub fn sync_apply_snapshot(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, AppError> {
        let report = self.store.sync_apply_snapshot(snapshot, policy)?;
        self.rebuild_search()?;
        Ok(report)
    }

    pub fn sync_apply_snapshot_choices(
        &self,
        snapshot: &Snapshot,
        policy: SyncConflictPolicy,
        choices: &[SyncFieldChoice],
    ) -> Result<SyncApplyReport, AppError> {
        let report = self
            .store
            .sync_apply_snapshot_choices(snapshot, policy, choices)?;
        self.rebuild_search()?;
        Ok(report)
    }

    pub fn sync_plan(&self, name: &str) -> Result<EventSyncPlan, AppError> {
        Ok(self.store.sync_plan(name)?)
    }

    pub fn sync_apply(
        &self,
        name: &str,
        policy: SyncConflictPolicy,
    ) -> Result<SyncApplyReport, AppError> {
        let report = self.store.sync_apply(name, policy)?;
        self.rebuild_search()?;
        Ok(report)
    }

    pub fn restore_backup(
        &self,
        name: &str,
        replace: bool,
        merge: bool,
        overwrite_conflicts: bool,
        plan_token: Option<&str>,
    ) -> Result<RestoreBackupReport, AppError> {
        if let Some(token) = plan_token {
            let manifest = self.store.inspect_backup(name)?;
            if manifest.plan_token != token {
                return Err(AppError::StaleManifest);
            }
        }
        let stats = self.store.stats()?;
        let non_empty = stats.items > 0 || stats.events > 0;
        let pre_backup = if non_empty && (replace || merge) {
            Some(self.store.create_backup(&now_rfc3339(), 10)?.name)
        } else {
            None
        };

        if merge && non_empty {
            let report = self.store.merge_backup(
                name,
                if overwrite_conflicts {
                    MergeConflict::Overwrite
                } else {
                    MergeConflict::Skip
                },
            )?;
            self.rebuild_search()?;
            return Ok(RestoreBackupReport {
                items: 0,
                events: 0,
                added: report.added,
                updated: report.updated,
                skipped: report.skipped,
                pre_backup,
                replaced: false,
                merged: true,
            });
        }

        if replace {
            self.store.clear_data()?;
        }
        let report = self.store.restore_backup(name)?;
        self.rebuild_search()?;
        Ok(RestoreBackupReport {
            items: report.items,
            events: report.events,
            added: 0,
            updated: 0,
            skipped: 0,
            pre_backup,
            replaced: replace,
            merged: false,
        })
    }

    pub fn diagnostics(&self) -> Result<Diagnostics, AppError> {
        Ok(self.store.diagnostics()?)
    }

    pub fn export(&self) -> Result<Snapshot, AppError> {
        Ok(self.store.export_snapshot(&now_rfc3339())?)
    }

    pub fn import(&self, snapshot: &Snapshot) -> Result<ImportReport, AppError> {
        let report = self.store.import_snapshot(snapshot)?;
        self.rebuild_search()?;
        Ok(report)
    }

    pub fn start_rebuild(&self) -> RebuildStatus {
        let mut state = self
            .rebuild
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.running {
            return RebuildStatus {
                running: true,
                total: state.total,
                done: state.done,
                progress: (state.done * 100).checked_div(state.total).unwrap_or(0) as u8,
                error: state.error.clone(),
            };
        }
        state.running = true;
        state.total = 0;
        state.done = 0;
        state.error = None;
        state.cancel = false;
        drop(state);

        let store = Arc::clone(&self.store);
        let search = self.search.clone();
        let shared = Arc::clone(&self.rebuild);
        std::thread::spawn(move || {
            let result = (|| -> Result<usize, String> {
                let items = store
                    .list_items(None, usize::MAX)
                    .map_err(|error| error.to_string())?;
                if let Some(search) = &search {
                    let progress = Arc::clone(&shared);
                    search
                        .rebuild_with_progress(&items, &mut |done, total| {
                            let Ok(mut state) = progress.lock() else {
                                return false;
                            };
                            state.done = done;
                            state.total = total;
                            !state.cancel
                        })
                        .map_err(|error| error.to_string())?;
                }
                Ok(items.len())
            })();
            let mut state = shared
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state.running = false;
            match result {
                Ok(total) => {
                    state.total = total;
                    state.done = total;
                }
                Err(error) => state.error = Some(error),
            }
        });

        RebuildStatus {
            running: true,
            total: 0,
            done: 0,
            progress: 0,
            error: None,
        }
    }

    pub fn cancel_rebuild(&self) -> RebuildStatus {
        {
            let mut state = self
                .rebuild
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if state.running {
                state.cancel = true;
            }
        }
        self.rebuild_status()
    }

    pub fn rebuild_status(&self) -> RebuildStatus {
        let state = self
            .rebuild
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        RebuildStatus {
            running: state.running,
            total: state.total,
            done: state.done,
            progress: (state.done * 100)
                .checked_div(state.total)
                .unwrap_or(if state.running { 0 } else { 100 })
                .min(100) as u8,
            error: state.error.clone(),
        }
    }

    pub fn rebuild_search(&self) -> Result<(), AppError> {
        self.rebuild_search_report().map(|_| ())
    }

    pub fn rebuild_search_report(&self) -> Result<SearchRebuildReport, AppError> {
        let started = std::time::Instant::now();
        let mut items = 0usize;
        if let Some(search) = &self.search {
            let all = self.store.list_items(None, usize::MAX)?;
            items = all.len();
            search.rebuild(&all)?;
        }
        Ok(SearchRebuildReport {
            items,
            duration_ms: started.elapsed().as_millis() as u64,
        })
    }

    pub fn search_is_empty(&self) -> Result<bool, AppError> {
        match &self.search {
            Some(search) => Ok(search.is_empty()?),
            None => Ok(true),
        }
    }

    fn persist(&self, before: Option<&Item>, decision: Decision) -> Result<Item, AppError> {
        let event = decision
            .events
            .into_iter()
            .next()
            .ok_or(AppError::EmptyDecision)?;
        let item = evolve(before, &event).ok_or(AppError::EmptyDecision)?;
        self.store.append_event(&event, &item)?;
        if let Some(search) = &self.search {
            search.index_item(&item)?;
        }
        Ok(item)
    }
}

fn checkpoint_hash(checkpoint: &AuditCheckpoint) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"livehub-audit-checkpoint-v1\0");
    hasher.update(checkpoint.checkpoint_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(checkpoint.created_at.as_bytes());
    hasher.update(b"\0");
    hasher.update(checkpoint.head_seq.to_string().as_bytes());
    hasher.update(b"\0");
    hasher.update(checkpoint.head_hash.as_bytes());
    hasher.update(b"\0");
    hasher.update(checkpoint.event_count.to_string().as_bytes());
    hasher.update(b"\0");
    hasher.update(checkpoint.note.as_deref().unwrap_or("").as_bytes());
    hasher.finalize().to_hex().to_string()
}

fn encode_cursor(cursor: SearchCursor) -> String {
    format!(
        "v2:{:016x}:{:08x}:{:08x}:{:08x}",
        cursor.generation,
        cursor.score.to_bits(),
        cursor.segment_ord,
        cursor.doc_id
    )
}

enum DecodedCursor {
    Keyset(SearchCursor),
    LegacyOffset { generation: u64, offset: usize },
}

fn decode_cursor(cursor: &str) -> Option<DecodedCursor> {
    let mut parts = cursor.split(':');
    match parts.next()? {
        "v2" => {
            let generation = u64::from_str_radix(parts.next()?, 16).ok()?;
            let score = f32::from_bits(u32::from_str_radix(parts.next()?, 16).ok()?);
            let segment_ord = u32::from_str_radix(parts.next()?, 16).ok()?;
            let doc_id = u32::from_str_radix(parts.next()?, 16).ok()?;
            if parts.next().is_some() {
                return None;
            }
            Some(DecodedCursor::Keyset(SearchCursor {
                generation,
                score,
                segment_ord,
                doc_id,
            }))
        }
        "v1" => {
            let generation = u64::from_str_radix(parts.next()?, 16).ok()?;
            let offset = usize::from_str_radix(parts.next()?, 16).ok()?;
            if parts.next().is_some() {
                return None;
            }
            Some(DecodedCursor::LegacyOffset { generation, offset })
        }
        _ => None,
    }
}

fn clamp_limit(limit: Option<usize>) -> usize {
    limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

fn context_for(id: &str) -> CommandContext {
    CommandContext {
        id: id.to_owned(),
        now: now_rfc3339(),
    }
}

fn now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("UTC timestamps always format as RFC3339")
}
