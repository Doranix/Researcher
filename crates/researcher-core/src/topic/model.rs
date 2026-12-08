use std::collections::BTreeSet;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::bible::{extract_all_references, VerseRange, VerseRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    VerseCard {
        range: VerseRange,
        translation_id: Option<String>,
        cached_text: String,
        #[serde(default)]
        note: String,
    },
    Image {
        asset_path: String,
        caption: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topic {
    pub id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub blocks: Vec<Block>,
}

impl Topic {
    pub fn new(title: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::now_v7(),
            title: title.into(),
            created_at: now,
            updated_at: now,
            blocks: Vec::new(),
        }
    }

    /// Extracts all distinct Bible verse ranges referenced either via VerseCard blocks
    /// or inline inside Headings / Paragraphs / VerseCard notes.
    pub fn referenced_ranges(&self) -> Vec<VerseRange> {
        let mut set = BTreeSet::new();
        for block in &self.blocks {
            match block {
                Block::Heading { text, .. } | Block::Paragraph { text } => {
                    for m in extract_all_references(text) {
                        set.insert(m.range);
                    }
                }
                Block::VerseCard { range, note, .. } => {
                    set.insert(*range);
                    for m in extract_all_references(note) {
                        set.insert(m.range);
                    }
                }
                Block::Image { caption, .. } => {
                    for m in extract_all_references(caption) {
                        set.insert(m.range);
                    }
                }
            }
        }
        set.into_iter().collect()
    }

    /// Expands all referenced ranges into individual canonical verses for the `Verse <-> Topic` graph.
    pub fn referenced_verses(&self) -> Vec<VerseRef> {
        let mut set = BTreeSet::new();
        for range in self.referenced_ranges() {
            for v in range.verses() {
                set.insert(v);
            }
        }
        set.into_iter().collect()
    }

    /// Flattens readable text for FTS5 indexing and preview snippets.
    pub fn plain_text_body(&self) -> String {
        let mut parts = Vec::new();
        for block in &self.blocks {
            match block {
                Block::Heading { text, .. } | Block::Paragraph { text } => {
                    if !text.trim().is_empty() {
                        parts.push(text.trim().to_string());
                    }
                }
                Block::VerseCard {
                    range,
                    cached_text,
                    note,
                    ..
                } => {
                    parts.push(range.full_label_uk());
                    parts.push(range.short_label_uk());
                    if !cached_text.trim().is_empty() {
                        parts.push(cached_text.trim().to_string());
                    }
                    if !note.trim().is_empty() {
                        parts.push(note.trim().to_string());
                    }
                }
                Block::Image { caption, .. } => {
                    if !caption.trim().is_empty() {
                        parts.push(caption.trim().to_string());
                    }
                }
            }
        }
        parts.join("\n")
    }

    /// Short preview line for lists.
    pub fn preview_excerpt(&self, max_chars: usize) -> String {
        for block in &self.blocks {
            let candidate = match block {
                Block::Paragraph { text } if !text.trim().is_empty() => text.trim(),
                Block::VerseCard { cached_text, .. } if !cached_text.trim().is_empty() => {
                    cached_text.trim()
                }
                Block::Heading { text, .. } if !text.trim().is_empty() => text.trim(),
                _ => continue,
            };
            let cleaned: String = candidate.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut chars = cleaned.chars();
            let truncated: String = chars.by_ref().take(max_chars).collect();
            return if chars.next().is_some() {
                format!("{truncated}…")
            } else {
                truncated
            };
        }
        String::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicSummary {
    pub id: Uuid,
    pub title: String,
    pub excerpt: String,
    pub updated_at: DateTime<Utc>,
    pub verse_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopicSearchHit {
    pub summary: TopicSummary,
    pub match_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedTopic {
    pub summary: TopicSummary,
    pub shared_verses: Vec<VerseRef>,
}

#[derive(Debug, Clone)]
pub struct TopicRevision {
    pub filename: String,
    pub saved_at: DateTime<Utc>,
    pub note: String,
    pub topic: Topic,
}

#[derive(Debug, Clone, Default)]
pub struct SaveOptions {
    pub minor_edit: bool,
    pub revision_note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    Created,
    UpdatedWithSnapshot,
    UpdatedWithoutSnapshot,
}
