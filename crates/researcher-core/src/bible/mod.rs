pub mod books;
pub mod model;
pub mod parser;

pub use books::{book_meta, find_book_by_name, BookGroup, BookMeta, BOOKS};
pub use model::{
    BookFile, ChapterData, CrossRefGroup, FootnoteData, OutlineEntry, StudyNoteData,
    TranslationManifest, VerseData, VerseRange, VerseRef, VerseSearchHit,
};
pub use parser::{
    extract_all_references, parse_reference, parse_reference_or_chapter, TextReferenceMatch,
};
