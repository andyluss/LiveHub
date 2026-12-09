//! Application services: orchestration, transactions, and time/ID injection.
//!
//! The domain stays pure; this layer is allowed to read the clock and call
//! storage ports.

#![forbid(unsafe_code)]

use lh_domain::{CommandContext, DomainError, Item, ItemCommand, decide, evolve};
use lh_ports::{AuditEvent, ImportReport, ItemStore, Snapshot, Stats, StoreError};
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

        let decision = decide(ItemCommand::Create { title, body }, &ctx)?;
        let event = decision
            .events
            .first()
            .ok_or(AppError::EmptyDecision)?
            .clone();
        let item = evolve(None, &event).ok_or(AppError::EmptyDecision)?;

        self.store.append_created(&event, &item)?;
        Ok(item)
    }

    pub fn list(&self, limit: Option<usize>) -> Result<Vec<Item>, AppError> {
        Ok(self.store.list_items(clamp_limit(limit))?)
    }

    pub fn search(&self, query: &str, limit: Option<usize>) -> Result<Vec<Item>, AppError> {
        let query = query.trim();
        if query.is_empty() {
            return Err(AppError::EmptyQuery);
        }
        Ok(self.store.search_items(query, clamp_limit(limit))?)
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

    pub fn export(&self) -> Result<Snapshot, AppError> {
        Ok(self.store.export_snapshot(&now_rfc3339())?)
    }

    pub fn import(&self, snapshot: &Snapshot) -> Result<ImportReport, AppError> {
        Ok(self.store.import_snapshot(snapshot)?)
    }
}

fn clamp_limit(limit: Option<usize>) -> usize {
    limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

fn now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("UTC timestamps always format as RFC3339")
}
