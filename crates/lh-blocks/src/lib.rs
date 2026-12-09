//! Structured block schema for LiveHub.
//!
//! P1.14 keeps this crate independent from the domain/store so the schema can
//! be tested and evolved before it is wired into item persistence.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod ops;

pub const BLOCK_SCHEMA_VERSION: u32 = 1;
pub const MAX_BLOCKS: usize = 2_000;
pub const MAX_DEPTH: usize = 8;
pub const MAX_TEXT_CHARS: usize = 100_000;
pub const MAX_MARKS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDocument {
    pub schema_version: u32,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

impl Default for BlockDocument {
    fn default() -> Self {
        Self {
            schema_version: BLOCK_SCHEMA_VERSION,
            blocks: Vec::new(),
        }
    }
}

impl BlockDocument {
    pub fn new(blocks: Vec<Block>) -> Self {
        Self {
            schema_version: BLOCK_SCHEMA_VERSION,
            blocks,
        }
    }

    pub fn empty() -> Self {
        Self::new(Vec::new())
    }

    pub fn validate(&self) -> Result<(), BlockError> {
        if self.schema_version != BLOCK_SCHEMA_VERSION {
            return Err(BlockError::UnsupportedSchema(self.schema_version));
        }
        let mut ids = HashSet::new();
        let mut total = 0usize;
        for block in &self.blocks {
            validate_block(block, 1, &mut ids, &mut total)?;
        }
        if total > MAX_BLOCKS {
            return Err(BlockError::TooManyBlocks(MAX_BLOCKS));
        }
        Ok(())
    }

    pub fn render_markdown(&self) -> Result<String, BlockError> {
        self.validate()?;
        let rendered: Vec<String> = self.blocks.iter().map(render_block).collect();
        Ok(rendered.join("\n\n"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    pub kind: BlockKind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub marks: Vec<InlineMark>,
    #[serde(default)]
    pub data: BlockData,
    #[serde(default)]
    pub children: Vec<Block>,
}

impl Block {
    pub fn new(kind: BlockKind, text: impl Into<String>) -> Self {
        Self {
            id: ulid::Ulid::new().to_string(),
            kind,
            text: text.into(),
            marks: Vec::new(),
            data: BlockData::None,
            children: Vec::new(),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_mark(mut self, mark: InlineMark) -> Self {
        self.marks.push(mark);
        self
    }

    pub fn with_data(mut self, data: BlockData) -> Self {
        self.data = data;
        self
    }

    pub fn with_children(mut self, children: Vec<Block>) -> Self {
        self.children = children;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Paragraph,
    Heading1,
    Heading2,
    Quote,
    Bullet,
    Code,
    Table,
    Image,
    Attachment,
    Callout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineMark {
    pub start: usize,
    pub end: usize,
    pub kind: InlineMarkKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

impl InlineMark {
    pub fn new(start: usize, end: usize, kind: InlineMarkKind) -> Self {
        Self {
            start,
            end,
            kind,
            href: None,
        }
    }

    pub fn link(start: usize, end: usize, href: impl Into<String>) -> Self {
        Self {
            start,
            end,
            kind: InlineMarkKind::Link,
            href: Some(href.into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InlineMarkKind {
    Bold,
    Italic,
    Code,
    Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BlockData {
    #[default]
    None,
    Table(TableData),
    Image(ImageData),
    Attachment(AttachmentData),
    Callout(CalloutData),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageData {
    pub src: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentData {
    pub name: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalloutData {
    pub tone: String,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BlockError {
    #[error("unsupported block schema version {0}")]
    UnsupportedSchema(u32),
    #[error("block id must not be empty")]
    EmptyId,
    #[error("duplicate block id: {0}")]
    DuplicateId(String),
    #[error("block tree is too deep (max {0})")]
    TooDeep(usize),
    #[error("too many blocks (max {0})")]
    TooManyBlocks(usize),
    #[error("block text is too long (max {0} characters)")]
    TextTooLong(usize),
    #[error("too many inline marks (max {0})")]
    TooManyMarks(usize),
    #[error("invalid inline mark range")]
    InvalidMarkRange,
    #[error("link mark requires a non-empty href")]
    MissingHref,
    #[error("children are only supported on bullet blocks")]
    InvalidChildren,
    #[error("code blocks cannot carry inline marks")]
    CodeMarks,
    #[error("block kind and data do not match")]
    DataMismatch,
    #[error("rich block data is invalid: {0}")]
    InvalidData(String),
    #[error("block not found: {0}")]
    BlockNotFound(String),
    #[error("block index out of bounds")]
    IndexOutOfBounds,
}

fn validate_data(block: &Block) -> Result<(), BlockError> {
    match (&block.kind, &block.data) {
        (
            BlockKind::Table | BlockKind::Image | BlockKind::Attachment | BlockKind::Callout,
            BlockData::None,
        ) => return Err(BlockError::DataMismatch),
        (BlockKind::Table, BlockData::Table(table)) => {
            if table.headers.is_empty()
                || table
                    .rows
                    .iter()
                    .any(|row| row.len() != table.headers.len())
            {
                return Err(BlockError::InvalidData(
                    "table rows must match headers".to_owned(),
                ));
            }
        }
        (BlockKind::Image, BlockData::Image(image)) => {
            if image.src.trim().is_empty() {
                return Err(BlockError::InvalidData("image src is empty".to_owned()));
            }
        }
        (BlockKind::Attachment, BlockData::Attachment(attachment)) => {
            if attachment.name.trim().is_empty() || attachment.path.trim().is_empty() {
                return Err(BlockError::InvalidData(
                    "attachment name/path is empty".to_owned(),
                ));
            }
        }
        (BlockKind::Callout, BlockData::Callout(callout)) => {
            if callout.tone.trim().is_empty() {
                return Err(BlockError::InvalidData("callout tone is empty".to_owned()));
            }
        }
        (
            BlockKind::Paragraph
            | BlockKind::Heading1
            | BlockKind::Heading2
            | BlockKind::Quote
            | BlockKind::Bullet
            | BlockKind::Code,
            BlockData::None,
        ) => {}
        _ => return Err(BlockError::DataMismatch),
    }
    Ok(())
}

fn render_table(data: &BlockData) -> String {
    let BlockData::Table(table) = data else {
        return String::new();
    };
    let mut lines = vec![
        format!("| {} |", table.headers.join(" | ")),
        format!(
            "| {} |",
            table
                .headers
                .iter()
                .map(|_| "---")
                .collect::<Vec<_>>()
                .join(" | ")
        ),
    ];
    for row in &table.rows {
        lines.push(format!("| {} |", row.join(" | ")));
    }
    lines.join("\n")
}

fn render_image(data: &BlockData) -> String {
    let BlockData::Image(image) = data else {
        return String::new();
    };
    let mut out = format!("![{}]({})", image.alt, image.src);
    if let Some(caption) = &image.caption {
        out.push_str(&format!("\n\n{caption}"));
    }
    out
}

fn render_attachment(data: &BlockData) -> String {
    let BlockData::Attachment(attachment) = data else {
        return String::new();
    };
    format!("[{}]({})", attachment.name, attachment.path)
}

fn render_callout(data: &BlockData, text: &str) -> String {
    let BlockData::Callout(callout) = data else {
        return String::new();
    };
    format!("> [!{}]\n> {text}", callout.tone)
}

fn validate_block(
    block: &Block,
    depth: usize,
    ids: &mut HashSet<String>,
    total: &mut usize,
) -> Result<(), BlockError> {
    if depth > MAX_DEPTH {
        return Err(BlockError::TooDeep(MAX_DEPTH));
    }
    *total += 1;
    if *total > MAX_BLOCKS {
        return Err(BlockError::TooManyBlocks(MAX_BLOCKS));
    }
    if block.id.trim().is_empty() {
        return Err(BlockError::EmptyId);
    }
    if !ids.insert(block.id.clone()) {
        return Err(BlockError::DuplicateId(block.id.clone()));
    }
    if block.text.chars().count() > MAX_TEXT_CHARS {
        return Err(BlockError::TextTooLong(MAX_TEXT_CHARS));
    }
    if block.marks.len() > MAX_MARKS {
        return Err(BlockError::TooManyMarks(MAX_MARKS));
    }
    if block.kind == BlockKind::Code && !block.marks.is_empty() {
        return Err(BlockError::CodeMarks);
    }
    if block.kind != BlockKind::Bullet && !block.children.is_empty() {
        return Err(BlockError::InvalidChildren);
    }
    validate_data(block)?;
    let chars = block.text.chars().count();
    for mark in &block.marks {
        if mark.start >= mark.end || mark.end > chars {
            return Err(BlockError::InvalidMarkRange);
        }
        if mark.kind == InlineMarkKind::Link && mark.href.as_deref().is_none_or(str::is_empty) {
            return Err(BlockError::MissingHref);
        }
    }
    for child in &block.children {
        validate_block(child, depth + 1, ids, total)?;
    }
    Ok(())
}

fn render_block(block: &Block) -> String {
    let text = render_inline(&block.text, &block.marks);
    let line = match block.kind {
        BlockKind::Paragraph => text,
        BlockKind::Heading1 => format!("# {text}"),
        BlockKind::Heading2 => format!("## {text}"),
        BlockKind::Quote => format!("> {text}"),
        BlockKind::Bullet => format!("- {text}"),
        BlockKind::Code => format!("```\n{}\n```", block.text),
        BlockKind::Table => render_table(&block.data),
        BlockKind::Image => render_image(&block.data),
        BlockKind::Attachment => render_attachment(&block.data),
        BlockKind::Callout => render_callout(&block.data, &text),
    };
    if block.children.is_empty() {
        return line;
    }
    let mut lines = vec![line];
    for child in &block.children {
        for child_line in render_block(child).lines() {
            lines.push(format!("  {child_line}"));
        }
    }
    lines.join("\n")
}

fn render_inline(text: &str, marks: &[InlineMark]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for index in 0..=chars.len() {
        let mut closing: Vec<&InlineMark> = marks.iter().filter(|mark| mark.end == index).collect();
        closing.sort_by_key(|mark| mark.start);
        for mark in closing {
            out.push_str(&close_token(mark));
        }
        if index == chars.len() {
            break;
        }
        let mut opening: Vec<&InlineMark> =
            marks.iter().filter(|mark| mark.start == index).collect();
        opening.sort_by_key(|mark| mark.end);
        for mark in opening {
            out.push_str(open_token(mark));
        }
        out.push(chars[index]);
    }
    out
}

fn open_token(mark: &InlineMark) -> &'static str {
    match mark.kind {
        InlineMarkKind::Bold => "**",
        InlineMarkKind::Italic => "*",
        InlineMarkKind::Code => "`",
        InlineMarkKind::Link => "[",
    }
}

fn close_token(mark: &InlineMark) -> String {
    match mark.kind {
        InlineMarkKind::Bold => "**".to_owned(),
        InlineMarkKind::Italic => "*".to_owned(),
        InlineMarkKind::Code => "`".to_owned(),
        InlineMarkKind::Link => format!("]({})", mark.href.as_deref().unwrap_or("")),
    }
}

/// Parse a small, line-oriented Markdown subset into blocks.
///
/// This intentionally does not reconstruct inline marks or nested lists; the
/// structured schema is the source of truth once a document is stored.
pub fn parse_markdown(markdown: &str) -> BlockDocument {
    let mut blocks = Vec::new();
    let mut code: Option<Vec<&str>> = None;

    let normalized = markdown.replace("\r\n", "\n");
    for line in normalized.split('\n') {
        if let Some(buffer) = code.as_mut() {
            if line.trim() == "```" {
                blocks.push(Block::new(BlockKind::Code, buffer.join("\n")));
                code = None;
            } else {
                buffer.push(line);
            }
            continue;
        }
        if line.trim() == "```" {
            code = Some(Vec::new());
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        if let Some(text) = line.strip_prefix("# ") {
            blocks.push(Block::new(BlockKind::Heading1, text));
        } else if let Some(text) = line.strip_prefix("## ") {
            blocks.push(Block::new(BlockKind::Heading2, text));
        } else if let Some(text) = line.strip_prefix("> ") {
            blocks.push(Block::new(BlockKind::Quote, text));
        } else if let Some(text) = line.strip_prefix("- ") {
            blocks.push(Block::new(BlockKind::Bullet, text));
        } else {
            blocks.push(Block::new(BlockKind::Paragraph, line));
        }
    }
    if let Some(buffer) = code {
        blocks.push(Block::new(BlockKind::Code, buffer.join("\n")));
    }
    BlockDocument::new(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_nested_bullets_and_inline_marks() {
        let child = Block::new(BlockKind::Bullet, "child").with_mark(InlineMark::new(
            0,
            5,
            InlineMarkKind::Bold,
        ));
        let parent = Block::new(BlockKind::Bullet, "parent").with_children(vec![child]);
        let doc = BlockDocument::new(vec![Block::new(BlockKind::Heading1, "Title"), parent]);
        let markdown = doc.render_markdown().expect("render");
        assert!(markdown.contains("# Title"));
        assert!(markdown.contains("- parent"));
        assert!(markdown.contains("  - **child**"));
    }

    #[test]
    fn rejects_duplicate_ids_and_invalid_marks() {
        let a = Block::new(BlockKind::Paragraph, "a").with_id("same");
        let b = Block::new(BlockKind::Paragraph, "b").with_id("same");
        let err = BlockDocument::new(vec![a, b]).validate().expect_err("dup");
        assert_eq!(err, BlockError::DuplicateId("same".to_owned()));

        let bad = Block::new(BlockKind::Paragraph, "abc").with_mark(InlineMark::new(
            0,
            4,
            InlineMarkKind::Bold,
        ));
        assert_eq!(
            BlockDocument::new(vec![bad]).validate().expect_err("range"),
            BlockError::InvalidMarkRange
        );
    }

    #[test]
    fn renders_links_and_code() {
        let link = Block::new(BlockKind::Paragraph, "LiveHub").with_mark(InlineMark::link(
            0,
            7,
            "https://example.test",
        ));
        let code = Block::new(BlockKind::Code, "let x = 1;");
        let markdown = BlockDocument::new(vec![link, code])
            .render_markdown()
            .expect("render");
        assert!(markdown.contains("[LiveHub](https://example.test)"));
        assert!(markdown.contains("```\nlet x = 1;\n```"));
    }

    #[test]
    fn renders_rich_blocks() {
        let table = Block::new(BlockKind::Table, "").with_data(BlockData::Table(TableData {
            headers: vec!["a".to_owned(), "b".to_owned()],
            rows: vec![vec!["1".to_owned(), "2".to_owned()]],
        }));
        let image = Block::new(BlockKind::Image, "").with_data(BlockData::Image(ImageData {
            src: "asset://cover.png".to_owned(),
            alt: "cover".to_owned(),
            caption: Some("caption".to_owned()),
        }));
        let attachment = Block::new(BlockKind::Attachment, "").with_data(BlockData::Attachment(
            AttachmentData {
                name: "spec.pdf".to_owned(),
                path: "vault/spec.pdf".to_owned(),
                mime: Some("application/pdf".to_owned()),
            },
        ));
        let callout =
            Block::new(BlockKind::Callout, "note").with_data(BlockData::Callout(CalloutData {
                tone: "note".to_owned(),
            }));
        let markdown = BlockDocument::new(vec![table, image, attachment, callout])
            .render_markdown()
            .expect("render");
        assert!(markdown.contains("| a | b |"));
        assert!(markdown.contains("![cover](asset://cover.png)"));
        assert!(markdown.contains("[spec.pdf](vault/spec.pdf)"));
        assert!(markdown.contains("> [!note]\n> note"));
    }

    #[test]
    fn rejects_rich_kind_without_data() {
        let invalid = Block::new(BlockKind::Table, "");
        assert_eq!(
            BlockDocument::new(vec![invalid])
                .validate()
                .expect_err("data"),
            BlockError::DataMismatch
        );
    }

    #[test]
    fn parses_markdown_into_stable_blocks() {
        let doc = parse_markdown("# Title\n\nbody\n\n- item\n\n```\ncode\n```");
        assert_eq!(doc.blocks.len(), 4);
        assert_eq!(doc.blocks[0].kind, BlockKind::Heading1);
        assert_eq!(doc.blocks[2].kind, BlockKind::Bullet);
        assert_eq!(doc.blocks[3].kind, BlockKind::Code);
        assert!(doc.blocks.iter().all(|block| !block.id.is_empty()));
        doc.validate().expect("valid");
    }
}
