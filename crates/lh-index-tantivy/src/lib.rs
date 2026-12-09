//! Tantivy full-text adapter with a small CJK bigram tokenizer.
//!
//! The index is derived data: it can always be rebuilt from SQLite. Chinese
//! text is indexed as unigrams + overlapping bigrams, which gives predictable
//! recall without tying P1 to a particular dictionary segmenter. A later phase
//! can swap the tokenizer for jieba/lindera without changing the port.

#![forbid(unsafe_code)]

use lh_domain::{Item, Lifecycle};
use lh_ports::{SearchError, SearchHit, SearchIndex};
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, BoostQuery, Occur, Query, TermQuery};
use tantivy::schema::{Field, IndexRecordOption, STORED, STRING, Schema, TEXT, Value};
use tantivy::{Index, IndexReader, IndexWriter, TantivyDocument, Term};

const WRITER_MEMORY_BYTES: usize = 50_000_000;
const TITLE_BOOST: f32 = 2.0;

#[derive(Clone, Copy)]
struct Fields {
    id: Field,
    title: Field,
    body: Field,
    title_index: Field,
    body_index: Field,
    lifecycle: Field,
}

pub struct TantivyIndex {
    reader: IndexReader,
    writer: Mutex<IndexWriter>,
    fields: Fields,
}

impl TantivyIndex {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SearchError> {
        let path = path.as_ref();
        fs::create_dir_all(path).map_err(io_error)?;

        let schema = build_schema();
        let index = if path.join("meta.json").is_file() {
            Index::open_in_dir(path).map_err(tantivy_error)?
        } else {
            Index::create_in_dir(path, schema).map_err(tantivy_error)?
        };

        let fields = Fields::from_schema(&index.schema())?;
        let writer = index.writer(WRITER_MEMORY_BYTES).map_err(tantivy_error)?;
        let reader = index.reader().map_err(tantivy_error)?;

        Ok(Self {
            reader,
            writer: Mutex::new(writer),
            fields,
        })
    }

    fn document(&self, item: &Item) -> TantivyDocument {
        let mut doc = TantivyDocument::default();
        doc.add_text(self.fields.id, &item.id);
        doc.add_text(self.fields.title, &item.title);
        doc.add_text(self.fields.body, &item.body);
        doc.add_text(self.fields.title_index, index_text(&item.title));
        doc.add_text(self.fields.body_index, index_text(&item.body));
        doc.add_text(self.fields.lifecycle, item.lifecycle.as_str());
        doc
    }

    fn lock_writer(&self) -> Result<std::sync::MutexGuard<'_, IndexWriter>, SearchError> {
        self.writer
            .lock()
            .map_err(|_| SearchError::Backend("tantivy writer lock poisoned".to_owned()))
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
        Ok(())
    }

    fn remove_item(&self, id: &str) -> Result<(), SearchError> {
        let mut writer = self.lock_writer()?;
        writer.delete_term(Term::from_field_text(self.fields.id, id));
        writer.commit().map_err(tantivy_error)?;
        drop(writer);
        self.reader.reload().map_err(tantivy_error)?;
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
        Ok(())
    }

    fn search(
        &self,
        query: &str,
        lifecycle: Option<Lifecycle>,
        limit: usize,
    ) -> Result<Vec<SearchHit>, SearchError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        self.reader.reload().map_err(tantivy_error)?;
        let searcher = self.reader.searcher();
        let terms = query_terms(query);
        if terms.is_empty() {
            return Ok(Vec::new());
        }

        let mut should = Vec::with_capacity(terms.len() * 2);
        for term in &terms {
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

        let top_docs = searcher
            .search(query.as_ref(), &TopDocs::with_limit(limit).order_by_score())
            .map_err(tantivy_error)?;

        let mut hits = Vec::with_capacity(top_docs.len());
        for (score, address) in top_docs {
            let doc: TantivyDocument = searcher.doc(address).map_err(tantivy_error)?;
            let id = doc
                .get_first(self.fields.id)
                .and_then(|value| value.as_str())
                .ok_or_else(|| SearchError::InvalidIndex("search hit has no id".to_owned()))?;
            hits.push(SearchHit {
                id: id.to_owned(),
                score,
            });
        }
        Ok(hits)
    }

    fn is_empty(&self) -> Result<bool, SearchError> {
        self.reader.reload().map_err(tantivy_error)?;
        Ok(self.reader.searcher().num_docs() == 0)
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
    builder.add_text_field("lifecycle", STRING);
    builder.build()
}

/// Index text as lower-cased Latin words plus CJK unigrams and bigrams.
/// Duplicates are preserved so Tantivy can compute term frequencies.
fn index_text(input: &str) -> String {
    tokenize(input, false).join(" ")
}

/// Query terms are de-duplicated to avoid artificially inflating scores.
fn query_terms(input: &str) -> Vec<String> {
    tokenize(input, true)
}

fn tokenize(input: &str, dedupe: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut cjk = Vec::new();
    let mut latin = String::new();

    for ch in input.chars() {
        if is_cjk(ch) {
            flush_latin(&mut latin, &mut out);
            cjk.push(ch);
        } else if ch.is_alphanumeric() || ch == '_' {
            flush_cjk(&mut cjk, &mut out);
            latin.extend(ch.to_lowercase());
        } else {
            flush_cjk(&mut cjk, &mut out);
            flush_latin(&mut latin, &mut out);
        }
    }
    flush_cjk(&mut cjk, &mut out);
    flush_latin(&mut latin, &mut out);

    if dedupe {
        let mut seen = HashSet::new();
        out.retain(|token| seen.insert(token.clone()));
    }
    out
}

fn flush_cjk(cjk: &mut Vec<char>, out: &mut Vec<String>) {
    if cjk.is_empty() {
        return;
    }
    for (index, ch) in cjk.iter().enumerate() {
        out.push(ch.to_string());
        if let Some(next) = cjk.get(index + 1) {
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
        let tokens = tokenize("本地优先", false);
        assert!(tokens.contains(&"本".to_owned()));
        assert!(tokens.contains(&"本地".to_owned()));
        assert!(tokens.contains(&"地优".to_owned()));
        assert!(tokens.contains(&"优先".to_owned()));
    }

    #[test]
    fn tokenizes_mixed_latin_and_chinese() {
        let tokens = tokenize("LiveHub 中文", true);
        assert!(tokens.contains(&"livehub".to_owned()));
        assert!(tokens.contains(&"中文".to_owned()));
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

        let hits = index
            .search("中文", Some(Lifecycle::Active), 10)
            .expect("search chinese");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "a");

        let hits = index.search("LiveHub", None, 10).expect("search latin");
        assert_eq!(hits.len(), 1);
    }
}
