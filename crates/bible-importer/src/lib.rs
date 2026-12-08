use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::Path;

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use anyhow::{bail, Context, Result};
use flate2::read::ZlibDecoder;
use researcher_core::bible::{
    book_meta, BookFile, ChapterData, CrossRefGroup, FootnoteData, OutlineEntry, StudyNoteData,
    TranslationManifest, VerseData, VerseRange, VerseRef,
};
use rusqlite::Connection;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

const MEPS_XOR_KEY: [u8; 32] = [
    0x11, 0xcb, 0xb5, 0x58, 0x7e, 0x32, 0x84, 0x6d, 0x4c, 0x26, 0x79, 0x0c, 0x63, 0x3d, 0xa2, 0x89,
    0xf6, 0x6f, 0xe5, 0x84, 0x2a, 0x3a, 0x58, 0x5c, 0xe1, 0xbc, 0x3a, 0x29, 0x4a, 0xf5, 0xad, 0xa7,
];

#[derive(Debug, Clone)]
pub struct ImportStats {
    pub translation_id: String,
    pub translation_name: String,
    pub books: usize,
    pub chapters: usize,
    pub verses: usize,
    pub footnotes: usize,
    pub cross_refs: usize,
    pub study_notes: usize,
    pub outline_entries: usize,
}

#[derive(Debug, Deserialize)]
struct JwpubManifest {
    publication: JwpubPubMeta,
}

#[derive(Debug, Deserialize)]
struct JwpubPubMeta {
    #[serde(rename = "fileName")]
    file_name: String,
    title: String,
    #[serde(rename = "shortTitle")]
    short_title: Option<String>,
    year: i32,
}

fn derive_key_iv(lang: i64, symbol: &str, year: i64, issue_tag: &str) -> ([u8; 16], [u8; 16]) {
    let base = if !issue_tag.is_empty() && issue_tag != "0" {
        format!("{lang}_{symbol}_{year}_{issue_tag}")
    } else {
        format!("{lang}_{symbol}_{year}")
    };
    let digest = Sha256::digest(base.as_bytes());
    let mut xored = [0u8; 32];
    for i in 0..32 {
        xored[i] = digest[i] ^ MEPS_XOR_KEY[i];
    }
    let mut key = [0u8; 16];
    let mut iv = [0u8; 16];
    key.copy_from_slice(&xored[..16]);
    iv.copy_from_slice(&xored[16..]);
    (key, iv)
}

fn decrypt_content(blob: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Result<String> {
    if blob.is_empty() {
        return Ok(String::new());
    }
    let mut buf = blob.to_vec();
    let decrypted = Aes128CbcDec::new(key.into(), iv.into())
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|e| anyhow::anyhow!("AES-128-CBC decrypt failed: {e}"))?;

    let mut decoder = ZlibDecoder::new(decrypted);
    let mut out = String::new();
    decoder
        .read_to_string(&mut out)
        .context("zlib decompress failed")?;
    Ok(out)
}

pub fn import_jwpub_to_vault(jwpub_path: &Path, vault_dir: &Path) -> Result<ImportStats> {
    let file = File::open(jwpub_path)
        .with_context(|| format!("Не вдалося відкрити файл {}", jwpub_path.display()))?;
    let mut outer_zip = ZipArchive::new(file).context("Не вдалося прочитати зовнішній ZIP .jwpub")?;

    let manifest_str = {
        let mut mf = outer_zip
            .by_name("manifest.json")
            .context("У .jwpub відсутній manifest.json")?;
        let mut s = String::new();
        mf.read_to_string(&mut s)?;
        s
    };
    let manifest: JwpubManifest =
        serde_json::from_str(&manifest_str).context("Помилка парсингу manifest.json")?;

    let contents_bytes = {
        let mut cf = outer_zip
            .by_name("contents")
            .context("У .jwpub відсутній архів contents")?;
        let mut buf = Vec::new();
        cf.read_to_end(&mut buf)?;
        buf
    };

    let mut inner_zip =
        ZipArchive::new(Cursor::new(contents_bytes)).context("Не вдалося прочитати внутрішній ZIP")?;

    // Extract SQLite DB to a temporary file inside vault/.cache
    let tmp_dir = vault_dir.join(".cache");
    fs::create_dir_all(&tmp_dir)?;
    let tmp_db_path = tmp_dir.join(format!("_import_tmp_{}.db", std::process::id()));

    {
        let mut db_entry = inner_zip
            .by_name(&manifest.publication.file_name)
            .with_context(|| format!("У contents не знайдено {}", manifest.publication.file_name))?;
        let mut out_file = File::create(&tmp_db_path)?;
        std::io::copy(&mut db_entry, &mut out_file)?;
    }

    let import_res = extract_from_sqlite(&tmp_db_path, &manifest, vault_dir);
    let _ = fs::remove_file(&tmp_db_path);
    import_res
}

fn extract_from_sqlite(
    db_path: &Path,
    manifest: &JwpubManifest,
    vault_dir: &Path,
) -> Result<ImportStats> {
    let conn = Connection::open(db_path).context("Не вдалося відкрити внутрішню SQLite БД")?;

    let (lang_idx, symbol, year, issue_tag): (i64, String, i64, String) = conn.query_row(
        "SELECT MepsLanguageIndex, Symbol, Year, COALESCE(IssueTagNumber, '0') FROM Publication LIMIT 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;

    let (key, iv) = derive_key_iv(lang_idx, &symbol, year, &issue_tag);

    let lang_code = match lang_idx {
        253 => "uk",
        0 => "en",
        2 => "ru",
        _ => "xx",
    };
    let translation_id = format!("{}_{}", symbol.to_lowercase(), lang_code);

    // 1. Load marginal symbols (1 -> "а", 2 -> "б", ...)
    let mut marginal_symbols: HashMap<i64, String> = HashMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT BibleMarginalSymbolId, Symbol FROM BibleMarginalSymbol ORDER BY BibleMarginalSymbolId",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, sym) = row?;
            marginal_symbols.insert(id, sym);
        }
    }

    // 2. Load books metadata
    struct RawBook {
        book_number: u8,
        book_display_title: String,
        chapter_display_title: String,
        has_commentary: bool,
    }
    let mut raw_books: Vec<RawBook> = Vec::with_capacity(66);
    {
        let mut stmt = conn.prepare(
            "SELECT BibleBookId, COALESCE(BookDisplayTitle, ''), COALESCE(ChapterDisplayTitle, ''), COALESCE(HasCommentary, 0) FROM BibleBook ORDER BY BibleBookId",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(RawBook {
                book_number: r.get::<_, i64>(0)? as u8,
                book_display_title: r.get(1)?,
                chapter_display_title: r.get(2)?,
                has_commentary: r.get::<_, i64>(3)? != 0,
            })
        })?;
        for row in rows {
            raw_books.push(row?);
        }
    }
    if raw_books.len() != 66 {
        bail!("Очікувалось 66 книг, знайдено {}", raw_books.len());
    }

    // 3. Load chapters & build BibleVerseId -> (book, chapter) mapping
    struct RawChapter {
        book: u8,
        chapter: u16,
        first_verse_id: i64,
        last_verse_id: i64,
    }
    let mut raw_chapters: Vec<RawChapter> = Vec::with_capacity(1200);
    {
        let mut stmt = conn.prepare(
            "SELECT BookNumber, ChapterNumber, FirstVerseId, LastVerseId FROM BibleChapter ORDER BY BookNumber, ChapterNumber",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(RawChapter {
                book: r.get::<_, i64>(0)? as u8,
                chapter: r.get::<_, i64>(1)? as u16,
                first_verse_id: r.get(2)?,
                last_verse_id: r.get(3)?,
            })
        })?;
        for row in rows {
            raw_chapters.push(row?);
        }
    }

    // 4. Load all verses and map BibleVerseId -> VerseRef
    struct RawVerse {
        verse_ref: VerseRef,
        text: String,
        paragraph: u32,
    }
    let mut raw_verses_by_id: HashMap<i64, RawVerse> = HashMap::with_capacity(32000);
    let mut verse_id_to_ref: HashMap<i64, VerseRef> = HashMap::with_capacity(32000);
    let mut chapter_verses_ids: HashMap<(u8, u16), Vec<i64>> = HashMap::with_capacity(1200);

    // Map each BibleVerseId to (book, chapter) via chapters ranges
    let mut vid_to_bc: HashMap<i64, (u8, u16)> = HashMap::with_capacity(32000);
    for ch in &raw_chapters {
        for vid in ch.first_verse_id..=ch.last_verse_id {
            vid_to_bc.insert(vid, (ch.book, ch.chapter));
        }
    }

    {
        let mut stmt = conn.prepare(
            "SELECT BibleVerseId, COALESCE(Label, ''), Content, COALESCE(BeginParagraphOrdinal, 0) FROM BibleVerse ORDER BY BibleVerseId",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
                r.get::<_, i64>(3)? as u32,
            ))
        })?;
        for row in rows {
            let (vid, label, blob, paragraph) = row?;
            let Some(&(book, chapter)) = vid_to_bc.get(&vid) else {
                continue;
            };
            let html = decrypt_content(&blob, &key, &iv)
                .with_context(|| format!("Помилка розшифрування вірша BibleVerseId={vid}"))?;

            let verse_num = parse_verse_number(&html, &label);
            let clean_text = html_to_plain_text(&html);
            let vref = VerseRef::new(book, chapter, verse_num);

            verse_id_to_ref.insert(vid, vref);
            chapter_verses_ids
                .entry((book, chapter))
                .or_default()
                .push(vid);
            raw_verses_by_id.insert(
                vid,
                RawVerse {
                    verse_ref: vref,
                    text: clean_text,
                    paragraph,
                },
            );
        }
    }

    // 5. Load Footnotes attached to verses
    let mut footnotes_by_vid: HashMap<i64, Vec<FootnoteData>> = HashMap::new();
    let mut total_footnotes = 0usize;
    {
        let mut stmt = conn.prepare(
            "SELECT FootnoteIndex, Content, BibleVerseId FROM Footnote WHERE BibleVerseId IS NOT NULL ORDER BY BibleVerseId, FootnoteIndex",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)? as u16,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (idx, blob, vid) = row?;
            let html = decrypt_content(&blob, &key, &iv)?;
            let text = html_to_plain_text(&html);
            if text.is_empty() {
                continue;
            }
            let entry = footnotes_by_vid.entry(vid).or_default();
            let sym_idx = entry.len();
            let symbol = footnote_letter(sym_idx);
            entry.push(FootnoteData {
                index: idx,
                symbol,
                text,
            });
            total_footnotes += 1;
        }
    }

    // 6. Load Cross-references (BibleCitation where BibleVerseId IS NOT NULL)
    let mut cross_refs_by_vid: HashMap<i64, BTreeMap<i64, Vec<VerseRange>>> = HashMap::new();
    let mut total_cross_refs = 0usize;
    {
        let mut stmt = conn.prepare(
            "SELECT BibleVerseId, BlockNumber, FirstBibleVerseId, LastBibleVerseId \
             FROM BibleCitation \
             WHERE BibleVerseId IS NOT NULL \
             ORDER BY BibleVerseId, BlockNumber, ElementNumber",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?;
        for row in rows {
            let (source_vid, block_num, first_target_vid, last_target_vid) = row?;
            let (Some(&start_ref), Some(&end_ref)) = (
                verse_id_to_ref.get(&first_target_vid),
                verse_id_to_ref.get(&last_target_vid),
            ) else {
                continue;
            };
            let range = if start_ref.book == end_ref.book && start_ref.chapter == end_ref.chapter {
                VerseRange::new(start_ref.book, start_ref.chapter, start_ref.verse, end_ref.verse)
            } else {
                // Cross-chapter citation: keep start verse reference cleanly
                VerseRange::single(start_ref.book, start_ref.chapter, start_ref.verse)
            };
            let targets = cross_refs_by_vid
                .entry(source_vid)
                .or_default()
                .entry(block_num)
                .or_default();
            if !targets.contains(&range) {
                targets.push(range);
                total_cross_refs += 1;
            }
        }
    }

    // 7. Load Study Notes (VerseCommentary + VerseCommentaryMap)
    let mut study_notes_by_vid: HashMap<i64, Vec<StudyNoteData>> = HashMap::new();
    let mut total_study_notes = 0usize;
    {
        let mut stmt = conn.prepare(
            "SELECT m.BibleVerseId, c.Content \
             FROM VerseCommentaryMap m \
             JOIN VerseCommentary c ON c.VerseCommentaryId = m.VerseCommentaryId \
             ORDER BY m.BibleVerseId, c.VerseCommentaryId",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)))?;
        for row in rows {
            let (vid, blob) = row?;
            let html = decrypt_content(&blob, &key, &iv)?;
            let parsed_notes = parse_study_commentary_html(&html);
            total_study_notes += parsed_notes.len();
            study_notes_by_vid
                .entry(vid)
                .or_default()
                .extend(parsed_notes);
        }
    }

    // 8. Load Chapter Outline Entries (BibleOutlineEntry, Level >= 2)
    let mut outlines_by_bc: HashMap<(u8, u16), Vec<OutlineEntry>> = HashMap::new();
    let mut total_outlines = 0usize;
    {
        let mut stmt = conn.prepare(
            "SELECT Book, Level, BeginChapterNumber, BeginVerseNumber, EndVerseNumber, Content \
             FROM BibleOutlineEntry \
             WHERE Level >= 2 AND BeginChapterNumber IS NOT NULL \
             ORDER BY Book, BibleOutlineEntryId",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)? as u8,
                r.get::<_, i64>(1)? as u8,
                r.get::<_, i64>(2)? as u16,
                r.get::<_, Option<i64>>(3)?.map(|v| v as u16),
                r.get::<_, Option<i64>>(4)?.map(|v| v as u16),
                r.get::<_, Vec<u8>>(5)?,
            ))
        })?;
        for row in rows {
            let (book, level, chap, b_verse, e_verse, blob) = row?;
            let html = decrypt_content(&blob, &key, &iv)?;
            let text = html_to_plain_text(&html);
            if text.is_empty() {
                continue;
            }
            outlines_by_bc
                .entry((book, chap))
                .or_default()
                .push(OutlineEntry {
                    level,
                    begin_verse: b_verse,
                    end_verse: e_verse,
                    text,
                });
            total_outlines += 1;
        }
    }

    // 9. Assemble and write open canonical files: vault/bibles/<translation_id>/
    let bible_dir = vault_dir.join("bibles").join(&translation_id);
    let books_dir = bible_dir.join("books");
    fs::create_dir_all(&books_dir)?;

    let out_manifest = TranslationManifest {
        id: translation_id.clone(),
        name: manifest.publication.title.clone(),
        short_name: manifest
            .publication
            .short_title
            .clone()
            .unwrap_or_else(|| "ПНС (навч.)".to_string()),
        language: lang_code.to_string(),
        source_symbol: symbol,
        year: manifest.publication.year,
        books_count: 66,
    };
    fs::write(
        bible_dir.join("manifest.json"),
        serde_json::to_string_pretty(&out_manifest)?,
    )?;

    let mut total_chapters = 0usize;
    let mut total_verses = 0usize;

    for rb in &raw_books {
        let meta = book_meta(rb.book_number)
            .with_context(|| format!("Невідомий номер книги {}", rb.book_number))?;

        let book_chapters: Vec<&RawChapter> = raw_chapters
            .iter()
            .filter(|c| c.book == rb.book_number)
            .collect();

        let mut chapters_out = Vec::with_capacity(book_chapters.len());

        for ch in book_chapters {
            total_chapters += 1;
            let mut verses_out = Vec::new();
            if let Some(vids) = chapter_verses_ids.get(&(ch.book, ch.chapter)) {
                for &vid in vids {
                    if let Some(rv) = raw_verses_by_id.get(&vid) {
                        let footnotes = footnotes_by_vid.remove(&vid).unwrap_or_default();
                        let cross_refs = cross_refs_by_vid
                            .remove(&vid)
                            .map(|groups| {
                                groups
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, (_blk, targets))| {
                                        let sym = marginal_symbols
                                            .get(&((i as i64) + 1))
                                            .cloned()
                                            .unwrap_or_else(|| footnote_letter(i));
                                        CrossRefGroup {
                                            symbol: sym,
                                            targets,
                                        }
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        let study_notes = study_notes_by_vid.remove(&vid).unwrap_or_default();

                        verses_out.push(VerseData {
                            verse: rv.verse_ref.verse,
                            text: rv.text.clone(),
                            paragraph: rv.paragraph,
                            footnotes,
                            cross_refs,
                            study_notes,
                        });
                        total_verses += 1;
                    }
                }
            }
            verses_out.sort_by_key(|v| v.verse);

            let outline = outlines_by_bc
                .remove(&(ch.book, ch.chapter))
                .unwrap_or_default();

            chapters_out.push(ChapterData {
                chapter: ch.chapter,
                outline,
                verses: verses_out,
            });
        }

        let book_file = BookFile {
            book_number: rb.book_number,
            name: if rb.chapter_display_title.is_empty() {
                meta.name.to_string()
            } else {
                rb.chapter_display_title.clone()
            },
            full_title: if rb.book_display_title.is_empty() {
                meta.name.to_string()
            } else {
                rb.book_display_title.clone()
            },
            has_commentary: rb.has_commentary,
            chapters: chapters_out,
        };

        let filename = format!("{:02}_{}.json", rb.book_number, meta.slug);
        fs::write(
            books_dir.join(filename),
            serde_json::to_string_pretty(&book_file)?,
        )?;
    }

    Ok(ImportStats {
        translation_id,
        translation_name: out_manifest.name,
        books: raw_books.len(),
        chapters: total_chapters,
        verses: total_verses,
        footnotes: total_footnotes,
        cross_refs: total_cross_refs,
        study_notes: total_study_notes,
        outline_entries: total_outlines,
    })
}

fn footnote_letter(idx: usize) -> String {
    const LETTERS: [char; 26] = [
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
    ];
    if idx < LETTERS.len() {
        LETTERS[idx].to_string()
    } else {
        format!("*{}", idx + 1)
    }
}

/// Parses verse number from `id="v19-3-0"` or `<span class="vl">2</span>`
fn parse_verse_number(html: &str, label: &str) -> u16 {
    if let Some(pos) = html.find("id=\"v") {
        let rest = &html[pos + 5..];
        if let Some(end) = rest.find('"') {
            let id_str = &rest[..end];
            let mut parts = id_str.split('-');
            let _book = parts.next();
            let _chap = parts.next();
            if let Some(v_str) = parts.next() {
                if let Ok(v) = v_str.parse::<u16>() {
                    return v;
                }
            }
        }
    }
    // Fallback: if label is empty, it's a superscription (verse 0)
    let digits: String = html_to_plain_text(label)
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        0
    } else if label.contains("class=\"cl\"") {
        1
    } else {
        digits.parse().unwrap_or(1)
    }
}

/// Splits VerseCommentary HTML into individual StudyNoteData entries per `<p>` paragraph.
fn parse_study_commentary_html(html: &str) -> Vec<StudyNoteData> {
    let mut notes = Vec::new();
    let mut rest = html;

    while let Some(p_start) = rest.find("<p") {
        let after_p = &rest[p_start..];
        let Some(tag_end) = after_p.find('>') else {
            break;
        };
        let body_start = &after_p[tag_end + 1..];
        let (p_inner, advance) = if let Some(close) = body_start.find("</p>") {
            (&body_start[..close], p_start + tag_end + 1 + close + 4)
        } else {
            (body_start, rest.len())
        };
        rest = &rest[advance..];

        let citations = extract_jwpub_bible_links(p_inner);

        // Extract leading <strong>phrase</strong> if present near the start
        let (phrase, text) = if let Some(s_start) = p_inner.find("<strong>") {
            let prefix_clean = html_to_plain_text(&p_inner[..s_start]);
            if prefix_clean.is_empty() {
                if let Some(s_end) = p_inner[s_start + 8..].find("</strong>") {
                    let ph_raw = &p_inner[s_start + 8..s_start + 8 + s_end];
                    let rem_raw = &p_inner[s_start + 8 + s_end + 9..];
                    (html_to_plain_text(ph_raw), html_to_plain_text(rem_raw))
                } else {
                    (String::new(), html_to_plain_text(p_inner))
                }
            } else {
                (String::new(), html_to_plain_text(p_inner))
            }
        } else {
            (String::new(), html_to_plain_text(p_inner))
        };

        if !phrase.is_empty() || !text.is_empty() {
            notes.push(StudyNoteData {
                phrase,
                text,
                citations,
            });
        }
    }

    notes
}

/// Extracts clickable verse ranges from `href="jwpub://b/NWTR/40:1:8-40:1:8"`
fn extract_jwpub_bible_links(html: &str) -> Vec<VerseRange> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find("jwpub://b/") {
        let after = &rest[pos + 10..];
        let end = after.find(['"', '\'', ' ', '>']).unwrap_or(after.len());
        let link = &after[..end];
        rest = &after[end..];

        // Format: "NWTR/40:1:8-40:1:8" or "NWT/40:1:8-40:1:11"
        if let Some((_ver, coords)) = link.split_once('/') {
            let (left, right) = coords.split_once('-').unwrap_or((coords, coords));
            if let (Some(a), Some(b)) = (parse_bcv_triple(left), parse_bcv_triple(right)) {
                let range = if a.book == b.book && a.chapter == b.chapter {
                    VerseRange::new(a.book, a.chapter, a.verse, b.verse)
                } else {
                    VerseRange::single(a.book, a.chapter, a.verse)
                };
                if !out.contains(&range) {
                    out.push(range);
                }
            }
        }
    }
    out
}

fn parse_bcv_triple(s: &str) -> Option<VerseRef> {
    let mut parts = s.split(':');
    let book: u8 = parts.next()?.parse().ok()?;
    let chapter: u16 = parts.next()?.parse().ok()?;
    let verse: u16 = parts.next()?.parse().ok()?;
    if (1..=66).contains(&book) && chapter > 0 {
        Some(VerseRef::new(book, chapter, verse))
    } else {
        None
    }
}

/// Converts simple HTML fragment to clean, normalized UTF-8 plain text.
pub fn html_to_plain_text(html: &str) -> String {
    let mut raw = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut tag_buf = String::new();

    for ch in html.chars() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let t = tag_buf.trim().to_ascii_lowercase();
                if t == "br" || t == "br/" || t == "br /" || t == "/p" || t == "/div" {
                    raw.push(' ');
                }
                tag_buf.clear();
            } else {
                tag_buf.push(ch);
            }
        } else if ch == '<' {
            in_tag = true;
            tag_buf.clear();
        } else {
            raw.push(ch);
        }
    }

    let decoded = decode_html_entities(&raw);

    // Normalize whitespace & non-breaking spaces cleanly
    let mut out = String::with_capacity(decoded.len());
    let mut prev_space = true;
    for ch in decoded.chars() {
        let normalized = match ch {
            '\u{00a0}' | '\u{202f}' | '\u{2009}' | '\r' | '\n' | '\t' => ' ',
            '\u{00ad}' | '\u{200b}' => continue, // strip soft hyphens & zero-width spaces
            other => other,
        };
        if normalized == ' ' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(normalized);
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn decode_html_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        if ch == '&' {
            if let Some(semi_rel) = s[i + 1..].find(';') {
                if semi_rel <= 10 {
                    let entity = &s[i + 1..i + 1 + semi_rel];
                    let replacement = match entity {
                        "amp" => Some("&".to_string()),
                        "lt" => Some("<".to_string()),
                        "gt" => Some(">".to_string()),
                        "quot" => Some("\"".to_string()),
                        "apos" => Some("'".to_string()),
                        "nbsp" => Some(" ".to_string()),
                        "mdash" => Some("—".to_string()),
                        "ndash" => Some("–".to_string()),
                        "laquo" => Some("«".to_string()),
                        "raquo" => Some("»".to_string()),
                        _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                            u32::from_str_radix(&entity[2..], 16)
                                .ok()
                                .and_then(char::from_u32)
                                .map(|c| c.to_string())
                        }
                        _ if entity.starts_with('#') => entity[1..]
                            .parse::<u32>()
                            .ok()
                            .and_then(char::from_u32)
                            .map(|c| c.to_string()),
                        _ => None,
                    };
                    if let Some(rep) = replacement {
                        out.push_str(&rep);
                        let end_byte = i + 1 + semi_rel + 1;
                        while let Some(&(next_i, _)) = chars.peek() {
                            if next_i < end_byte {
                                chars.next();
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                }
            }
        }
        out.push(ch);
    }
    out
}
