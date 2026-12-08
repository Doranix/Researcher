use crate::bible::books::{find_book_by_name, BOOKS};
use crate::bible::model::VerseRange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextReferenceMatch {
    pub byte_start: usize,
    pub byte_end: usize,
    pub matched_text: String,
    pub range: VerseRange,
}

/// Parses a single user-entered Bible reference like:
/// - "Бт 1:1"
/// - "Буття 1:1-3"
/// - "1 Кр 13:4–7"
/// - "Ів 3:16"
/// - "Юд 3" (single-chapter book)
/// - "Пс 23" (chapter-only -> defaults to verse 1 when `allow_chapter_only` is true)
pub fn parse_reference(input: &str) -> Option<VerseRange> {
    parse_reference_opts(input, false)
}

pub fn parse_reference_or_chapter(input: &str) -> Option<VerseRange> {
    parse_reference_opts(input, true)
}

fn parse_reference_opts(input: &str, allow_chapter_only: bool) -> Option<VerseRange> {
    let trimmed = input.trim().trim_matches(|c| matches!(c, '(' | ')' | '[' | ']' | '.' | ',' | ';'));
    if trimmed.is_empty() {
        return None;
    }

    // Find split between book name and numeric chapter:verse suffix.
    // Careful: books can start with 1/2/3 (e.g., "1 Кр 13:4", "1Кр 13:4").
    let chars: Vec<(usize, char)> = trimmed.char_indices().collect();
    let mut num_start_byte: Option<usize> = None;

    for i in 1..chars.len() {
        let (byte_idx, ch) = chars[i];
        if ch.is_ascii_digit() {
            // Must be preceded by whitespace or letter (after a book abbreviation),
            // AND there must be at least one letter before it.
            let prefix = &trimmed[..byte_idx];
            if prefix.chars().any(|c| c.is_alphabetic()) {
                // Verify rest starts with chapter[:verse[-verse]]
                let suffix = trimmed[byte_idx..].trim();
                if parse_chapter_verse_part(suffix, false, true).is_some() {
                    num_start_byte = Some(byte_idx);
                    break;
                }
            }
        }
    }

    let split_at = num_start_byte?;
    let book_part = trimmed[..split_at].trim();
    let num_part = trimmed[split_at..].trim();

    let book = find_book_by_name(book_part)?;
    let (chapter, start_verse, end_verse) =
        parse_chapter_verse_part(num_part, book.single_chapter, allow_chapter_only)?;

    Some(VerseRange::new(book.number, chapter, start_verse, end_verse))
}

fn parse_chapter_verse_part(
    s: &str,
    single_chapter: bool,
    allow_chapter_only: bool,
) -> Option<(u16, u16, u16)> {
    let clean = s.trim().trim_end_matches(|c| matches!(c, '.' | ',' | ';' | ')'));
    if clean.is_empty() {
        return None;
    }

    if let Some((chap_str, verse_part)) = clean.split_once(':') {
        let chapter: u16 = chap_str.trim().parse().ok()?;
        if chapter == 0 || chapter > 150 {
            return None;
        }
        let (start_v, end_v) = parse_verse_span(verse_part)?;
        return Some((chapter, start_v, end_v));
    }

    // No colon: either single-chapter book ("Юд 3", "Юд 3-5") or chapter-only ("Пс 23")
    if single_chapter {
        if let Some((start_v, end_v)) = parse_verse_span(clean) {
            return Some((1, start_v, end_v));
        }
    }

    if allow_chapter_only {
        if let Ok(chapter) = clean.parse::<u16>() {
            if (1..=150).contains(&chapter) {
                return Some((chapter, 1, 1));
            }
        }
    }

    None
}

fn parse_verse_span(s: &str) -> Option<(u16, u16)> {
    let trimmed = s.trim();
    let sep = trimmed.find(|c| matches!(c, '-' | '–' | '—'));
    if let Some(idx) = sep {
        let a_str = trimmed[..idx].trim();
        let rest = &trimmed[idx..];
        let sep_len = rest.chars().next()?.len_utf8();
        let b_str = rest[sep_len..].trim();
        let a: u16 = a_str.parse().ok()?;
        let b: u16 = b_str.parse().ok()?;
        if a <= 176 && b <= 176 && b >= a {
            return Some((a, b));
        }
        return None;
    }

    // Also handle "3, 4" as 3..=4 when consecutive
    if let Some((a_str, b_str)) = trimmed.split_once(',') {
        if let (Ok(a), Ok(b)) = (a_str.trim().parse::<u16>(), b_str.trim().parse::<u16>()) {
            if a <= 176 && b <= 176 && b == a + 1 {
                return Some((a, b));
            }
        }
    }

    let v: u16 = trimmed.parse().ok()?;
    if v <= 176 {
        Some((v, v))
    } else {
        None
    }
}

/// Scans free-form Ukrainian text and extracts all Bible references (e.g., "Ів 3:16", "1 Кр 13:4–7", "Римлян 5:8").
pub fn extract_all_references(text: &str) -> Vec<TextReferenceMatch> {
    // Build sorted candidate aliases (longest first) lazily or directly
    let mut candidates: Vec<(String, u8, bool)> = Vec::with_capacity(512);
    for b in &BOOKS {
        candidates.push((b.name.to_lowercase(), b.number, b.single_chapter));
        candidates.push((b.short_name.to_lowercase(), b.number, b.single_chapter));
        for alias in b.aliases {
            candidates.push((alias.to_lowercase(), b.number, b.single_chapter));
        }
    }
    candidates.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    candidates.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);

    let lower = text.to_lowercase();
    // Map byte positions cleanly only when lower has same length; to handle Unicode case-folding safely,
    // collect char byte offsets for original text and lowercased slices per char.
    let orig_chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut matches: Vec<TextReferenceMatch> = Vec::new();
    let mut char_i = 0usize;

    while char_i < orig_chars.len() {
        let (byte_start, ch) = orig_chars[char_i];

        // Boundary check before start of potential reference
        if char_i > 0 {
            let prev = orig_chars[char_i - 1].1;
            if prev.is_alphanumeric() {
                char_i += 1;
                continue;
            }
        }

        if !(ch.is_alphabetic() || matches!(ch, '1' | '2' | '3')) {
            char_i += 1;
            continue;
        }

        // Slice starting at byte_start (bounded to max 60 chars to keep scanning O(N))
        let max_end_idx = (char_i + 64).min(orig_chars.len());
        let slice_end_byte = if max_end_idx < orig_chars.len() {
            orig_chars[max_end_idx].0
        } else {
            text.len()
        };
        let window = &text[byte_start..slice_end_byte];
        let window_lower = window.to_lowercase();

        let mut found: Option<(usize, VerseRange)> = None;

        for (alias, book_num, single_ch) in &candidates {
            if !window_lower.starts_with(alias.as_str()) {
                continue;
            }
            // Find corresponding byte length in original window
            let alias_char_len = alias.chars().count();
            let after_book_byte = match window.char_indices().nth(alias_char_len) {
                Some((b, _)) => b,
                None => continue,
            };

            let rest = &window[after_book_byte..];
            // Optional dot after abbreviation (e.g. "Ів. 3:16") then whitespace
            let mut offset = 0usize;
            if rest.starts_with('.') {
                offset += 1;
            }
            let after_dot = &rest[offset..];
            let ws_len: usize = after_dot
                .chars()
                .take_while(|c| c.is_whitespace())
                .map(|c| c.len_utf8())
                .sum();
            if ws_len == 0 {
                continue;
            }
            offset += ws_len;
            let num_slice = &rest[offset..];

            if let Some((num_bytes, chap, sv, ev)) = parse_leading_chap_verse(num_slice, *single_ch)
            {
                let total_bytes = after_book_byte + offset + num_bytes;
                found = Some((total_bytes, VerseRange::new(*book_num, chap, sv, ev)));
                break;
            }
        }

        if let Some((total_bytes, range)) = found {
            let byte_end = byte_start + total_bytes;
            matches.push(TextReferenceMatch {
                byte_start,
                byte_end,
                matched_text: text[byte_start..byte_end].to_string(),
                range,
            });
            // Advance char_i past byte_end
            while char_i < orig_chars.len() && orig_chars[char_i].0 < byte_end {
                char_i += 1;
            }
        } else {
            char_i += 1;
        }
    }

    let _ = lower;
    matches
}

fn parse_leading_chap_verse(s: &str, single_chapter: bool) -> Option<(usize, u16, u16, u16)> {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let first_num: u16 = s[..i].parse().ok()?;
    if first_num == 0 || first_num > 176 {
        return None;
    }

    if i < bytes.len() && bytes[i] == b':' {
        if first_num > 150 {
            return None;
        }
        i += 1;
        let v1_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == v1_start {
            return None;
        }
        let v1: u16 = s[v1_start..i].parse().ok()?;
        if v1 > 176 {
            return None;
        }
        let mut end_byte = i;
        let mut v2 = v1;

        // Optional range "-N" or "–N"
        let tail = &s[i..];
        if let Some(dash) = tail.chars().next() {
            if matches!(dash, '-' | '–' | '—') {
                let dlen = dash.len_utf8();
                let mut j = i + dlen;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > i + dlen {
                    if let Ok(parsed_v2) = s[i + dlen..j].parse::<u16>() {
                        if parsed_v2 >= v1 && parsed_v2 <= 176 {
                            v2 = parsed_v2;
                            end_byte = j;
                        }
                    }
                }
            }
        }
        return Some((end_byte, first_num, v1, v2));
    }

    if single_chapter {
        let v1 = first_num;
        let mut end_byte = i;
        let mut v2 = v1;
        let tail = &s[i..];
        if let Some(dash) = tail.chars().next() {
            if matches!(dash, '-' | '–' | '—') {
                let dlen = dash.len_utf8();
                let mut j = i + dlen;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > i + dlen {
                    if let Ok(parsed_v2) = s[i + dlen..j].parse::<u16>() {
                        if parsed_v2 >= v1 && parsed_v2 <= 176 {
                            v2 = parsed_v2;
                            end_byte = j;
                        }
                    }
                }
            }
        }
        // Make sure it's not immediately followed by a letter (e.g. "Юд 100кг")
        if end_byte < s.len() && s[end_byte..].chars().next().is_some_and(|c| c.is_alphabetic()) {
            return None;
        }
        return Some((end_byte, 1, v1, v2));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_references() {
        assert_eq!(parse_reference("Бт 1:1"), Some(VerseRange::single(1, 1, 1)));
        assert_eq!(
            parse_reference("Буття 1:1-3"),
            Some(VerseRange::new(1, 1, 1, 3))
        );
        assert_eq!(
            parse_reference("1 Кр 13:4–7"),
            Some(VerseRange::new(46, 13, 4, 7))
        );
        assert_eq!(
            parse_reference("1Кр 13:4"),
            Some(VerseRange::single(46, 13, 4))
        );
        assert_eq!(
            parse_reference("Ів 3:16"),
            Some(VerseRange::single(43, 3, 16))
        );
        assert_eq!(
            parse_reference("Об’явлення 21:3-4"),
            Some(VerseRange::new(66, 21, 3, 4))
        );
        assert_eq!(parse_reference("Юд 3"), Some(VerseRange::single(65, 1, 3)));
        assert_eq!(
            parse_reference_or_chapter("Пс 83"),
            Some(VerseRange::single(19, 83, 1))
        );
    }

    #[test]
    fn test_extract_all_references() {
        let text = "Бог є любов (1 Ів 4:8), як видно з Ів 3:16 та Римлян 5:8–10, а також Юд 3.";
        let found = extract_all_references(text);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0].range, VerseRange::single(62, 4, 8));
        assert_eq!(found[1].range, VerseRange::single(43, 3, 16));
        assert_eq!(found[2].range, VerseRange::new(45, 5, 8, 10));
        assert_eq!(found[3].range, VerseRange::single(65, 1, 3));
    }
}
