//! Operation-log spike for structured blocks.
//!
//! This is deliberately not a CRDT: operations target the current document and
//! are applied in order. It gives the collaboration spike a typed operation
//! surface without pretending to solve concurrent editing.

use serde::{Deserialize, Serialize};

use crate::{Block, BlockDocument, BlockError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BlockOp {
    Insert { index: usize, block: Block },
    Delete { id: String },
    UpdateText { id: String, text: String },
    Move { from: usize, to: usize },
}

pub fn apply(document: &BlockDocument, op: &BlockOp) -> Result<BlockDocument, BlockError> {
    let mut next = document.clone();
    match op {
        BlockOp::Insert { index, block } => {
            if *index > next.blocks.len() {
                return Err(BlockError::IndexOutOfBounds);
            }
            next.blocks.insert(*index, block.clone());
        }
        BlockOp::Delete { id } => {
            let Some(index) = next.blocks.iter().position(|block| &block.id == id) else {
                return Err(BlockError::BlockNotFound(id.clone()));
            };
            next.blocks.remove(index);
        }
        BlockOp::UpdateText { id, text } => {
            let Some(block) = next.blocks.iter_mut().find(|block| &block.id == id) else {
                return Err(BlockError::BlockNotFound(id.clone()));
            };
            block.text = text.clone();
            block.marks.clear();
        }
        BlockOp::Move { from, to } => {
            if *from >= next.blocks.len() || *to > next.blocks.len() {
                return Err(BlockError::IndexOutOfBounds);
            }
            let block = next.blocks.remove(*from);
            let target = (*to).min(next.blocks.len());
            next.blocks.insert(target, block);
        }
    }
    next.validate()?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlockKind, InlineMark, InlineMarkKind};

    #[test]
    fn applies_insert_update_delete_and_move() {
        let a = Block::new(BlockKind::Paragraph, "a").with_id("a");
        let b = Block::new(BlockKind::Paragraph, "b").with_id("b");
        let doc = BlockDocument::new(vec![a, b]);

        let inserted = apply(
            &doc,
            &BlockOp::Insert {
                index: 1,
                block: Block::new(BlockKind::Paragraph, "new").with_id("new"),
            },
        )
        .expect("insert");
        assert_eq!(inserted.blocks.len(), 3);
        assert_eq!(inserted.blocks[1].id, "new");

        let updated = apply(
            &inserted,
            &BlockOp::UpdateText {
                id: "new".to_owned(),
                text: "changed".to_owned(),
            },
        )
        .expect("update");
        assert_eq!(updated.blocks[1].text, "changed");

        let moved = apply(&updated, &BlockOp::Move { from: 1, to: 0 }).expect("move");
        assert_eq!(moved.blocks[0].id, "new");

        let deleted = apply(&moved, &BlockOp::Delete { id: "a".to_owned() }).expect("delete");
        assert!(deleted.blocks.iter().all(|block| block.id != "a"));
    }

    #[test]
    fn rejects_missing_ids_and_bad_indexes() {
        let doc = BlockDocument::new(vec![Block::new(BlockKind::Paragraph, "a").with_id("a")]);
        assert_eq!(
            apply(
                &doc,
                &BlockOp::Delete {
                    id: "missing".to_owned()
                }
            )
            .expect_err("missing"),
            BlockError::BlockNotFound("missing".to_owned())
        );
        assert_eq!(
            apply(&doc, &BlockOp::Move { from: 0, to: 3 }).expect_err("index"),
            BlockError::IndexOutOfBounds
        );
    }

    #[test]
    fn concurrent_edits_are_last_writer_wins_without_merge() {
        let doc = BlockDocument::new(vec![Block::new(BlockKind::Paragraph, "base").with_id("a")]);
        let a = BlockOp::UpdateText {
            id: "a".to_owned(),
            text: "from a".to_owned(),
        };
        let b = BlockOp::UpdateText {
            id: "a".to_owned(),
            text: "from b".to_owned(),
        };
        let ab = apply(&apply(&doc, &a).expect("a"), &b).expect("b");
        let ba = apply(&apply(&doc, &b).expect("b"), &a).expect("a");
        assert_eq!(ab.blocks[0].text, "from b");
        assert_eq!(ba.blocks[0].text, "from a");
        // The spike intentionally has no merge/conflict detection.
        assert_ne!(ab.blocks[0].text, ba.blocks[0].text);
    }

    #[test]
    fn update_text_clears_stale_marks() {
        let doc = BlockDocument::new(vec![
            Block::new(BlockKind::Paragraph, "abc")
                .with_id("a")
                .with_mark(InlineMark::new(0, 3, InlineMarkKind::Bold)),
        ]);
        let updated = apply(
            &doc,
            &BlockOp::UpdateText {
                id: "a".to_owned(),
                text: "new".to_owned(),
            },
        )
        .expect("update");
        assert!(updated.blocks[0].marks.is_empty());
    }
}
