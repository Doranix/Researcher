use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::bible::{
    parse_reference, BookFile, VerseRange, VerseRef, VerseSearchHit,
};
use crate::error::CoreResult;
use crate::topic::{RelatedTopic, Topic, TopicSearchHit, TopicSummary};

const INDEX_SCHEMA_VERSION: &str = "1";

pub struct SearchIndex {
    conn: Connection,
}

impl SearchIndex {
    pub fn open(db_path: &Path) -> CoreResult<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )?;

        let mut idx = Self { conn };
        idx.ensure_schema()?;
        Ok(idx)
    }

    fn ensure_schema(&mut self) -> CoreResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )?;

        let current_ver: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'schema_version'",
                [],
                |r| r.get(0),
            )
            .ok();

        if current_ver.as_deref() != Some(INDEX_SCHEMA_VERSION) {
            self.conn.execute_batch(
                "DROP TABLE IF EXISTS bible_verses_fts;
                 DROP TABLE IF EXISTS bible_verses;
                 DROP TABLE IF EXISTS indexed_translations;
                 DROP TABLE IF EXISTS topics_fts;
                 DROP TABLE IF EXISTS topic_verse_links;
                 DROP TABLE IF EXISTS topics;

                 CREATE TABLE indexed_translations (
                     translation_id TEXT PRIMARY KEY,
                     verses_count INTEGER NOT NULL
                 );

                 CREATE TABLE bible_verses (
                     translation_id TEXT NOT NULL,
                     book INTEGER NOT NULL,
                     chapter INTEGER NOT NULL,
                     verse INTEGER NOT NULL,
                     text TEXT NOT NULL,
                     PRIMARY KEY (translation_id, book, chapter, verse)
                 );

                 CREATE VIRTUAL TABLE bible_verses_fts USING fts5(
                     translation_id UNINDEXED,
                     book UNINDEXED,
                     chapter UNINDEXED,
                     verse UNINDEXED,
                     text_orig UNINDEXED,
                     text_norm,
                     tokenize = 'unicode61'
                 );

                 CREATE TABLE topics (
                     id TEXT PRIMARY KEY,
                     filename TEXT NOT NULL,
                     title TEXT NOT NULL,
                     excerpt TEXT NOT NULL,
                     updated_at TEXT NOT NULL,
                     verse_count INTEGER NOT NULL
                 );

                 CREATE VIRTUAL TABLE topics_fts USING fts5(
                     topic_id UNINDEXED,
                     title_norm,
                     body_norm,
                     tokenize = 'unicode61'
                 );

                 CREATE TABLE topic_verse_links (
                     topic_id TEXT NOT NULL,
                     book INTEGER NOT NULL,
                     chapter INTEGER NOT NULL,
                     verse INTEGER NOT NULL,
                     PRIMARY KEY (topic_id, book, chapter, verse)
                 );

                 CREATE INDEX idx_tvl_verse ON topic_verse_links (book, chapter, verse);
                 CREATE INDEX idx_tvl_topic ON topic_verse_links (topic_id);",
            )?;
            self.conn.execute(
                "INSERT OR REPLACE INTO meta (key, value) VALUES ('schema_version', ?1)",
                params![INDEX_SCHEMA_VERSION],
            )?;
        }

        Ok(())
    }

    pub fn is_translation_indexed(&self, translation_id: &str) -> CoreResult<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM indexed_translations WHERE translation_id = ?1",
            params![translation_id],
            |r| r.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn index_translation_books(
        &mut self,
        translation_id: &str,
        books: &[BookFile],
    ) -> CoreResult<usize> {
        let tx = self.conn.transaction()?;

        tx.execute(
            "DELETE FROM bible_verses WHERE translation_id = ?1",
            params![translation_id],
        )?;
        tx.execute(
            "DELETE FROM bible_verses_fts WHERE translation_id = ?1",
            params![translation_id],
        )?;

        let mut total = 0usize;
        {
            let mut ins_v = tx.prepare(
                "INSERT OR REPLACE INTO bible_verses (translation_id, book, chapter, verse, text)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            let mut ins_fts = tx.prepare(
                "INSERT INTO bible_verses_fts (translation_id, book, chapter, verse, text_orig, text_norm)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;

            for book in books {
                for ch in &book.chapters {
                    for v in &ch.verses {
                        let norm = normalize_search_text(&v.text);
                        ins_v.execute(params![
                            translation_id,
                            book.book_number as i64,
                            ch.chapter as i64,
                            v.verse as i64,
                            &v.text
                        ])?;
                        ins_fts.execute(params![
                            translation_id,
                            book.book_number as i64,
                            ch.chapter as i64,
                            v.verse as i64,
                            &v.text,
                            &norm
                        ])?;
                        total += 1;
                    }
                }
            }
        }

        tx.execute(
            "INSERT OR REPLACE INTO indexed_translations (translation_id, verses_count) VALUES (?1, ?2)",
            params![translation_id, total as i64],
        )?;
        tx.commit()?;
        Ok(total)
    }

    pub fn clear_topics(&mut self) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM topics", [])?;
        tx.execute("DELETE FROM topics_fts", [])?;
        tx.execute("DELETE FROM topic_verse_links", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn upsert_topic(&mut self, topic: &Topic, filename: &str) -> CoreResult<()> {
        let id_str = topic.id.to_string();
        let verses = topic.referenced_verses();
        let excerpt = topic.preview_excerpt(140);
        let body = topic.plain_text_body();
        let title_norm = normalize_search_text(&topic.title);
        let body_norm = normalize_search_text(&body);
        let updated_str = topic.updated_at.to_rfc3339();

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO topics (id, filename, title, excerpt, updated_at, verse_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                &id_str,
                filename,
                &topic.title,
                &excerpt,
                &updated_str,
                verses.len() as i64
            ],
        )?;
        tx.execute("DELETE FROM topics_fts WHERE topic_id = ?1", params![&id_str])?;
        tx.execute(
            "INSERT INTO topics_fts (topic_id, title_norm, body_norm) VALUES (?1, ?2, ?3)",
            params![&id_str, &title_norm, &body_norm],
        )?;

        tx.execute(
            "DELETE FROM topic_verse_links WHERE topic_id = ?1",
            params![&id_str],
        )?;
        {
            let mut ins_link = tx.prepare(
                "INSERT OR IGNORE INTO topic_verse_links (topic_id, book, chapter, verse)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for v in verses {
                ins_link.execute(params![
                    &id_str,
                    v.book as i64,
                    v.chapter as i64,
                    v.verse as i64
                ])?;
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub fn upsert_topics_batch(&mut self, items: &[(Topic, String)]) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM topics", [])?;
        tx.execute("DELETE FROM topics_fts", [])?;
        tx.execute("DELETE FROM topic_verse_links", [])?;

        {
            let mut ins_t = tx.prepare(
                "INSERT OR REPLACE INTO topics (id, filename, title, excerpt, updated_at, verse_count)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            let mut ins_fts = tx.prepare(
                "INSERT INTO topics_fts (topic_id, title_norm, body_norm) VALUES (?1, ?2, ?3)",
            )?;
            let mut ins_link = tx.prepare(
                "INSERT OR IGNORE INTO topic_verse_links (topic_id, book, chapter, verse)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;

            for (topic, filename) in items {
                let id_str = topic.id.to_string();
                let verses = topic.referenced_verses();
                let excerpt = topic.preview_excerpt(140);
                let body = topic.plain_text_body();
                let title_norm = normalize_search_text(&topic.title);
                let body_norm = normalize_search_text(&body);
                let updated_str = topic.updated_at.to_rfc3339();

                ins_t.execute(params![
                    &id_str,
                    filename,
                    &topic.title,
                    &excerpt,
                    &updated_str,
                    verses.len() as i64
                ])?;
                ins_fts.execute(params![&id_str, &title_norm, &body_norm])?;
                for v in verses {
                    ins_link.execute(params![
                        &id_str,
                        v.book as i64,
                        v.chapter as i64,
                        v.verse as i64
                    ])?;
                }
            }
        }

        tx.commit()?;
        Ok(())
    }

    pub fn delete_topic(&mut self, id: Uuid) -> CoreResult<()> {
        let id_str = id.to_string();
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM topics WHERE id = ?1", params![&id_str])?;
        tx.execute("DELETE FROM topics_fts WHERE topic_id = ?1", params![&id_str])?;
        tx.execute(
            "DELETE FROM topic_verse_links WHERE topic_id = ?1",
            params![&id_str],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn topic_filename_by_id(&self, id: Uuid) -> CoreResult<Option<String>> {
        let res = self.conn.query_row(
            "SELECT filename FROM topics WHERE id = ?1",
            params![id.to_string()],
            |r| r.get::<_, String>(0),
        );
        match res {
            Ok(name) => Ok(Some(name)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn list_topics(&self) -> CoreResult<Vec<TopicSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, excerpt, updated_at, verse_count
             FROM topics
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], map_topic_summary)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn search_topics(&self, query: &str, limit: usize) -> CoreResult<Vec<TopicSearchHit>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(self
                .list_topics()?
                .into_iter()
                .take(limit)
                .map(|summary| TopicSearchHit {
                    summary,
                    match_reason: String::new(),
                })
                .collect());
        }

        let mut hits: Vec<TopicSearchHit> = Vec::new();
        let mut seen: HashSet<Uuid> = HashSet::new();

        // 1. If query looks like a Bible verse reference, surface linked topics first
        if let Some(range) = parse_reference(trimmed) {
            for summary in self.topics_for_range(range)? {
                if seen.insert(summary.id) {
                    hits.push(TopicSearchHit {
                        summary,
                        match_reason: format!("Згадано {}", range.short_label_uk()),
                    });
                }
            }
        }

        // 2. FTS5 search on normalized title + body (title weighted higher via bm25)
        if let Some(fts_q) = build_fts_query(trimmed) {
            let mut stmt = self.conn.prepare(
                "SELECT t.id, t.title, t.excerpt, t.updated_at, t.verse_count
                 FROM topics_fts f
                 JOIN topics t ON t.id = f.topic_id
                 WHERE topics_fts MATCH ?1
                 ORDER BY bm25(topics_fts, 10.0, 1.0), t.updated_at DESC
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![&fts_q, limit as i64], map_topic_summary)?;
            for row in rows {
                let summary = row?;
                if seen.insert(summary.id) {
                    hits.push(TopicSearchHit {
                        summary,
                        match_reason: "Збіг у тексті".to_string(),
                    });
                }
            }
        }

        hits.truncate(limit);
        Ok(hits)
    }

    pub fn search_verses(
        &self,
        translation_id: &str,
        query: &str,
        limit: usize,
    ) -> CoreResult<Vec<VerseSearchHit>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }

        let mut results: Vec<VerseSearchHit> = Vec::new();
        let mut seen: HashSet<VerseRef> = HashSet::new();

        // 1. Direct verse reference lookup (e.g., "Ів 3:16" or "Бт 1:1-3")
        if let Some(range) = parse_reference(trimmed) {
            let mut stmt = self.conn.prepare(
                "SELECT book, chapter, verse, text
                 FROM bible_verses
                 WHERE translation_id = ?1 AND book = ?2 AND chapter = ?3 AND verse BETWEEN ?4 AND ?5
                 ORDER BY verse",
            )?;
            let rows = stmt.query_map(
                params![
                    translation_id,
                    range.book as i64,
                    range.chapter as i64,
                    range.start_verse as i64,
                    range.end_verse as i64
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)? as u8,
                        r.get::<_, i64>(1)? as u16,
                        r.get::<_, i64>(2)? as u16,
                        r.get::<_, String>(3)?,
                    ))
                },
            )?;
            for row in rows {
                let (b, c, v, text) = row?;
                let vref = VerseRef::new(b, c, v);
                if seen.insert(vref) {
                    results.push(VerseSearchHit {
                        translation_id: translation_id.to_string(),
                        verse_ref: vref,
                        snippet: text.clone(),
                        text,
                    });
                }
            }
        }

        // 2. Full-text FTS5 phrase/word search ("фраза з пам'яті → вірш")
        if results.len() < limit {
            let fts_queries: Vec<String> = [build_fts_query(trimmed), build_fts_or_query(trimmed)]
                .into_iter()
                .flatten()
                .collect();

            for (attempt, fts_q) in fts_queries.iter().enumerate() {
                // Only fall back to relaxed OR search if strict AND returned nothing
                if attempt > 0 && !results.is_empty() {
                    break;
                }
                let rem = (limit - results.len()) as i64;
                if rem <= 0 {
                    break;
                }
                let mut stmt = self.conn.prepare(
                    "SELECT book, chapter, verse, text_orig
                     FROM bible_verses_fts
                     WHERE translation_id = ?1 AND text_norm MATCH ?2
                     ORDER BY bm25(bible_verses_fts), book, chapter, verse
                     LIMIT ?3",
                )?;
                let rows = stmt.query_map(params![translation_id, fts_q, rem], |r| {
                    Ok((
                        r.get::<_, i64>(0)? as u8,
                        r.get::<_, i64>(1)? as u16,
                        r.get::<_, i64>(2)? as u16,
                        r.get::<_, String>(3)?,
                    ))
                })?;
                for row in rows {
                    let (b, c, v, text) = row?;
                    let vref = VerseRef::new(b, c, v);
                    if seen.insert(vref) {
                        results.push(VerseSearchHit {
                            translation_id: translation_id.to_string(),
                            verse_ref: vref,
                            snippet: text.clone(),
                            text,
                        });
                    }
                }
            }
        }

        Ok(results)
    }

    pub fn topics_for_verse(&self, vref: VerseRef) -> CoreResult<Vec<TopicSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.title, t.excerpt, t.updated_at, t.verse_count
             FROM topic_verse_links l
             JOIN topics t ON t.id = l.topic_id
             WHERE l.book = ?1 AND l.chapter = ?2 AND l.verse = ?3
             ORDER BY t.updated_at DESC",
        )?;
        let rows = stmt.query_map(
            params![vref.book as i64, vref.chapter as i64, vref.verse as i64],
            map_topic_summary,
        )?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn topics_for_range(&self, range: VerseRange) -> CoreResult<Vec<TopicSummary>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT t.id, t.title, t.excerpt, t.updated_at, t.verse_count
             FROM topic_verse_links l
             JOIN topics t ON t.id = l.topic_id
             WHERE l.book = ?1 AND l.chapter = ?2 AND l.verse BETWEEN ?3 AND ?4
             ORDER BY t.updated_at DESC",
        )?;
        let rows = stmt.query_map(
            params![
                range.book as i64,
                range.chapter as i64,
                range.start_verse as i64,
                range.end_verse as i64
            ],
            map_topic_summary,
        )?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn topics_for_chapter(
        &self,
        book: u8,
        chapter: u16,
    ) -> CoreResult<HashMap<u16, Vec<TopicSummary>>> {
        let mut stmt = self.conn.prepare(
            "SELECT l.verse, t.id, t.title, t.excerpt, t.updated_at, t.verse_count
             FROM topic_verse_links l
             JOIN topics t ON t.id = l.topic_id
             WHERE l.book = ?1 AND l.chapter = ?2
             ORDER BY l.verse, t.updated_at DESC",
        )?;
        let rows = stmt.query_map(params![book as i64, chapter as i64], |r| {
            let verse = r.get::<_, i64>(0)? as u16;
            let id_str: String = r.get(1)?;
            let title: String = r.get(2)?;
            let excerpt: String = r.get(3)?;
            let updated_str: String = r.get(4)?;
            let verse_count = r.get::<_, i64>(5)? as usize;
            let summary = TopicSummary {
                id: Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::nil()),
                title,
                excerpt,
                updated_at: DateTime::parse_from_rfc3339(&updated_str)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
                verse_count,
            };
            Ok((verse, summary))
        })?;

        let mut map: HashMap<u16, Vec<TopicSummary>> = HashMap::new();
        for row in rows {
            let (verse, summary) = row?;
            map.entry(verse).or_default().push(summary);
        }
        Ok(map)
    }

    pub fn related_topics(&self, topic_id: Uuid) -> CoreResult<Vec<RelatedTopic>> {
        let mut stmt = self.conn.prepare(
            "SELECT l2.topic_id, l2.book, l2.chapter, l2.verse, t.title, t.excerpt, t.updated_at, t.verse_count
             FROM topic_verse_links l1
             JOIN topic_verse_links l2
               ON l1.book = l2.book AND l1.chapter = l2.chapter AND l1.verse = l2.verse
               AND l2.topic_id != l1.topic_id
             JOIN topics t ON t.id = l2.topic_id
             WHERE l1.topic_id = ?1
             ORDER BY l2.topic_id, l2.book, l2.chapter, l2.verse",
        )?;

        let rows = stmt.query_map(params![topic_id.to_string()], |r| {
            let other_id_str: String = r.get(0)?;
            let book = r.get::<_, i64>(1)? as u8;
            let chapter = r.get::<_, i64>(2)? as u16;
            let verse = r.get::<_, i64>(3)? as u16;
            let title: String = r.get(4)?;
            let excerpt: String = r.get(5)?;
            let updated_str: String = r.get(6)?;
            let verse_count = r.get::<_, i64>(7)? as usize;
            Ok((
                Uuid::parse_str(&other_id_str).unwrap_or_else(|_| Uuid::nil()),
                VerseRef::new(book, chapter, verse),
                title,
                excerpt,
                DateTime::parse_from_rfc3339(&updated_str)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
                verse_count,
            ))
        })?;

        let mut grouped: BTreeMap<Uuid, RelatedTopic> = BTreeMap::new();
        for row in rows {
            let (other_id, vref, title, excerpt, updated_at, verse_count) = row?;
            grouped
                .entry(other_id)
                .or_insert_with(|| RelatedTopic {
                    summary: TopicSummary {
                        id: other_id,
                        title,
                        excerpt,
                        updated_at,
                        verse_count,
                    },
                    shared_verses: Vec::new(),
                })
                .shared_verses
                .push(vref);
        }

        let mut out: Vec<RelatedTopic> = grouped.into_values().collect();
        out.sort_by(|a, b| {
            b.shared_verses
                .len()
                .cmp(&a.shared_verses.len())
                .then_with(|| b.summary.updated_at.cmp(&a.summary.updated_at))
        });
        Ok(out)
    }
}

fn map_topic_summary(r: &rusqlite::Row<'_>) -> rusqlite::Result<TopicSummary> {
    let id_str: String = r.get(0)?;
    let title: String = r.get(1)?;
    let excerpt: String = r.get(2)?;
    let updated_str: String = r.get(3)?;
    let verse_count = r.get::<_, i64>(4)? as usize;
    Ok(TopicSummary {
        id: Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::nil()),
        title,
        excerpt,
        updated_at: DateTime::parse_from_rfc3339(&updated_str)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
        verse_count,
    })
}

/// Lowercases Unicode text (proper Ukrainian Є/І/Ї/Ґ support) and strips combining accent marks.
pub fn normalize_search_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        // Strip combining acute accent (U+0301) and other combining diacritics used for stress marks
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        let mapped = match ch {
            '’' | 'ʼ' | '`' => '\'',
            other => other,
        };
        for lc in mapped.to_lowercase() {
            out.push(lc);
        }
    }
    out
}

/// Builds a safe FTS5 prefix-AND query from user input.
pub fn build_fts_query(raw: &str) -> Option<String> {
    let terms = extract_fts_terms(raw);
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

/// Builds a relaxed FTS5 prefix-OR query for fuzzy recall when strict AND returns 0 results.
pub fn build_fts_or_query(raw: &str) -> Option<String> {
    let terms = extract_fts_terms(raw);
    if terms.len() < 2 {
        None
    } else {
        Some(terms.join(" OR "))
    }
}

fn extract_fts_terms(raw: &str) -> Vec<String> {
    let norm = normalize_search_text(raw);
    let mut terms = Vec::new();
    let mut current = String::new();

    for ch in norm.chars() {
        if ch.is_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            terms.push(format!("\"{}\"*", current));
            current.clear();
        }
    }
    if !current.is_empty() {
        terms.push(format!("\"{}\"*", current));
    }
    terms
}
