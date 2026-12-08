use std::fmt;
use serde::{Deserialize, Serialize};
use crate::bible::books::book_meta;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VerseRef {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
}

impl VerseRef {
    pub const fn new(book: u8, chapter: u16, verse: u16) -> Self {
        Self { book, chapter, verse }
    }

    pub fn canonical_key(self) -> String {
        format!("{}:{}:{}", self.book, self.chapter, self.verse)
    }

    pub fn short_label_uk(self) -> String {
        let name = book_meta(self.book).map(|b| b.short_name).unwrap_or("?");
        format!("{} {}:{}", name, self.chapter, self.verse)
    }

    pub fn full_label_uk(self) -> String {
        let name = book_meta(self.book).map(|b| b.name).unwrap_or("?");
        format!("{} {}:{}", name, self.chapter, self.verse)
    }
}

impl fmt::Display for VerseRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.full_label_uk())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct VerseRange {
    pub book: u8,
    pub chapter: u16,
    pub start_verse: u16,
    pub end_verse: u16,
}

impl VerseRange {
    pub fn single(book: u8, chapter: u16, verse: u16) -> Self {
        Self {
            book,
            chapter,
            start_verse: verse,
            end_verse: verse,
        }
    }

    pub fn new(book: u8, chapter: u16, start_verse: u16, end_verse: u16) -> Self {
        let (s, e) = if start_verse <= end_verse {
            (start_verse, end_verse)
        } else {
            (end_verse, start_verse)
        };
        Self {
            book,
            chapter,
            start_verse: s,
            end_verse: e,
        }
    }

    pub fn canonical_key(self) -> String {
        if self.start_verse == self.end_verse {
            format!("{}:{}:{}", self.book, self.chapter, self.start_verse)
        } else {
            format!(
                "{}:{}:{}-{}",
                self.book, self.chapter, self.start_verse, self.end_verse
            )
        }
    }

    pub fn parse_canonical_key(key: &str) -> Option<Self> {
        let mut parts = key.trim().split(':');
        let book: u8 = parts.next()?.parse().ok()?;
        let chapter: u16 = parts.next()?.parse().ok()?;
        let verse_part = parts.next()?;
        if parts.next().is_some() || !(1..=66).contains(&book) || chapter == 0 {
            return None;
        }
        if let Some((a, b)) = verse_part.split_once('-') {
            let start: u16 = a.parse().ok()?;
            let end: u16 = b.parse().ok()?;
            Some(Self::new(book, chapter, start, end))
        } else {
            let v: u16 = verse_part.parse().ok()?;
            Some(Self::single(book, chapter, v))
        }
    }

    pub fn short_label_uk(self) -> String {
        let name = book_meta(self.book).map(|b| b.short_name).unwrap_or("?");
        if self.start_verse == self.end_verse {
            format!("{} {}:{}", name, self.chapter, self.start_verse)
        } else {
            format!(
                "{} {}:{}–{}",
                name, self.chapter, self.start_verse, self.end_verse
            )
        }
    }

    pub fn full_label_uk(self) -> String {
        let name = book_meta(self.book).map(|b| b.name).unwrap_or("?");
        if self.start_verse == self.end_verse {
            format!("{} {}:{}", name, self.chapter, self.start_verse)
        } else {
            format!(
                "{} {}:{}–{}",
                name, self.chapter, self.start_verse, self.end_verse
            )
        }
    }

    pub fn first_verse(self) -> VerseRef {
        VerseRef::new(self.book, self.chapter, self.start_verse)
    }

    pub fn verses(self) -> impl Iterator<Item = VerseRef> {
        (self.start_verse..=self.end_verse)
            .map(move |v| VerseRef::new(self.book, self.chapter, v))
    }
}

impl fmt::Display for VerseRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.full_label_uk())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationManifest {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub language: String,
    pub source_symbol: String,
    pub year: i32,
    pub books_count: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookFile {
    pub book_number: u8,
    pub name: String,
    pub full_title: String,
    pub has_commentary: bool,
    pub chapters: Vec<ChapterData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterData {
    pub chapter: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<OutlineEntry>,
    pub verses: Vec<VerseData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutlineEntry {
    pub level: u8,
    pub begin_verse: Option<u16>,
    pub end_verse: Option<u16>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerseData {
    pub verse: u16,
    pub text: String,
    #[serde(default)]
    pub paragraph: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footnotes: Vec<FootnoteData>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cross_refs: Vec<CrossRefGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub study_notes: Vec<StudyNoteData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootnoteData {
    pub index: u16,
    pub symbol: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossRefGroup {
    pub symbol: String,
    pub targets: Vec<VerseRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyNoteData {
    pub phrase: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub citations: Vec<VerseRange>,
}

#[derive(Debug, Clone)]
pub struct VerseSearchHit {
    pub translation_id: String,
    pub verse_ref: VerseRef,
    pub text: String,
    pub snippet: String,
}
