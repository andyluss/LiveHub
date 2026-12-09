//! Application services: orchestration, transactions, and time/ID injection.
//!
//! The domain stays pure; this layer is allowed to read the clock and call
//! storage ports.

#![forbid(unsafe_code)]

use lh_domain::{
    CommandContext, Decision, DomainError, Item, ItemCommand, Lifecycle, decide, evolve,
};
use lh_ports::{
    AuditEvent, AuditVerification, ImportReport, ItemStore, Snapshot, Stats, StoreError,
};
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
    #[error("item not found: {0}")]
    NotFound(String),
    #[error("query must not be empty")]
    EmptyQuery,
    #[error("domain decision produced no events")]
    EmptyDecision,
}

#[derive(Clone)]
pub struct ItemService<S: ItemStore> {
    store: Arc<S>,
}

impl<S: ItemStore> ItemService<S> {
    pub fn new(store: S) -> Self {
        Self {
            store: Arc::new(store),
        }
    }

    pub fn create(&self, title: String, body: String) -> Result<Item, AppError> {
        let ctx = CommandContext {
            id: ulid::Ulid::new().to_string(),
            now: now_rfc3339(),
        };
        let decision = decide(None, ItemCommand::Create { title, body }, &ctx)?;
        self.persist(None, decision)
    }

    pub fn update(
        &self,
        id: &str,
        title: String,
        body: String,
        expected_version: u64,
    ) -> Result<Item, AppError> {
        let current = self.get(id)?;
        let ctx = context_for(id);
        let decision = decide(
            Some(&current),
            ItemCommand::Update {
                id: id.to_owned(),
                title,
                body,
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

    pub fn list(
        &self,
        lifecycle: Option<Lifecycle>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        Ok(self.store.list_items(lifecycle, clamp_limit(limit))?)
    }

    pub fn search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, AppError> {
        let query = query.trim();
        if query.is_empty() {
            return Err(AppError::EmptyQuery);
        }
        Ok(self
            .store
            .search_items(query, lifecycle, clamp_limit(limit))?)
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

    pub fn export(&self) -> Result<Snapshot, AppError> {
        Ok(self.store.export_snapshot(&now_rfc3339())?)
    }

    pub fn import(&self, snapshot: &Snapshot) -> Result<ImportReport, AppError> {
        Ok(self.store.import_snapshot(snapshot)?)
    }

    fn persist(&self, before: Option<&Item>, decision: Decision) -> Result<Item, AppError> {
        let event = decision
            .events
            .into_iter()
            .next()
            .ok_or(AppError::EmptyDecision)?;
        let item = evolve(before, &event).ok_or(AppError::EmptyDecision)?;
        self.store.append_event(&event, &item)?;
        Ok(item)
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
