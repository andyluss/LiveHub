//! Pure domain model for LiveHub.
//!
//! This crate deliberately has no IO dependencies: no clock, no database,
//! no filesystem, no network. Time and IDs are supplied by the caller.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

pub type ItemId = String;

pub const MAX_TITLE_CHARS: usize = 2_000;
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

/// Item lifecycle. Trash is a soft-delete; hard delete is a separate,
/// future operation with its own retention/audit semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Lifecycle {
    #[default]
    Active,
    Archived,
    Trashed,
}

impl Lifecycle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
            Self::Trashed => "trashed",
        }
    }
}

impl fmt::Display for Lifecycle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LifecycleParseError {
    #[error("unknown lifecycle: {0}")]
    Unknown(String),
}

impl std::str::FromStr for Lifecycle {
    type Err = LifecycleParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "active" => Ok(Self::Active),
            "archived" => Ok(Self::Archived),
            "trashed" => Ok(Self::Trashed),
            other => Err(LifecycleParseError::Unknown(other.to_owned())),
        }
    }
}

/// A persisted information item. P0/P1 keep the shape intentionally small;
/// schema/properties/relations arrive in later phases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub updated_at: String,
    pub version: u64,
    #[serde(default)]
    pub lifecycle: Lifecycle,
}

/// Facts that have happened. Events are immutable and serializable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemEvent {
    Created {
        item: Item,
    },
    Updated {
        id: ItemId,
        title: String,
        body: String,
        at: String,
        version: u64,
    },
    Archived {
        id: ItemId,
        at: String,
        version: u64,
    },
    Trashed {
        id: ItemId,
        at: String,
        version: u64,
    },
    Restored {
        id: ItemId,
        at: String,
        version: u64,
    },
}

impl ItemEvent {
    pub fn item_id(&self) -> &ItemId {
        match self {
            Self::Created { item } => &item.id,
            Self::Updated { id, .. }
            | Self::Archived { id, .. }
            | Self::Trashed { id, .. }
            | Self::Restored { id, .. } => id,
        }
    }

    pub fn occurred_at(&self) -> &str {
        match self {
            Self::Created { item } => &item.created_at,
            Self::Updated { at, .. }
            | Self::Archived { at, .. }
            | Self::Trashed { at, .. }
            | Self::Restored { at, .. } => at,
        }
    }
}

/// User/system intent. Commands can be rejected.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemCommand {
    Create {
        title: String,
        body: String,
    },
    Update {
        id: ItemId,
        title: String,
        body: String,
        expected_version: u64,
    },
    Archive {
        id: ItemId,
        expected_version: u64,
    },
    Trash {
        id: ItemId,
        expected_version: u64,
    },
    Restore {
        id: ItemId,
        expected_version: u64,
    },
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
    #[error("item not found: {0}")]
    NotFound(ItemId),
    #[error("version conflict: expected {expected}, actual {actual}")]
    VersionConflict { expected: u64, actual: u64 },
    #[error("cannot {action} an item in {from:?} state")]
    InvalidTransition {
        from: Lifecycle,
        action: &'static str,
    },
}

/// Pure decision function: `(state, command, context) -> events`.
pub fn decide(
    state: Option<&Item>,
    command: ItemCommand,
    ctx: &CommandContext,
) -> Result<Decision, DomainError> {
    match command {
        ItemCommand::Create { title, body } => {
            let (title, body) = validate_content(title, body)?;
            let item = Item {
                id: ctx.id.clone(),
                title,
                body,
                created_at: ctx.now.clone(),
                updated_at: ctx.now.clone(),
                version: 1,
                lifecycle: Lifecycle::Active,
            };

            Ok(Decision {
                events: vec![ItemEvent::Created { item }],
            })
        }
        ItemCommand::Update {
            id,
            title,
            body,
            expected_version,
        } => {
            let current = require_item(state, &id)?;
            require_version(current, expected_version)?;
            require_active(current, "update")?;
            let (title, body) = validate_content(title, body)?;

            Ok(Decision {
                events: vec![ItemEvent::Updated {
                    id,
                    title,
                    body,
                    at: ctx.now.clone(),
                    version: current.version + 1,
                }],
            })
        }
        ItemCommand::Archive {
            id,
            expected_version,
        } => {
            let current = require_item(state, &id)?;
            require_version(current, expected_version)?;
            require_active(current, "archive")?;

            Ok(Decision {
                events: vec![ItemEvent::Archived {
                    id,
                    at: ctx.now.clone(),
                    version: current.version + 1,
                }],
            })
        }
        ItemCommand::Trash {
            id,
            expected_version,
        } => {
            let current = require_item(state, &id)?;
            require_version(current, expected_version)?;
            if current.lifecycle == Lifecycle::Trashed {
                return Err(DomainError::InvalidTransition {
                    from: current.lifecycle,
                    action: "trash",
                });
            }

            Ok(Decision {
                events: vec![ItemEvent::Trashed {
                    id,
                    at: ctx.now.clone(),
                    version: current.version + 1,
                }],
            })
        }
        ItemCommand::Restore {
            id,
            expected_version,
        } => {
            let current = require_item(state, &id)?;
            require_version(current, expected_version)?;
            if current.lifecycle == Lifecycle::Active {
                return Err(DomainError::InvalidTransition {
                    from: current.lifecycle,
                    action: "restore",
                });
            }

            Ok(Decision {
                events: vec![ItemEvent::Restored {
                    id,
                    at: ctx.now.clone(),
                    version: current.version + 1,
                }],
            })
        }
    }
}

/// Pure state transition. Applying an event is total: unknown/old events are
/// handled by upcasters before they reach this function.
pub fn evolve(state: Option<&Item>, event: &ItemEvent) -> Option<Item> {
    match event {
        ItemEvent::Created { item } => Some(item.clone()),
        ItemEvent::Updated {
            id,
            title,
            body,
            at,
            version,
        } => state.and_then(|current| {
            (current.id.as_str() == id.as_str()).then(|| Item {
                id: id.clone(),
                title: title.clone(),
                body: body.clone(),
                created_at: current.created_at.clone(),
                updated_at: at.clone(),
                version: *version,
                lifecycle: current.lifecycle,
            })
        }),
        ItemEvent::Archived { id, at, version } => {
            transition(state, id, at, version, Lifecycle::Archived)
        }
        ItemEvent::Trashed { id, at, version } => {
            transition(state, id, at, version, Lifecycle::Trashed)
        }
        ItemEvent::Restored { id, at, version } => {
            transition(state, id, at, version, Lifecycle::Active)
        }
    }
}

/// Replay a stream of events into the current state.
pub fn replay(events: &[ItemEvent]) -> Option<Item> {
    events
        .iter()
        .fold(None, |state, event| evolve(state.as_ref(), event))
}

fn transition(
    state: Option<&Item>,
    id: &ItemId,
    at: &str,
    version: &u64,
    lifecycle: Lifecycle,
) -> Option<Item> {
    state.and_then(|current| {
        (current.id.as_str() == id.as_str()).then(|| Item {
            id: id.clone(),
            title: current.title.clone(),
            body: current.body.clone(),
            created_at: current.created_at.clone(),
            updated_at: at.to_owned(),
            version: *version,
            lifecycle,
        })
    })
}

fn validate_content(title: String, body: String) -> Result<(String, String), DomainError> {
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
    Ok((title, body))
}

fn require_item<'a>(state: Option<&'a Item>, id: &ItemId) -> Result<&'a Item, DomainError> {
    state.ok_or_else(|| DomainError::NotFound(id.clone()))
}

fn require_version(item: &Item, expected: u64) -> Result<(), DomainError> {
    if item.version != expected {
        return Err(DomainError::VersionConflict {
            expected,
            actual: item.version,
        });
    }
    Ok(())
}

fn require_active(item: &Item, action: &'static str) -> Result<(), DomainError> {
    if item.lifecycle != Lifecycle::Active {
        return Err(DomainError::InvalidTransition {
            from: item.lifecycle,
            action,
        });
    }
    Ok(())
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

    fn created() -> Item {
        let decision = decide(
            None,
            ItemCommand::Create {
                title: "  Hello LiveHub  ".to_owned(),
                body: "body".to_owned(),
            },
            &ctx(),
        )
        .expect("create should be accepted");
        replay(&decision.events).expect("created state")
    }

    #[test]
    fn create_trims_title_and_sets_active_lifecycle() {
        let item = created();
        assert_eq!(item.title, "Hello LiveHub");
        assert_eq!(item.version, 1);
        assert_eq!(item.lifecycle, Lifecycle::Active);
        assert_eq!(item.created_at, "2026-12-09T07:00:00Z");
    }

    #[test]
    fn empty_title_is_rejected() {
        let err = decide(
            None,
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
    fn update_increments_version_and_rejects_stale_writes() {
        let item = created();
        let decision = decide(
            Some(&item),
            ItemCommand::Update {
                id: item.id.clone(),
                title: "Updated".to_owned(),
                body: "new body".to_owned(),
                expected_version: 1,
            },
            &ctx(),
        )
        .expect("update should be accepted");
        let updated = evolve(Some(&item), &decision.events[0]).expect("updated state");
        assert_eq!(updated.title, "Updated");
        assert_eq!(updated.body, "new body");
        assert_eq!(updated.version, 2);

        let stale = decide(
            Some(&updated),
            ItemCommand::Update {
                id: updated.id.clone(),
                title: "Stale".to_owned(),
                body: String::new(),
                expected_version: 1,
            },
            &ctx(),
        );
        assert_eq!(
            stale,
            Err(DomainError::VersionConflict {
                expected: 1,
                actual: 2
            })
        );
    }

    #[test]
    fn archive_trash_restore_transitions() {
        let item = created();
        let archived = evolve(
            Some(&item),
            &decide(
                Some(&item),
                ItemCommand::Archive {
                    id: item.id.clone(),
                    expected_version: 1,
                },
                &ctx(),
            )
            .expect("archive")
            .events[0],
        )
        .expect("archived state");
        assert_eq!(archived.lifecycle, Lifecycle::Archived);
        assert_eq!(archived.version, 2);

        let trashed = evolve(
            Some(&archived),
            &decide(
                Some(&archived),
                ItemCommand::Trash {
                    id: archived.id.clone(),
                    expected_version: 2,
                },
                &ctx(),
            )
            .expect("trash")
            .events[0],
        )
        .expect("trashed state");
        assert_eq!(trashed.lifecycle, Lifecycle::Trashed);
        assert_eq!(trashed.version, 3);

        let restored = evolve(
            Some(&trashed),
            &decide(
                Some(&trashed),
                ItemCommand::Restore {
                    id: trashed.id.clone(),
                    expected_version: 3,
                },
                &ctx(),
            )
            .expect("restore")
            .events[0],
        )
        .expect("restored state");
        assert_eq!(restored.lifecycle, Lifecycle::Active);
        assert_eq!(restored.version, 4);
    }

    #[test]
    fn update_archived_item_is_rejected() {
        let item = created();
        let archived = evolve(
            Some(&item),
            &decide(
                Some(&item),
                ItemCommand::Archive {
                    id: item.id.clone(),
                    expected_version: 1,
                },
                &ctx(),
            )
            .expect("archive")
            .events[0],
        )
        .expect("archived state");

        let err = decide(
            Some(&archived),
            ItemCommand::Update {
                id: archived.id.clone(),
                title: "No".to_owned(),
                body: String::new(),
                expected_version: 2,
            },
            &ctx(),
        )
        .expect_err("archived update must fail");
        assert_eq!(
            err,
            DomainError::InvalidTransition {
                from: Lifecycle::Archived,
                action: "update"
            }
        );
    }

    #[test]
    fn lifecycle_round_trips_as_snake_case() {
        assert_eq!(Lifecycle::Active.as_str(), "active");
        assert_eq!(
            "archived".parse::<Lifecycle>().expect("parse"),
            Lifecycle::Archived
        );
        assert!("deleted".parse::<Lifecycle>().is_err());
    }
}
