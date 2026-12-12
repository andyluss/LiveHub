//! Executable contracts for `rules/L1F-functional` specs.
//!
//! Test names intentionally contain FS spec IDs so `scripts/check-fp-specs.mjs`
//! can verify the spec ↔ test mapping.

use lh_blocks::{Block, BlockDocument, BlockKind};
use lh_domain::{
    CommandContext, DomainError, Item, ItemCommand, ItemEvent, Lifecycle, decide, evolve, replay,
};
use proptest::prelude::*;

fn ctx(id: &str) -> CommandContext {
    CommandContext {
        id: id.to_owned(),
        now: "2026-12-09T07:00:00Z".to_owned(),
    }
}

fn create_item(id: &str) -> Item {
    let decision = decide(
        None,
        ItemCommand::Create {
            title: "  Spec item  ".to_owned(),
            body: "body".to_owned(),
            blocks: None,
        },
        &ctx(id),
    )
    .expect("create");
    replay(&decision.events).expect("replay created")
}

#[test]
fn fp_spec_domain_001_decide_contracts() {
    let item = create_item("01JSPEC0000000000000000001");
    assert_eq!(item.title, "Spec item");
    assert_eq!(item.version, 1);
    assert_eq!(item.lifecycle, Lifecycle::Active);

    let empty = decide(
        None,
        ItemCommand::Create {
            title: "   ".to_owned(),
            body: String::new(),
            blocks: None,
        },
        &ctx("01JSPEC0000000000000000002"),
    );
    assert_eq!(empty, Err(DomainError::EmptyTitle));

    let stale = decide(
        Some(&item),
        ItemCommand::Update {
            id: item.id.clone(),
            title: "stale".to_owned(),
            body: String::new(),
            tags: None,
            collections: None,
            relations: None,
            blocks: None,
            expected_version: 0,
        },
        &ctx(&item.id),
    );
    assert!(matches!(stale, Err(DomainError::VersionConflict { .. })));

    let archived = evolve(
        Some(&item),
        &decide(
            Some(&item),
            ItemCommand::Archive {
                id: item.id.clone(),
                expected_version: 1,
            },
            &ctx(&item.id),
        )
        .expect("archive")
        .events[0],
    )
    .expect("archived");
    assert_eq!(archived.lifecycle, Lifecycle::Archived);

    let invalid_update = decide(
        Some(&archived),
        ItemCommand::Update {
            id: archived.id.clone(),
            title: "blocked".to_owned(),
            body: String::new(),
            tags: None,
            collections: None,
            relations: None,
            blocks: None,
            expected_version: 2,
        },
        &ctx(&archived.id),
    );
    assert!(matches!(
        invalid_update,
        Err(DomainError::InvalidTransition { .. })
    ));

    let restore_active = decide(
        Some(&item),
        ItemCommand::Restore {
            id: item.id.clone(),
            expected_version: 1,
        },
        &ctx(&item.id),
    );
    assert!(matches!(
        restore_active,
        Err(DomainError::InvalidTransition { .. })
    ));

    let trashed = evolve(
        Some(&item),
        &decide(
            Some(&item),
            ItemCommand::Trash {
                id: item.id.clone(),
                expected_version: 1,
            },
            &ctx(&item.id),
        )
        .expect("trash")
        .events[0],
    )
    .expect("trashed");
    let trash_twice = decide(
        Some(&trashed),
        ItemCommand::Trash {
            id: trashed.id.clone(),
            expected_version: 2,
        },
        &ctx(&trashed.id),
    );
    assert!(matches!(
        trash_twice,
        Err(DomainError::InvalidTransition { .. })
    ));
}

proptest! {
    #[test]
    fn fp_spec_domain_001_decide_create_property(
        title in "[A-Za-z0-9][A-Za-z0-9 ]{0,40}",
        body in "[A-Za-z0-9 ]{0,100}"
    ) {
        let item = decide(
            None,
            ItemCommand::Create { title: format!("  {title}  "), body, blocks: None },
            &ctx("01JSPECPROP000000000000001"),
        ).expect("valid create");
        assert_eq!(item.events.len(), 1);
        assert!(matches!(item.events[0], ItemEvent::Created { .. }));
    }
}

#[test]
fn fp_spec_domain_002_evolve_contracts() {
    let item = create_item("01JSPEC0000000000000000003");
    let created = ItemEvent::Created { item: item.clone() };
    assert_eq!(evolve(None, &created), Some(item.clone()));

    let updated_event = ItemEvent::Updated {
        id: item.id.clone(),
        title: "new title".to_owned(),
        body: "new body".to_owned(),
        at: "2026-12-10T07:00:00Z".to_owned(),
        version: 2,
        tags: None,
        collections: None,
        relations: None,
        blocks: None,
    };
    let updated = evolve(Some(&item), &updated_event).expect("update");
    assert_eq!(updated.title, "new title");
    assert_eq!(updated.created_at, item.created_at);
    assert_eq!(updated.lifecycle, item.lifecycle);
    assert_eq!(updated.tags, item.tags);

    let mismatched = ItemEvent::Updated {
        id: "another-id".to_owned(),
        title: "x".to_owned(),
        body: String::new(),
        at: "2026-12-10T07:00:00Z".to_owned(),
        version: 2,
        tags: None,
        collections: None,
        relations: None,
        blocks: None,
    };
    assert_eq!(evolve(Some(&item), &mismatched), None);
}

#[test]
fn fp_spec_domain_003_replay_fold_law() {
    let item = create_item("01JSPEC0000000000000000004");
    assert_eq!(replay(&[]), None);

    let events = vec![
        ItemEvent::Created { item: item.clone() },
        ItemEvent::Archived {
            id: item.id.clone(),
            at: "2026-12-10T07:00:00Z".to_owned(),
            version: 2,
        },
        ItemEvent::Restored {
            id: item.id.clone(),
            at: "2026-12-11T07:00:00Z".to_owned(),
            version: 3,
        },
    ];
    let folded = events
        .iter()
        .fold(None, |state, event| evolve(state.as_ref(), event));
    assert_eq!(replay(&events), folded);
    assert_eq!(replay(&events).expect("state").lifecycle, Lifecycle::Active);
}

proptest! {
    #[test]
    fn fp_spec_domain_003_replay_property(
        title in "[A-Za-z0-9][A-Za-z0-9 ]{0,40}"
    ) {
        let item = decide(
            None,
            ItemCommand::Create { title, body: String::new(), blocks: None },
            &ctx("01JSPECPROP000000000000002"),
        ).expect("create").events;
        prop_assert_eq!(replay(&item).map(|value| value.version), Some(1));
    }
}

#[test]
fn fp_spec_domain_blocks_are_rendered() {
    let document = BlockDocument::new(vec![
        Block::new(BlockKind::Heading1, "Title").with_id("h1"),
        Block::new(BlockKind::Paragraph, "body").with_id("p1"),
    ]);
    let decision = decide(
        None,
        ItemCommand::Create {
            title: "blocks".to_owned(),
            body: "ignored".to_owned(),
            blocks: Some(document.clone()),
        },
        &ctx("01JSPEC0000000000000000005"),
    )
    .expect("create");
    let item = replay(&decision.events).expect("item");
    assert_eq!(item.body, "# Title\n\nbody");
    assert_eq!(item.blocks, document);
}
