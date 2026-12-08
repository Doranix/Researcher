use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use rand::seq::SliceRandom;
use uuid::Uuid;

use crate::bible::{
    book_meta, BookFile, ChapterData, TranslationManifest, VerseData, VerseRange, VerseRef,
    VerseSearchHit,
};
use crate::error::{CoreError, CoreResult};
use crate::index::SearchIndex;
use crate::topic::markdown::ensure_valid_topic;
use crate::topic::{
    parse_topic_markdown, serialize_topic_markdown, topic_filename, RelatedTopic, SaveOptions,
    SaveOutcome, Topic, TopicRevision, TopicSearchHit, TopicSummary,
};

const AUTO_SNAPSHOT_INTERVAL_MINUTES: i64 = 10;

pub struct Vault {
    root: PathBuf,
    translations: Vec<TranslationManifest>,
    book_cache: HashMap<(String, u8), BookFile>,
    index: SearchIndex,
}

impl Vault {
    pub fn open(root: impl AsRef<Path>) -> CoreResult<Self> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("topics"))?;
        fs::create_dir_all(root.join("assets"))?;
        fs::create_dir_all(root.join("history"))?;
        fs::create_dir_all(root.join("bibles"))?;
        fs::create_dir_all(root.join(".cache"))?;

        let index = SearchIndex::open(&root.join(".cache").join("index.sqlite"))?;

        let mut vault = Self {
            root,
            translations: Vec::new(),
            book_cache: HashMap::new(),
            index,
        };

        vault.reload_translations_and_sync_index()?;
        Ok(vault)
    }

    pub fn root_dir(&self) -> &Path {
        &self.root
    }

    pub fn assets_dir(&self) -> PathBuf {
        self.root.join("assets")
    }

    pub fn resolve_asset_path(&self, rel_path: &str) -> PathBuf {
        self.root.join(rel_path)
    }

    pub fn translations(&self) -> &[TranslationManifest] {
        &self.translations
    }

    pub fn default_translation_id(&self) -> Option<&str> {
        self.translations.first().map(|t| t.id.as_str())
    }

    /// Scans `vault/bibles/` for translations, ensures they are indexed in SQLite FTS5,
    /// and synchronizes all Markdown topics from `vault/topics/`.
    pub fn reload_translations_and_sync_index(&mut self) -> CoreResult<()> {
        self.translations.clear();
        self.book_cache.clear();

        let bibles_dir = self.root.join("bibles");
        if bibles_dir.exists() {
            let mut entries: Vec<PathBuf> = fs::read_dir(&bibles_dir)?
                .filter_map(|e| e.ok().map(|de| de.path()))
                .filter(|p| p.is_dir())
                .collect();
            entries.sort();

            for dir in entries {
                let mf_path = dir.join("manifest.json");
                if !mf_path.exists() {
                    continue;
                }
                let raw = fs::read_to_string(&mf_path)?;
                let manifest: TranslationManifest = serde_json::from_str(&raw)?;
                if !self.index.is_translation_indexed(&manifest.id)? {
                    let books = self.load_all_books_from_disk(&manifest.id)?;
                    self.index.index_translation_books(&manifest.id, &books)?;
                }
                self.translations.push(manifest);
            }
        }

        self.sync_topics_index_from_disk()?;
        Ok(())
    }

    /// Completely rebuilds `.cache/index.sqlite` from open files on disk (topics + bibles).
    pub fn rebuild_index(&mut self) -> CoreResult<()> {
        let db_path = self.root.join(".cache").join("index.sqlite");
        // Drop and reopen cleanly
        self.index.clear_topics()?;
        drop(std::mem::replace(
            &mut self.index,
            SearchIndex::open(&db_path)?,
        ));

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(db_path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(db_path.with_extension("sqlite-shm"));

        self.index = SearchIndex::open(&db_path)?;
        self.reload_translations_and_sync_index()
    }

    fn load_all_books_from_disk(&self, translation_id: &str) -> CoreResult<Vec<BookFile>> {
        let books_dir = self.root.join("bibles").join(translation_id).join("books");
        let mut out = Vec::with_capacity(66);
        for book_num in 1..=66u8 {
            if let Some(meta) = book_meta(book_num) {
                let path = books_dir.join(format!("{:02}_{}.json", book_num, meta.slug));
                if path.exists() {
                    let raw = fs::read_to_string(&path)?;
                    let bf: BookFile = serde_json::from_str(&raw)?;
                    out.push(bf);
                }
            }
        }
        Ok(out)
    }

    pub fn get_book(&mut self, translation_id: &str, book_number: u8) -> CoreResult<&BookFile> {
        let key = (translation_id.to_string(), book_number);
        if !self.book_cache.contains_key(&key) {
            let meta = book_meta(book_number).ok_or(CoreError::BookNotFound(book_number))?;
            let path = self
                .root
                .join("bibles")
                .join(translation_id)
                .join("books")
                .join(format!("{:02}_{}.json", book_number, meta.slug));
            if !path.exists() {
                return Err(CoreError::TranslationNotFound(translation_id.to_string()));
            }
            let raw = fs::read_to_string(&path)?;
            let bf: BookFile = serde_json::from_str(&raw)?;
            self.book_cache.insert(key.clone(), bf);
        }
        Ok(self.book_cache.get(&key).expect("just inserted"))
    }

    pub fn chapter_count(&mut self, translation_id: &str, book_number: u8) -> CoreResult<u16> {
        let book = self.get_book(translation_id, book_number)?;
        Ok(book.chapters.len() as u16)
    }

    pub fn get_chapter(
        &mut self,
        translation_id: &str,
        book_number: u8,
        chapter_number: u16,
    ) -> CoreResult<ChapterData> {
        let book = self.get_book(translation_id, book_number)?;
        book.chapters
            .iter()
            .find(|c| c.chapter == chapter_number)
            .cloned()
            .ok_or(CoreError::ChapterNotFound(book_number, chapter_number))
    }

    pub fn get_verses_range(
        &mut self,
        translation_id: &str,
        range: VerseRange,
    ) -> CoreResult<Vec<VerseData>> {
        let ch = self.get_chapter(translation_id, range.book, range.chapter)?;
        Ok(ch
            .verses
            .into_iter()
            .filter(|v| v.verse >= range.start_verse && v.verse <= range.end_verse)
            .collect())
    }

    pub fn format_verse_quote(
        &mut self,
        translation_id: &str,
        range: VerseRange,
    ) -> CoreResult<String> {
        let verses = self.get_verses_range(translation_id, range)?;
        if verses.len() <= 1 {
            Ok(verses
                .first()
                .map(|v| v.text.clone())
                .unwrap_or_default())
        } else {
            let parts: Vec<String> = verses
                .into_iter()
                .map(|v| format!("[{}] {}", v.verse, v.text))
                .collect();
            Ok(parts.join(" "))
        }
    }

    pub fn search_verses(
        &self,
        translation_id: &str,
        query: &str,
        limit: usize,
    ) -> CoreResult<Vec<VerseSearchHit>> {
        self.index.search_verses(translation_id, query, limit)
    }

    // ==================== Topics & History ====================

    fn sync_topics_index_from_disk(&mut self) -> CoreResult<()> {
        let topics_dir = self.root.join("topics");
        let mut parsed_items: Vec<(Topic, String)> = Vec::new();

        if topics_dir.exists() {
            for entry in fs::read_dir(&topics_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                let filename = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok((topic, _)) = parse_topic_markdown(&raw) {
                        parsed_items.push((topic, filename));
                    }
                }
            }
        }

        self.index.upsert_topics_batch(&parsed_items)
    }

    pub fn list_topics(&self) -> CoreResult<Vec<TopicSummary>> {
        self.index.list_topics()
    }

    pub fn search_topics(&self, query: &str, limit: usize) -> CoreResult<Vec<TopicSearchHit>> {
        self.index.search_topics(query, limit)
    }

    pub fn get_topic(&self, id: Uuid) -> CoreResult<Option<Topic>> {
        let Some(filename) = self.index.topic_filename_by_id(id)? else {
            return Ok(None);
        };
        let path = self.root.join("topics").join(&filename);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path)?;
        let (topic, _) = parse_topic_markdown(&raw)?;
        Ok(Some(topic))
    }

    pub fn random_topic(&self, exclude_id: Option<Uuid>) -> CoreResult<Option<Topic>> {
        let all = self.list_topics()?;
        if all.is_empty() {
            return Ok(None);
        }
        let candidates: Vec<&TopicSummary> = if all.len() > 1 {
            all.iter()
                .filter(|t| Some(t.id) != exclude_id)
                .collect()
        } else {
            all.iter().collect()
        };
        let mut rng = rand::thread_rng();
        if let Some(chosen) = candidates.choose(&mut rng) {
            self.get_topic(chosen.id)
        } else {
            Ok(None)
        }
    }

    /// Saves a topic cleanly to Markdown + updates FTS5 index & `Verse <-> Topic` graph.
    /// Automatically archives the previous version into `history/<id>/` according to smart rules:
    /// - Skips snapshot if `opts.minor_edit` is true and `revision_note` is empty.
    /// - Creates snapshot if history is empty, OR `>= 10 minutes` elapsed since last snapshot,
    ///   OR `opts.revision_note` is non-empty.
    pub fn save_topic(&mut self, topic: &mut Topic, opts: SaveOptions) -> CoreResult<SaveOutcome> {
        ensure_valid_topic(topic)?;

        let old_filename = self.index.topic_filename_by_id(topic.id)?;
        let old_topic = self.get_topic(topic.id)?;
        let now = Utc::now();

        let outcome = match old_topic {
            None => {
                topic.updated_at = now;
                SaveOutcome::Created
            }
            Some(prev) => {
                let content_changed = prev.title != topic.title || prev.blocks != topic.blocks;
                if !content_changed {
                    return Ok(SaveOutcome::UpdatedWithoutSnapshot);
                }

                let has_explicit_note = !opts.revision_note.trim().is_empty();
                let should_snapshot = if opts.minor_edit && !has_explicit_note {
                    false
                } else if has_explicit_note {
                    true
                } else {
                    match self.latest_revision_timestamp(topic.id)? {
                        None => true,
                        Some(last_ts) => {
                            now.signed_duration_since(last_ts)
                                >= Duration::minutes(AUTO_SNAPSHOT_INTERVAL_MINUTES)
                        }
                    }
                };

                if should_snapshot {
                    self.write_revision_snapshot(&prev, now, &opts.revision_note)?;
                    topic.updated_at = now;
                    SaveOutcome::UpdatedWithSnapshot
                } else {
                    topic.updated_at = now;
                    SaveOutcome::UpdatedWithoutSnapshot
                }
            }
        };

        let new_filename = topic_filename(topic);
        let topics_dir = self.root.join("topics");
        let new_path = topics_dir.join(&new_filename);
        let md = serialize_topic_markdown(topic, None);
        fs::write(&new_path, md)?;

        if let Some(prev_name) = old_filename {
            if prev_name != new_filename {
                let _ = fs::remove_file(topics_dir.join(prev_name));
            }
        }

        self.index.upsert_topic(topic, &new_filename)?;
        Ok(outcome)
    }

    pub fn delete_topic(&mut self, id: Uuid) -> CoreResult<()> {
        if let Some(filename) = self.index.topic_filename_by_id(id)? {
            let _ = fs::remove_file(self.root.join("topics").join(filename));
        }
        self.index.delete_topic(id)?;
        Ok(())
    }

    fn write_revision_snapshot(
        &self,
        prev_topic: &Topic,
        snapshot_time: DateTime<Utc>,
        note: &str,
    ) -> CoreResult<String> {
        let hist_dir = self.root.join("history").join(prev_topic.id.to_string());
        fs::create_dir_all(&hist_dir)?;

        let mut fname = format!("{}.md", snapshot_time.format("%Y-%m-%dT%H-%M-%SZ"));
        if hist_dir.join(&fname).exists() {
            fname = format!("{}.md", snapshot_time.format("%Y-%m-%dT%H-%M-%S%.3fZ"));
        }

        let md = serialize_topic_markdown(prev_topic, Some(note));
        fs::write(hist_dir.join(&fname), md)?;
        Ok(fname)
    }

    fn latest_revision_timestamp(&self, id: Uuid) -> CoreResult<Option<DateTime<Utc>>> {
        let revs = self.list_revisions(id)?;
        Ok(revs.first().map(|r| r.saved_at))
    }

    pub fn list_revisions(&self, id: Uuid) -> CoreResult<Vec<TopicRevision>> {
        let hist_dir = self.root.join("history").join(id.to_string());
        if !hist_dir.exists() {
            return Ok(Vec::new());
        }

        let mut revisions = Vec::new();
        for entry in fs::read_dir(&hist_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let filename = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok((topic, note)) = parse_topic_markdown(&raw) {
                    let saved_at = parse_timestamp_from_filename(&filename)
                        .unwrap_or(topic.updated_at);
                    revisions.push(TopicRevision {
                        filename,
                        saved_at,
                        note,
                        topic,
                    });
                }
            }
        }

        revisions.sort_by(|a, b| b.saved_at.cmp(&a.saved_at));
        Ok(revisions)
    }

    /// Restores a historical revision as the active topic (archiving current version first so nothing is ever lost).
    pub fn restore_revision(&mut self, id: Uuid, rev_filename: &str) -> CoreResult<Topic> {
        let path = self
            .root
            .join("history")
            .join(id.to_string())
            .join(rev_filename);
        if !path.exists() {
            return Err(CoreError::TopicNotFound(rev_filename.to_string()));
        }
        let raw = fs::read_to_string(&path)?;
        let (mut restored, _) = parse_topic_markdown(&raw)?;
        restored.id = id;

        self.save_topic(
            &mut restored,
            SaveOptions {
                minor_edit: false,
                revision_note: format!("Відновлено версію {rev_filename}"),
            },
        )?;
        Ok(restored)
    }

    // ==================== Assets (Images) ====================

    pub fn import_asset_file(&self, topic_id: Uuid, source_path: &Path) -> CoreResult<String> {
        let ext = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let bytes = fs::read(source_path)?;
        self.save_asset_bytes(topic_id, &ext, &bytes)
    }

    pub fn save_asset_bytes(
        &self,
        topic_id: Uuid,
        ext: &str,
        bytes: &[u8],
    ) -> CoreResult<String> {
        let short_id = &topic_id.to_string()[..8];
        let ts = Utc::now().timestamp_millis();
        let safe_ext: String = ext
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(8)
            .collect();
        let final_ext = if safe_ext.is_empty() {
            "png".to_string()
        } else {
            safe_ext
        };
        let filename = format!("{short_id}_{ts}.{final_ext}");
        let rel = format!("assets/{filename}");
        fs::write(self.root.join(&rel), bytes)?;
        Ok(rel)
    }

    // ==================== Research Graph (Verse <-> Topics) ====================

    pub fn topics_for_verse(&self, vref: VerseRef) -> CoreResult<Vec<TopicSummary>> {
        self.index.topics_for_verse(vref)
    }

    pub fn topics_for_chapter(
        &self,
        book: u8,
        chapter: u16,
    ) -> CoreResult<HashMap<u16, Vec<TopicSummary>>> {
        self.index.topics_for_chapter(book, chapter)
    }

    pub fn related_topics(&self, topic_id: Uuid) -> CoreResult<Vec<RelatedTopic>> {
        self.index.related_topics(topic_id)
    }
}

fn parse_timestamp_from_filename(name: &str) -> Option<DateTime<Utc>> {
    let stem = name.strip_suffix(".md")?;
    chrono::NaiveDateTime::parse_from_str(stem, "%Y-%m-%dT%H-%M-%SZ")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(stem, "%Y-%m-%dT%H-%M-%S%.fZ"))
        .ok()
        .map(|ndt| ndt.and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::Block;

    fn temp_vault_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "researcher_test_{}_{}",
            tag,
            Uuid::now_v7()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_vault_topic_lifecycle_graph_history_and_rebuild() {
        let dir = temp_vault_dir("lifecycle");
        let mut vault = Vault::open(&dir).unwrap();

        // Create Topic 1 referencing John 3:16 and 1 John 4:8
        let mut t1 = Topic::new("Божа любов");
        t1.blocks = vec![
            Block::Heading {
                level: 2,
                text: "Найвищий прояв любові".to_string(),
            },
            Block::Paragraph {
                text: "Як записано в 1 Ів 4:8, Бог є любов.".to_string(),
            },
            Block::VerseCard {
                range: VerseRange::single(43, 3, 16),
                translation_id: Some("nwtsty_uk".to_string()),
                cached_text: "Бог так полюбив світ, що віддав свого єдинородного Сина...".to_string(),
                note: String::new(),
            },
        ];
        assert_eq!(
            vault.save_topic(&mut t1, SaveOptions::default()).unwrap(),
            SaveOutcome::Created
        );

        // Create Topic 2 also referencing John 3:16 -> creates Verse <-> Topic graph link
        let mut t2 = Topic::new("Викуп Ісуса Христа");
        t2.blocks = vec![Block::Paragraph {
            text: "Основа вічного життя — жертва Христа (Ів 3:16 та Римлян 5:8).".to_string(),
        }];
        vault.save_topic(&mut t2, SaveOptions::default()).unwrap();

        // Verify backlinks from verse John 3:16
        let linked = vault.topics_for_verse(VerseRef::new(43, 3, 16)).unwrap();
        assert_eq!(linked.len(), 2);

        // Verify related topics via shared verse
        let rel = vault.related_topics(t1.id).unwrap();
        assert_eq!(rel.len(), 1);
        assert_eq!(rel[0].summary.id, t2.id);
        assert_eq!(rel[0].shared_verses, vec![VerseRef::new(43, 3, 16)]);

        // Verify Ukrainian case-insensitive FTS5 search + reference search
        let hits = vault.search_topics("ВИКУП", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].summary.id, t2.id);

        let ref_hits = vault.search_topics("Рм 5:8", 10).unwrap();
        assert_eq!(ref_hits.len(), 1);
        assert_eq!(ref_hits[0].summary.id, t2.id);

        // Verify smart history: first edit creates snapshot; immediate minor edit does NOT; explicit note DOES
        t1.blocks.push(Block::Paragraph {
            text: "Уточнення після дослідження.".to_string(),
        });
        assert_eq!(
            vault
                .save_topic(
                    &mut t1,
                    SaveOptions {
                        minor_edit: false,
                        revision_note: "Додав думку про викуп".to_string(),
                    }
                )
                .unwrap(),
            SaveOutcome::UpdatedWithSnapshot
        );
        assert_eq!(vault.list_revisions(t1.id).unwrap().len(), 1);

        t1.blocks.push(Block::Paragraph {
            text: "Виправив кому.".to_string(),
        });
        assert_eq!(
            vault
                .save_topic(
                    &mut t1,
                    SaveOptions {
                        minor_edit: true,
                        revision_note: String::new(),
                    }
                )
                .unwrap(),
            SaveOutcome::UpdatedWithoutSnapshot
        );
        assert_eq!(vault.list_revisions(t1.id).unwrap().len(), 1);

        // Rebuild index from scratch and verify everything survives 100%
        vault.rebuild_index().unwrap();
        assert_eq!(vault.list_topics().unwrap().len(), 2);
        assert_eq!(
            vault.topics_for_verse(VerseRef::new(43, 3, 16)).unwrap().len(),
            2
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
