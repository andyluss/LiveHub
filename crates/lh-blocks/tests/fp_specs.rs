//! Executable contracts for `rules/L1F-functional` block specs.

use lh_blocks::{Block, BlockDocument, BlockError, BlockKind, parse_markdown};
use proptest::prelude::*;

fn document() -> BlockDocument {
    BlockDocument::new(vec![
        Block::new(BlockKind::Heading1, "Title").with_id("h1"),
        Block::new(BlockKind::Paragraph, "body").with_id("p1"),
    ])
}

#[test]
fn fp_spec_blocks_001_validate_contracts() {
    assert!(document().validate().is_ok());

    let unsupported = BlockDocument {
        schema_version: 0,
        blocks: vec![],
    };
    assert_eq!(
        unsupported.validate(),
        Err(BlockError::UnsupportedSchema(0))
    );

    let empty_id = BlockDocument::new(vec![Block::new(BlockKind::Paragraph, "x").with_id("")]);
    assert_eq!(empty_id.validate(), Err(BlockError::EmptyId));

    let duplicate = BlockDocument::new(vec![
        Block::new(BlockKind::Paragraph, "a").with_id("same"),
        Block::new(BlockKind::Paragraph, "b").with_id("same"),
    ]);
    assert_eq!(
        duplicate.validate(),
        Err(BlockError::DuplicateId("same".to_owned()))
    );
}

#[test]
fn fp_spec_blocks_002_render_contracts() {
    assert_eq!(document().render_markdown().unwrap(), "# Title\n\nbody");

    let invalid = BlockDocument::new(vec![Block::new(BlockKind::Paragraph, "x").with_id("")]);
    assert!(invalid.render_markdown().is_err());
    assert_eq!(
        document().render_markdown().unwrap(),
        document().render_markdown().unwrap()
    );
}

#[test]
fn fp_spec_blocks_003_parse_contracts() {
    let parsed = parse_markdown("# Title\n\nbody\n\n- one\n- two");
    assert_eq!(parsed.blocks.len(), 4);
    assert_eq!(parsed.blocks[0].kind, BlockKind::Heading1);
    assert_eq!(parsed.blocks[0].text, "Title");
    assert_eq!(parsed.blocks[2].kind, BlockKind::Bullet);
    assert!(parsed.validate().is_ok());
}

proptest! {
    #[test]
    fn fp_spec_blocks_003_parse_property(text in ".*") {
        let parsed = parse_markdown(&text);
        let _ = parsed.validate();
        let _ = parsed.render_markdown();
    }
}
