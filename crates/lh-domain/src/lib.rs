//! Pure domain model for LiveHub P0.
//!
//! This crate deliberately has no IO dependencies: no clock, no database,
//! no filesystem, no network. Time and IDs are supplied by the caller.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub type ItemId = String;

pub const MAX_TITLE_CHARS: usize = 2_000;
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

/// A persisted information item. P0 keeps the shape intentionally small;
/// schema/properties/relations arrive in later phases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
    pub version: u64,
}

/// Facts that have happened. Events are immutable and serializable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemEvent {
    Created { item: Item },
}

/// User/system intent. Commands can be rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemCommand {
    Create { title: String, body: String },
}

/// Everything the domain needs from the outside world, passed in as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandContext {
    pub id: ItemId,
    pub now: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub events: Vec<ItemEvent>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("title is too long (max 2000 characters)")]
    TitleTooLong,
    #[error("body is too large (max 1 MiB)")]
    BodyTooLarge,
}

/// Pure decision function: `(state, command, context) -> events`.
///
/// P0 has no aggregate state beyond existence, so the signature intentionally
/// stays simple. Later phases will add an `ItemState` argument and invariants.
pub fn decide(command: ItemCommand, ctx: &CommandContext) -> Result<Decision, DomainError> {
    match command {
        ItemCommand::Create { title, body } => {
            let title = title.trim().to_owned();
            if title.is_empty() {
                return Err(DomainError::EmptyTitle);
            }
            if title.chars().count() > MAX_TITLE_CHARS {
                return Err(DomainError::TitleTooLong);
            }
            if body.len() > MAX_BODY_BYTES {
                return Err(DomainError::BodyTooLarge);
            }

            let item = Item {
                id: ctx.id.clone(),
                title,
                body,
                created_at: ctx.now.clone(),
                updated_at: ctx.now.clone(),
                version: 1,
            };

            Ok(Decision {
                events: vec![ItemEvent::Created { item }],
            })
        }
    }
}

/// Pure state transition. Applying an event is total: unknown/old events are
/// handled by upcasters before they reach this function.
pub fn evolve(state: Option<&Item>, event: &ItemEvent) -> Option<Item> {
    match event {
        ItemEvent::Created { item } => {
            // A second Created event for the same stream replaces state in P0.
            // Later phases will make this an explicit domain error at append time.
            let _ = state;
            Some(item.clone())
        }
    }
}

/// Replay a stream of events into the current state.
pub fn replay(events: &[ItemEvent]) -> Option<Item> {
    events
        .iter()
        .fold(None, |state, event| evolve(state.as_ref(), event))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> CommandContext {
        CommandContext {
            id: "01JTESTITEM000000000000000".to_owned(),
            now: "2026-12-09T07:00:00Z".to_owned(),
        }
    }

    #[test]
    fn create_trims_title_and_sets_version() {
        let decision = decide(
            ItemCommand::Create {
                title: "  Hello LiveHub  ".to_owned(),
                body: "body".to_owned(),
            },
            &ctx(),
        )
        .expect("create should be accepted");

        let ItemEvent::Created { item } = &decision.events[0];
        assert_eq!(item.title, "Hello LiveHub");
        assert_eq!(item.version, 1);
        assert_eq!(item.created_at, "2026-12-09T07:00:00Z");
    }

    #[test]
    fn empty_title_is_rejected() {
        let err = decide(
            ItemCommand::Create {
                title: "   ".to_owned(),
                body: String::new(),
            },
            &ctx(),
        )
        .expect_err("empty title must fail");
        assert_eq!(err, DomainError::EmptyTitle);
    }

    #[test]
    fn oversized_body_is_rejected() {
        let err = decide(
            ItemCommand::Create {
                title: "too big".to_owned(),
                body: "x".repeat(MAX_BODY_BYTES + 1),
            },
            &ctx(),
        )
        .expect_err("oversized body must fail");
        assert_eq!(err, DomainError::BodyTooLarge);
    }

    #[test]
    fn replay_reconstructs_created_item() {
        let decision = decide(
            ItemCommand::Create {
                title: "Replay me".to_owned(),
                body: "hello".to_owned(),
            },
            &ctx(),
        )
        .expect("create should be accepted");

        let item = replay(&decision.events).expect("state should exist");
        assert_eq!(item.title, "Replay me");
        assert_eq!(item.body, "hello");
    }
}
