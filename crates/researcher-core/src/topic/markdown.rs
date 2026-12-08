use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::bible::VerseRange;
use crate::error::{CoreError, CoreResult};
use crate::topic::model::{Block, Topic};

/// Serializes a Topic into clean, human-readable Markdown with YAML frontmatter.
/// Optional `revision_note` is written into frontmatter for `history/` snapshots.
pub fn serialize_topic_markdown(topic: &Topic, revision_note: Option<&str>) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("id: {}\n", topic.id));
    out.push_str(&format!("title: {}\n", quote_yaml(&topic.title)));
    out.push_str(&format!("created_at: {}\n", topic.created_at.to_rfc3339()));
    out.push_str(&format!("updated_at: {}\n", topic.updated_at.to_rfc3339()));
    if let Some(note) = revision_note {
        if !note.trim().is_empty() {
            out.push_str(&format!("revision_note: {}\n", quote_yaml(note.trim())));
        }
    }
    out.push_str("---\n");

    for block in &topic.blocks {
        out.push('\n');
        match block {
            Block::Heading { level, text } => {
                let hashes = "#".repeat((*level).clamp(1, 3) as usize);
                out.push_str(&format!("{hashes} {}\n", text.trim()));
            }
            Block::Paragraph { text } => {
                out.push_str(text.trim_end());
                out.push('\n');
            }
            Block::VerseCard {
                range,
                translation_id,
                cached_text,
                note,
            } => {
                let tr = translation_id.as_deref().unwrap_or("");
                out.push_str(&format!(
                    "> [!verse|{}|{}] **{}**\n",
                    range.canonical_key(),
                    tr,
                    range.full_label_uk()
                ));
                for line in cached_text.trim().lines() {
                    out.push_str(&format!("> {line}\n"));
                }
                if !note.trim().is_empty() {
                    out.push_str(">\n");
                    for line in note.trim().lines() {
                        out.push_str(&format!("> *Примітка:* {line}\n"));
                    }
                }
            }
            Block::Image {
                asset_path,
                caption,
            } => {
                let esc_cap = caption.replace(']', "\\]");
                out.push_str(&format!("![{esc_cap}]({asset_path})\n"));
            }
        }
    }

    out
}

/// Parses a Markdown file (including frontmatter) back into a Topic and optional revision_note.
pub fn parse_topic_markdown(input: &str) -> CoreResult<(Topic, String)> {
    let normalized = input.replace("\r\n", "\n");
    let (frontmatter, body) = split_frontmatter(&normalized);

    let mut id: Option<Uuid> = None;
    let mut title = String::new();
    let mut created_at: Option<DateTime<Utc>> = None;
    let mut updated_at: Option<DateTime<Utc>> = None;
    let mut revision_note = String::new();

    if let Some(fm) = frontmatter {
        for line in fm.lines() {
            let trimmed = line.trim();
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim();
                let val = unquote_yaml(v.trim());
                match key {
                    "id" => {
                        id = Uuid::parse_str(&val).ok();
                    }
                    "title" => {
                        title = val;
                    }
                    "created_at" => {
                        created_at = DateTime::parse_from_rfc3339(&val)
                            .ok()
                            .map(|d| d.with_timezone(&Utc));
                    }
                    "updated_at" => {
                        updated_at = DateTime::parse_from_rfc3339(&val)
                            .ok()
                            .map(|d| d.with_timezone(&Utc));
                    }
                    "revision_note" => {
                        revision_note = val;
                    }
                    _ => {}
                }
            }
        }
    }

    let blocks = parse_blocks(body);

    // Fallback title from first heading if frontmatter lacked one
    if title.is_empty() {
        for b in &blocks {
            if let Block::Heading { text, .. } = b {
                title = text.clone();
                break;
            }
        }
    }
    if title.is_empty() {
        title = "Без назви".to_string();
    }

    let now = Utc::now();
    let topic = Topic {
        id: id.unwrap_or_else(Uuid::now_v7),
        title,
        created_at: created_at.unwrap_or(now),
        updated_at: updated_at.unwrap_or(now),
        blocks,
    };

    Ok((topic, revision_note))
}

/// Helper for deterministic filename slug from Ukrainian/Latin title.
pub fn topic_filename(topic: &Topic) -> String {
    let slug = slugify(&topic.title);
    let short_id = &topic.id.to_string()[..8];
    if slug.is_empty() {
        format!("tema__{short_id}.md")
    } else {
        format!("{slug}__{short_id}.md")
    }
}

pub fn slugify(title: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true;
    for ch in title.trim().chars() {
        let piece: Option<&str> = match ch.to_lowercase().next().unwrap_or(ch) {
            'а' => Some("a"),
            'б' => Some("b"),
            'в' => Some("v"),
            'г' => Some("h"),
            'ґ' => Some("g"),
            'д' => Some("d"),
            'е' => Some("e"),
            'є' => Some("ye"),
            'ж' => Some("zh"),
            'з' => Some("z"),
            'и' => Some("y"),
            'і' => Some("i"),
            'ї' => Some("yi"),
            'й' => Some("y"),
            'к' => Some("k"),
            'л' => Some("l"),
            'м' => Some("m"),
            'н' => Some("n"),
            'о' => Some("o"),
            'п' => Some("p"),
            'р' => Some("r"),
            'с' => Some("s"),
            'т' => Some("t"),
            'у' => Some("u"),
            'ф' => Some("f"),
            'х' => Some("kh"),
            'ц' => Some("ts"),
            'ч' => Some("ch"),
            'ш' => Some("sh"),
            'щ' => Some("shch"),
            'ь' | '\'' | '’' | 'ʼ' => Some(""),
            'ю' => Some("yu"),
            'я' => Some("ya"),
            c if c.is_ascii_alphanumeric() => {
                out.push(c);
                prev_dash = false;
                None
            }
            _ => {
                if !prev_dash && !out.is_empty() {
                    out.push('-');
                    prev_dash = true;
                }
                None
            }
        };
        if let Some(s) = piece {
            if !s.is_empty() {
                out.push_str(s);
                prev_dash = false;
            }
        }
        if out.len() >= 48 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

fn split_frontmatter(s: &str) -> (Option<&str>, &str) {
    if let Some(rest) = s.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---\n") {
            return (Some(&rest[..end]), &rest[end + 5..]);
        }
        if let Some(end) = rest.find("\n---") {
            return (Some(&rest[..end]), &rest[end + 4..]);
        }
    }
    (None, s)
}

fn parse_blocks(body: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = body.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Heading (# / ## / ###)
        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&level) {
                let after = &trimmed[level..];
                if after.starts_with(' ') || after.is_empty() {
                    blocks.push(Block::Heading {
                        level: (level as u8).clamp(1, 3),
                        text: after.trim().to_string(),
                    });
                    i += 1;
                    continue;
                }
            }
        }

        // Image: ![caption](path)
        if trimmed.starts_with("![") && trimmed.ends_with(')') {
            if let Some((caption, path)) = parse_markdown_image(trimmed) {
                blocks.push(Block::Image {
                    asset_path: path,
                    caption,
                });
                i += 1;
                continue;
            }
        }

        // VerseCard callout: > [!verse|book:chap:v|translation] ...
        if let Some(header) = trimmed.strip_prefix("> [!verse|") {
            let mut card_lines = Vec::new();
            i += 1;
            while i < lines.len() {
                let next = lines[i].trim();
                if let Some(stripped) = next.strip_prefix('>') {
                    card_lines.push(stripped.trim_start().to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            if let Some(block) = parse_verse_card_block(header, &card_lines) {
                blocks.push(block);
                continue;
            }
        }

        // Paragraph: collect contiguous non-empty lines that don't start another block type
        let mut para_lines = vec![line];
        i += 1;
        while i < lines.len() {
            let next = lines[i];
            let nt = next.trim();
            if nt.is_empty()
                || nt.starts_with('#')
                || nt.starts_with("> [!verse|")
                || (nt.starts_with("![") && nt.ends_with(')'))
            {
                break;
            }
            para_lines.push(next);
            i += 1;
        }
        blocks.push(Block::Paragraph {
            text: para_lines.join("\n"),
        });
    }

    blocks
}

fn parse_verse_card_block(header: &str, quote_lines: &[String]) -> Option<Block> {
    let close_bracket = header.find(']')?;
    let meta = &header[..close_bracket];
    let mut parts = meta.split('|');
    let key = parts.next()?;
    let tr = parts.next().unwrap_or("").trim();
    let range = VerseRange::parse_canonical_key(key)?;

    let mut text_lines = Vec::new();
    let mut note_lines = Vec::new();
    let mut in_note = false;

    for line in quote_lines {
        if let Some(rest) = line.strip_prefix("*Примітка:*") {
            in_note = true;
            note_lines.push(rest.trim().to_string());
        } else if line.is_empty() && !text_lines.is_empty() {
            // separator before note
        } else if in_note {
            note_lines.push(line.clone());
        } else {
            text_lines.push(line.clone());
        }
    }

    Some(Block::VerseCard {
        range,
        translation_id: if tr.is_empty() {
            None
        } else {
            Some(tr.to_string())
        },
        cached_text: text_lines.join("\n"),
        note: note_lines.join("\n"),
    })
}

fn parse_markdown_image(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("![")?;
    let mid = rest.rfind("](")?;
    let caption = rest[..mid].replace("\\]", "]");
    let path = rest[mid + 2..rest.len() - 1].to_string();
    if path.is_empty() {
        None
    } else {
        Some((caption, path))
    }
}

fn quote_yaml(s: &str) -> String {
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ");
    format!("\"{escaped}\"")
}

fn unquote_yaml(s: &str) -> String {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

pub fn ensure_valid_topic(topic: &Topic) -> CoreResult<()> {
    if topic.title.trim().is_empty() {
        return Err(CoreError::InvalidFormat(
            "Назва теми не може бути порожньою".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_roundtrip() {
        let mut topic = Topic::new("Стан померлих");
        topic.blocks = vec![
            Block::Heading {
                level: 2,
                text: "Біблійний погляд".to_string(),
            },
            Block::Paragraph {
                text: "Смерть порівнюється зі сном (Ів 11:11).".to_string(),
            },
            Block::VerseCard {
                range: VerseRange::single(21, 9, 5),
                translation_id: Some("nwtsty_uk".to_string()),
                cached_text: "Живі знають, що помруть, а померлі нічого не знають.".to_string(),
                note: "Ключовий вірш для розмови.".to_string(),
            },
            Block::Image {
                asset_path: "assets/scheme.png".to_string(),
                caption: "Схема надії".to_string(),
            },
        ];

        let md = serialize_topic_markdown(&topic, Some("Початкова версія"));
        let (parsed, rev_note) = parse_topic_markdown(&md).unwrap();
        assert_eq!(rev_note, "Початкова версія");
        assert_eq!(parsed.id, topic.id);
        assert_eq!(parsed.title, topic.title);
        assert_eq!(parsed.blocks, topic.blocks);
    }
}
