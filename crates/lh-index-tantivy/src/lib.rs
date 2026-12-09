//! Tantivy full-text adapter with a small CJK bigram tokenizer.
//!
//! The index is derived data: it can always be rebuilt from SQLite. Chinese
//! text is indexed as unigrams + overlapping bigrams, which gives predictable
//! recall without tying P1 to a particular dictionary segmenter. A later phase
//! can swap the tokenizer for jieba/lindera without changing the port.

#![forbid(unsafe_code)]

use lh_domain::{Item, Lifecycle};
use lh_ports::{
    SearchCursor, SearchError, SearchHighlight, SearchHit, SearchIndex, SearchPage, TextRange,
};
use std::cmp::Ordering as CmpOrdering;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use tantivy::collector::{Collector, SegmentCollector};
use tantivy::query::{BooleanQuery, BoostQuery, Occur, PhraseQuery, Query, TermQuery};
use tantivy::schema::{Field, IndexRecordOption, STORED, STRING, Schema, TEXT, Value};
use tantivy::{
    DocAddress, DocId, Index, IndexReader, IndexWriter, Score, SegmentOrdinal, SegmentReader,
    TantivyDocument, Term,
};

const WRITER_MEMORY_BYTES: usize = 50_000_000;
const TITLE_BOOST: f32 = 2.0;
const INDEX_VERSION: u32 = 2;

type BuiltQuery = (Box<dyn Query>, Vec<String>);

#[derive(Clone, Copy)]
struct Fields {
    id: Field,
    title: Field,
    body: Field,
    title_index: Field,
    body_index: Field,
    title_phrase: Field,
    body_phrase: Field,
    lifecycle: Field,
}

pub struct TantivyIndex {
    reader: IndexReader,
    writer: Mutex<IndexWriter>,
    fields: Fields,
    generation: AtomicU64,
}

impl TantivyIndex {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SearchError> {
        let path = path.as_ref();
        fs::create_dir_all(path).map_err(io_error)?;

        let version_path = path.join("index-version");
        let existing_version = fs::read_to_string(&version_path)
            .ok()
            .and_then(|value| value.trim().parse::<u32>().ok());
        if path.join("meta.json").is_file() && existing_version != Some(INDEX_VERSION) {
            // 索引是派生数据；schema/版本变化时丢弃索引，
            // 由 daemon 启动流程从 SQLite 重建。
            fs::remove_dir_all(path).map_err(io_error)?;
            fs::create_dir_all(path).map_err(io_error)?;
        }

        let schema = build_schema();
        let index = if path.join("meta.json").is_file() {
            Index::open_in_dir(path).map_err(tantivy_error)?
        } else {
            Index::create_in_dir(path, schema).map_err(tantivy_error)?
        };
        fs::write(&version_path, INDEX_VERSION.to_string()).map_err(io_error)?;

        let fields = Fields::from_schema(&index.schema())?;
        let writer = index.writer(WRITER_MEMORY_BYTES).map_err(tantivy_error)?;
        let reader = index.reader().map_err(tantivy_error)?;

        Ok(Self {
            reader,
            writer: Mutex::new(writer),
            fields,
            generation: AtomicU64::new(0),
        })
    }

    fn document(&self, item: &Item) -> TantivyDocument {
        let mut doc = TantivyDocument::default();
        doc.add_text(self.fields.id, &item.id);
        doc.add_text(self.fields.title, &item.title);
        doc.add_text(self.fields.body, &item.body);
        doc.add_text(self.fields.title_index, index_text(&item.title));
        doc.add_text(self.fields.body_index, index_text(&item.body));
        doc.add_text(self.fields.title_phrase, phrase_text(&item.title));
        doc.add_text(self.fields.body_phrase, phrase_text(&item.body));
        doc.add_text(self.fields.lifecycle, item.lifecycle.as_str());
        doc
    }

    fn lock_writer(&self) -> Result<std::sync::MutexGuard<'_, IndexWriter>, SearchError> {
        self.writer
            .lock()
            .map_err(|_| SearchError::Backend("tantivy writer lock poisoned".to_owned()))
    }

    fn build_query(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
    ) -> Result<Option<BuiltQuery>, SearchError> {
        let parsed = parse_query(query);
        if parsed.terms.is_empty() && parsed.phrases.is_empty() {
            return Ok(None);
        }

        let mut highlight_terms = parsed.terms.clone();
        for phrase in &parsed.phrases {
            highlight_terms.extend(phrase_terms(phrase));
        }
        dedupe_terms(&mut highlight_terms);

        let mut should = Vec::with_capacity(parsed.terms.len() * 2 + parsed.phrases.len() * 2);
        for term in &parsed.terms {
            let title_term = Term::from_field_text(self.fields.title_index, term);
            should.push((
                Occur::Should,
                Box::new(BoostQuery::new(
                    Box::new(TermQuery::new(title_term, IndexRecordOption::WithFreqs)),
                    TITLE_BOOST,
                )) as Box<dyn Query>,
            ));

            let body_term = Term::from_field_text(self.fields.body_index, term);
            should.push((
                Occur::Should,
                Box::new(TermQuery::new(body_term, IndexRecordOption::WithFreqs)) as Box<dyn Query>,
            ));
        }

        for phrase in &parsed.phrases {
            let tokens = phrase_terms(phrase);
            if tokens.is_empty() {
                continue;
            }
            let title_terms: Vec<Term> = tokens
                .iter()
                .map(|token| Term::from_field_text(self.fields.title_phrase, token))
                .collect();
            should.push((
                Occur::Should,
                Box::new(BoostQuery::new(
                    Box::new(PhraseQuery::new(title_terms)),
                    TITLE_BOOST,
                )) as Box<dyn Query>,
            ));

            let body_terms: Vec<Term> = tokens
                .iter()
                .map(|token| Term::from_field_text(self.fields.body_phrase, token))
                .collect();
            should.push((
                Occur::Should,
                Box::new(PhraseQuery::new(body_terms)) as Box<dyn Query>,
            ));
        }

        let text_query: Box<dyn Query> = Box::new(BooleanQuery::new(should));
        let query: Box<dyn Query> = match lifecycle {
            Some(lifecycle) => {
                let lifecycle_query = TermQuery::new(
                    Term::from_field_text(self.fields.lifecycle, lifecycle.as_str()),
                    IndexRecordOption::Basic,
                );
                Box::new(BooleanQuery::new(vec![
                    (Occur::Must, text_query),
                    (Occur::Must, Box::new(lifecycle_query)),
                ]))
            }
            None => text_query,
        };

        Ok(Some((query, highlight_terms)))
    }

    fn run_search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        offset: usize,
        after: Option<SearchCursor>,
        limit: usize,
    ) -> Result<SearchPage, SearchError> {
        let generation = self.generation.load(Ordering::SeqCst);
        if limit == 0 {
            return Ok(empty_page(offset, limit, generation));
        }

        self.reader.reload().map_err(tantivy_error)?;
        let searcher = self.reader.searcher();
        let Some((query, highlight_terms)) = self.build_query(query, lifecycle)? else {
            return Ok(empty_page(offset, limit, generation));
        };

        let (top_docs, total, has_more) = searcher
            .search(
                query.as_ref(),
                &KeysetCollector {
                    limit,
                    offset,
                    after,
                },
            )
            .map_err(tantivy_error)?;

        let next_cursor = if has_more {
            top_docs.last().map(|(score, address)| SearchCursor {
                generation,
                score: *score,
                segment_ord: address.segment_ord,
                doc_id: address.doc_id,
            })
        } else {
            None
        };

        let mut hits = Vec::with_capacity(top_docs.len());
        for (score, address) in top_docs {
            let doc: TantivyDocument = searcher.doc(address).map_err(tantivy_error)?;
            let id = doc
                .get_first(self.fields.id)
                .and_then(|value| value.as_str())
                .ok_or_else(|| SearchError::InvalidIndex("search hit has no id".to_owned()))?;
            let title = doc
                .get_first(self.fields.title)
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            let body = doc
                .get_first(self.fields.body)
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            hits.push(SearchHit {
                id: id.to_owned(),
                score,
                highlights: build_highlights(&highlight_terms, title, body),
            });
        }

        Ok(SearchPage {
            hits,
            total,
            offset,
            limit,
            has_more,
            generation,
            next_cursor,
        })
    }
}

impl SearchIndex for TantivyIndex {
    fn index_item(&self, item: &Item) -> Result<(), SearchError> {
        let mut writer = self.lock_writer()?;
        writer.delete_term(Term::from_field_text(self.fields.id, &item.id));
        writer
            .add_document(self.document(item))
            .map_err(tantivy_error)?;
        writer.commit().map_err(tantivy_error)?;
        drop(writer);
        self.reader.reload().map_err(tantivy_error)?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn remove_item(&self, id: &str) -> Result<(), SearchError> {
        let mut writer = self.lock_writer()?;
        writer.delete_term(Term::from_field_text(self.fields.id, id));
        writer.commit().map_err(tantivy_error)?;
        drop(writer);
        self.reader.reload().map_err(tantivy_error)?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn rebuild(&self, items: &[Item]) -> Result<(), SearchError> {
        let mut writer = self.lock_writer()?;
        writer.delete_all_documents().map_err(tantivy_error)?;
        for item in items {
            writer
                .add_document(self.document(item))
                .map_err(tantivy_error)?;
        }
        writer.commit().map_err(tantivy_error)?;
        drop(writer);
        self.reader.reload().map_err(tantivy_error)?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        offset: usize,
        limit: usize,
    ) -> Result<SearchPage, SearchError> {
        self.run_search(query, lifecycle, offset, None, limit)
    }

    fn search_after(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        after: SearchCursor,
        limit: usize,
    ) -> Result<SearchPage, SearchError> {
        if after.generation != self.generation() {
            return Err(SearchError::Backend(
                "search index changed; cursor is stale".to_owned(),
            ));
        }
        self.run_search(query, lifecycle, 0, Some(after), limit)
    }

    fn is_empty(&self) -> Result<bool, SearchError> {
        self.reader.reload().map_err(tantivy_error)?;
        Ok(self.reader.searcher().num_docs() == 0)
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

fn empty_page(offset: usize, limit: usize, generation: u64) -> SearchPage {
    SearchPage {
        hits: Vec::new(),
        total: 0,
        offset,
        limit,
        has_more: false,
        generation,
        next_cursor: None,
    }
}

struct KeysetCollector {
    limit: usize,
    offset: usize,
    after: Option<SearchCursor>,
}

impl Collector for KeysetCollector {
    type Fruit = (Vec<(Score, DocAddress)>, usize, bool);
    type Child = KeysetSegmentCollector;

    fn for_segment(
        &self,
        segment_local_id: SegmentOrdinal,
        _segment: &SegmentReader,
    ) -> tantivy::Result<Self::Child> {
        Ok(KeysetSegmentCollector {
            segment_ord: segment_local_id,
            docs: Vec::new(),
        })
    }

    fn requires_scoring(&self) -> bool {
        true
    }

    fn merge_fruits(
        &self,
        segment_fruits: Vec<<Self::Child as SegmentCollector>::Fruit>,
    ) -> tantivy::Result<Self::Fruit> {
        let mut all: Vec<(Score, DocAddress)> = segment_fruits.into_iter().flatten().collect();
        let total = all.len();
        all.sort_by(compare_docs);

        let start = self.after.map_or(0, |cursor| {
            all.partition_point(|(score, address)| !is_after(*score, *address, cursor))
        });
        let skip = start.saturating_add(self.offset);
        let selected: Vec<(Score, DocAddress)> =
            all.into_iter().skip(skip).take(self.limit).collect();
        let has_more = skip.saturating_add(selected.len()) < total;
        Ok((selected, total, has_more))
    }
}

struct KeysetSegmentCollector {
    segment_ord: SegmentOrdinal,
    docs: Vec<(Score, DocId)>,
}

impl SegmentCollector for KeysetSegmentCollector {
    type Fruit = Vec<(Score, DocAddress)>;

    fn collect(&mut self, doc: DocId, score: Score) {
        self.docs.push((score, doc));
    }

    fn harvest(self) -> Self::Fruit {
        self.docs
            .into_iter()
            .map(|(score, doc)| (score, DocAddress::new(self.segment_ord, doc)))
            .collect()
    }
}

fn compare_docs(left: &(Score, DocAddress), right: &(Score, DocAddress)) -> CmpOrdering {
    right
        .0
        .partial_cmp(&left.0)
        .unwrap_or(CmpOrdering::Equal)
        .then_with(|| left.1.segment_ord.cmp(&right.1.segment_ord))
        .then_with(|| left.1.doc_id.cmp(&right.1.doc_id))
}

fn is_after(score: Score, address: DocAddress, cursor: SearchCursor) -> bool {
    compare_docs(
        &(score, address),
        &(
            cursor.score,
            DocAddress::new(cursor.segment_ord, cursor.doc_id),
        ),
    ) == CmpOrdering::Greater
}

fn build_highlights(terms: &[String], title: &str, body: &str) -> Vec<SearchHighlight> {
    let mut highlights = Vec::new();
    if let Some(highlight) = highlight_field("title", title, terms, false) {
        highlights.push(highlight);
    }
    if let Some(highlight) = highlight_field("body", body, terms, true) {
        highlights.push(highlight);
    }
    highlights
}

fn highlight_field(
    field: &str,
    text: &str,
    terms: &[String],
    window: bool,
) -> Option<SearchHighlight> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || terms.is_empty() {
        return None;
    }

    let folded: Vec<char> = chars.iter().map(|ch| fold_ascii(*ch)).collect();
    let matches = find_matches(&folded, terms);
    let (first_start, first_end) = *matches.first()?;
    let (start, end) = if window {
        (
            first_start.saturating_sub(40),
            first_end.saturating_add(80).min(chars.len()),
        )
    } else {
        (0, chars.len())
    };
    if start >= end {
        return None;
    }

    let prefix = start > 0;
    let suffix = end < chars.len();
    let mut snippet = String::new();
    if prefix {
        snippet.push('…');
    }
    let shift = usize::from(prefix);
    snippet.extend(chars[start..end].iter().copied());
    if suffix {
        snippet.push('…');
    }

    let ranges: Vec<TextRange> = matches
        .iter()
        .filter(|(match_start, match_end)| *match_start >= start && *match_end <= end)
        .map(|(match_start, match_end)| TextRange {
            start: *match_start - start + shift,
            end: *match_end - start + shift,
        })
        .collect();
    if ranges.is_empty() {
        return None;
    }

    Some(SearchHighlight {
        field: field.to_owned(),
        snippet,
        ranges,
    })
}

fn find_matches(haystack: &[char], terms: &[String]) -> Vec<(usize, usize)> {
    let mut needles: Vec<Vec<char>> = terms
        .iter()
        .map(|term| term.chars().map(fold_ascii).collect())
        .filter(|needle: &Vec<char>| !needle.is_empty())
        .collect();
    needles.sort_by_key(|needle| std::cmp::Reverse(needle.len()));

    let mut raw = Vec::new();
    for needle in needles {
        if needle.len() > haystack.len() {
            continue;
        }
        for start in 0..=haystack.len() - needle.len() {
            if haystack[start..start + needle.len()] == needle[..] {
                raw.push((start, start + needle.len()));
            }
        }
    }

    raw.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| right.1.cmp(&left.1)));
    let mut selected = Vec::new();
    let mut last_end = 0;
    for (start, end) in raw {
        if start >= last_end {
            selected.push((start, end));
            last_end = end;
        }
    }
    selected
}

fn fold_ascii(ch: char) -> char {
    if ch.is_ascii() {
        ch.to_ascii_lowercase()
    } else {
        ch
    }
}

impl Fields {
    fn from_schema(schema: &Schema) -> Result<Self, SearchError> {
        Ok(Self {
            id: field(schema, "id")?,
            title: field(schema, "title")?,
            body: field(schema, "body")?,
            title_index: field(schema, "title_index")?,
            body_index: field(schema, "body_index")?,
            title_phrase: field(schema, "title_phrase")?,
            body_phrase: field(schema, "body_phrase")?,
            lifecycle: field(schema, "lifecycle")?,
        })
    }
}

fn field(schema: &Schema, name: &str) -> Result<Field, SearchError> {
    schema
        .get_field(name)
        .map_err(|_| SearchError::InvalidIndex(format!("missing field: {name}")))
}

fn build_schema() -> Schema {
    let mut builder = Schema::builder();
    builder.add_text_field("id", STRING | STORED);
    builder.add_text_field("title", STRING | STORED);
    builder.add_text_field("body", STRING | STORED);
    builder.add_text_field("title_index", TEXT);
    builder.add_text_field("body_index", TEXT);
    builder.add_text_field("title_phrase", TEXT);
    builder.add_text_field("body_phrase", TEXT);
    builder.add_text_field("lifecycle", STRING);
    builder.build()
}

/// Index text as lower-cased Latin words plus CJK unigrams and bigrams.
/// Duplicates are preserved so Tantivy can compute term frequencies.
fn index_text(input: &str) -> String {
    tokenize(input, false, true).join(" ")
}

/// Phrase fields use unigrams/Latin words only so positions are contiguous
/// and PhraseQuery can match Chinese phrases.
fn phrase_text(input: &str) -> String {
    tokenize(input, false, false).join(" ")
}

/// Query terms are de-duplicated to avoid artificially inflating scores.
fn query_terms(input: &str) -> Vec<String> {
    tokenize(input, true, true)
}

fn phrase_terms(input: &str) -> Vec<String> {
    tokenize(input, true, false)
}

#[derive(Debug, Default)]
struct ParsedQuery {
    terms: Vec<String>,
    phrases: Vec<String>,
}

fn parse_query(input: &str) -> ParsedQuery {
    let mut parsed = ParsedQuery::default();
    let mut buffer = String::new();
    let mut quoted = false;

    for ch in input.chars() {
        if ch == '"' {
            if quoted {
                if !buffer.trim().is_empty() {
                    parsed.phrases.push(buffer.trim().to_owned());
                }
                buffer.clear();
                quoted = false;
            } else {
                if !buffer.trim().is_empty() {
                    parsed.terms.extend(query_terms(&buffer));
                }
                buffer.clear();
                quoted = true;
            }
        } else if ch.is_whitespace() && !quoted {
            if !buffer.trim().is_empty() {
                parsed.terms.extend(query_terms(&buffer));
            }
            buffer.clear();
        } else {
            buffer.push(ch);
        }
    }

    if !buffer.trim().is_empty() {
        if quoted {
            parsed.phrases.push(buffer.trim().to_owned());
        } else {
            parsed.terms.extend(query_terms(&buffer));
        }
    }

    dedupe_terms(&mut parsed.terms);
    parsed
}

fn dedupe_terms(terms: &mut Vec<String>) {
    let mut seen = HashSet::new();
    terms.retain(|term| seen.insert(term.clone()));
}

fn tokenize(input: &str, dedupe: bool, bigrams: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut cjk = Vec::new();
    let mut latin = String::new();

    for ch in input.chars() {
        if is_cjk(ch) {
            flush_latin(&mut latin, &mut out);
            cjk.push(ch);
        } else if ch.is_alphanumeric() || ch == '_' {
            flush_cjk(&mut cjk, &mut out, bigrams);
            latin.extend(ch.to_lowercase());
        } else {
            flush_cjk(&mut cjk, &mut out, bigrams);
            flush_latin(&mut latin, &mut out);
        }
    }
    flush_cjk(&mut cjk, &mut out, bigrams);
    flush_latin(&mut latin, &mut out);

    if dedupe {
        dedupe_terms(&mut out);
    }
    out
}

fn flush_cjk(cjk: &mut Vec<char>, out: &mut Vec<String>, bigrams: bool) {
    if cjk.is_empty() {
        return;
    }
    for (index, ch) in cjk.iter().enumerate() {
        out.push(ch.to_string());
        if bigrams && let Some(next) = cjk.get(index + 1) {
            out.push(format!("{ch}{next}"));
        }
    }
    cjk.clear();
}

fn flush_latin(latin: &mut String, out: &mut Vec<String>) {
    if !latin.is_empty() {
        out.push(std::mem::take(latin));
    }
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3040..=0x30ff      // 日文假名
            | 0x3400..=0x4dbf // 中日韩扩展 A
            | 0x4e00..=0x9fff // 中日韩统一表意文字
            | 0xac00..=0xd7af // 韩文音节
            | 0xf900..=0xfaff // 兼容表意文字
    )
}

fn io_error(error: std::io::Error) -> SearchError {
    SearchError::Backend(error.to_string())
}

fn tantivy_error(error: tantivy::TantivyError) -> SearchError {
    SearchError::Backend(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn item(id: &str, title: &str, body: &str, lifecycle: Lifecycle) -> Item {
        Item {
            id: id.to_owned(),
            title: title.to_owned(),
            body: body.to_owned(),
            created_at: "2026-12-09T07:00:00Z".to_owned(),
            updated_at: "2026-12-09T07:00:00Z".to_owned(),
            version: 1,
            lifecycle,
        }
    }

    #[test]
    fn tokenizes_chinese_as_unigrams_and_bigrams() {
        let tokens = tokenize("本地优先", false, true);
        assert!(tokens.contains(&"本".to_owned()));
        assert!(tokens.contains(&"本地".to_owned()));
        assert!(tokens.contains(&"地优".to_owned()));
        assert!(tokens.contains(&"优先".to_owned()));
    }

    #[test]
    fn tokenizes_mixed_latin_and_chinese() {
        let tokens = tokenize("LiveHub 中文", true, true);
        assert!(tokens.contains(&"livehub".to_owned()));
        assert!(tokens.contains(&"中文".to_owned()));
    }

    #[test]
    fn phrase_query_requires_adjacent_tokens() {
        let dir = tempdir().expect("temp dir");
        let index = TantivyIndex::open(dir.path().join("search")).expect("open index");
        index
            .rebuild(&[
                item("a", "本地优先信息", "连续的短语", Lifecycle::Active),
                item("b", "本地 的 优先", "中间有别的字", Lifecycle::Active),
            ])
            .expect("rebuild");

        let phrase = index
            .search("\"本地优先\"", None, 0, 10)
            .expect("phrase search");
        assert_eq!(phrase.hits.len(), 1);
        assert_eq!(phrase.hits[0].id, "a");

        let loose = index.search("本地优先", None, 0, 10).expect("loose search");
        assert_eq!(loose.hits.len(), 2);
    }

    #[test]
    fn generation_advances_on_writes() {
        let dir = tempdir().expect("temp dir");
        let index = TantivyIndex::open(dir.path().join("search")).expect("open index");
        assert_eq!(index.generation(), 0);
        index
            .rebuild(&[item("a", "one", "body", Lifecycle::Active)])
            .expect("rebuild");
        assert_eq!(index.generation(), 1);
        index
            .index_item(&item("a", "two", "body", Lifecycle::Active))
            .expect("index");
        assert_eq!(index.generation(), 2);
    }

    #[test]
    fn paginates_and_highlights_matches() {
        let dir = tempdir().expect("temp dir");
        let index = TantivyIndex::open(dir.path().join("search")).expect("open index");
        index
            .rebuild(&[
                item("a", "中文标题 A", "正文也包含中文", Lifecycle::Active),
                item("b", "中文标题 B", "另一段中文正文", Lifecycle::Active),
                item("c", "中文标题 C", "第三段中文正文", Lifecycle::Active),
            ])
            .expect("rebuild");

        let first = index.search("中文", None, 0, 1).expect("page 1");
        assert_eq!(first.total, 3);
        assert_eq!(first.hits.len(), 1);
        assert!(first.has_more);
        assert!(
            first.hits[0]
                .highlights
                .iter()
                .any(|highlight| highlight.field == "title")
        );

        let cursor = first.next_cursor.expect("next cursor");
        let second = index.search_after("中文", None, cursor, 1).expect("page 2");
        assert_eq!(second.hits.len(), 1);
        assert_ne!(first.hits[0].id, second.hits[0].id);
        assert_eq!(second.offset, 0);
    }

    #[test]
    fn indexes_searches_and_filters_lifecycle() {
        let dir = tempdir().expect("temp dir");
        let index = TantivyIndex::open(dir.path().join("search")).expect("open index");
        index
            .rebuild(&[
                item(
                    "a",
                    "本地优先信息中心",
                    "支持中文搜索与审计",
                    Lifecycle::Active,
                ),
                item(
                    "b",
                    "Archived note",
                    "LiveHub event journal",
                    Lifecycle::Archived,
                ),
            ])
            .expect("rebuild");

        let page = index
            .search("中文", Some(Lifecycle::Active), 0, 10)
            .expect("search chinese");
        assert_eq!(page.hits.len(), 1);
        assert_eq!(page.hits[0].id, "a");
        assert!(!page.hits[0].highlights.is_empty());
        assert!(page.hits[0].highlights.iter().any(|highlight| {
            highlight.field == "body"
                && highlight.ranges.iter().any(|range| range.end > range.start)
        }));

        let page = index.search("LiveHub", None, 0, 10).expect("search latin");
        assert_eq!(page.hits.len(), 1);
    }
}
