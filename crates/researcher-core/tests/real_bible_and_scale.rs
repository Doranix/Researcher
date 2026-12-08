use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use researcher_core::bible::{VerseRange, VerseRef};
use researcher_core::topic::{Block, SaveOptions, Topic};
use researcher_core::Vault;
use uuid::Uuid;

#[test]
fn test_scale_1000_topics_search_and_graph_speed() {
    let dir = std::env::temp_dir().join(format!("researcher_scale_1000_{}", Uuid::now_v7()));
    fs::create_dir_all(&dir).unwrap();

    // Write 1000 Markdown files directly to simulate an existing large vault
    let topics_dir = dir.join("topics");
    fs::create_dir_all(&topics_dir).unwrap();

    for i in 0..1000usize {
        let mut t = Topic::new(format!("Дослідження теми №{} про Царство", i + 1));
        let chap = ((i % 20) + 1) as u16;
        let verse = ((i % 25) + 1) as u16;
        t.blocks = vec![
            Block::Heading {
                level: 2,
                text: format!("Розбір пункту {}", i + 1),
            },
            Block::Paragraph {
                text: format!(
                    "Ключова думка для теми {}. Дивіться також Мт 24:14 та Пс {}:{}.",
                    i + 1,
                    chap,
                    verse
                ),
            },
            Block::VerseCard {
                range: VerseRange::single(43, 3, 16),
                translation_id: Some("nwtsty_uk".to_string()),
                cached_text: "Бог так полюбив світ, що віддав свого єдинородного Сина.".to_string(),
                note: String::new(),
            },
        ];
        if i == 777 {
            t.title = "Стан померлих і надія на воскресіння".to_string();
            t.blocks.push(Block::Paragraph {
                text: "Унікальне пояснення щодо Ек 9:5 та Ів 5:28.".to_string(),
            });
        }
        let fname = researcher_core::topic::topic_filename(&t);
        let md = researcher_core::topic::serialize_topic_markdown(&t, None);
        fs::write(topics_dir.join(fname), md).unwrap();
    }

    let t0 = Instant::now();
    let vault = Vault::open(&dir).unwrap();
    let open_ms = t0.elapsed().as_millis();
    assert_eq!(vault.list_topics().unwrap().len(), 1000);

    let t1 = Instant::now();
    let hits = vault.search_topics("воскресіння", 20).unwrap();
    let search_us = t1.elapsed().as_micros();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].summary.title, "Стан померлих і надія на воскресіння");

    let t2 = Instant::now();
    let ref_hits = vault.search_topics("Ек 9:5", 20).unwrap();
    let ref_us = t2.elapsed().as_micros();
    assert_eq!(ref_hits.len(), 1);
    assert_eq!(ref_hits[0].summary.title, "Стан померлих і надія на воскресіння");

    let linked_mt = vault.topics_for_verse(VerseRef::new(40, 24, 14)).unwrap();
    assert_eq!(linked_mt.len(), 1000);

    println!(
        "1000 topics indexed in {open_ms} ms | FTS search: {search_us} µs | Verse-ref search: {ref_us} µs"
    );
    assert!(search_us < 100_000, "Search should stay under 100ms");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_real_imported_bible_search_with_stress_marks() {
    let workspace_vault = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("vault");

    if !workspace_vault.join("bibles/nwtsty_uk/manifest.json").exists() {
        eprintln!("Skipping real Bible test: vault/bibles/nwtsty_uk not found");
        return;
    }

    let t0 = Instant::now();
    let mut vault = Vault::open(&workspace_vault).unwrap();
    let open_ms = t0.elapsed().as_millis();

    let tr = vault.default_translation_id().unwrap().to_string();
    assert_eq!(tr, "nwtsty_uk");

    // 1. Exact phrase -> Verse lookup (NWT wording)
    let t1 = Instant::now();
    let hits = vault.search_verses(&tr, "настільки любить світ", 5).unwrap();
    let search_ms = t1.elapsed().as_millis();
    assert!(!hits.is_empty());
    assert_eq!(hits[0].verse_ref, VerseRef::new(43, 3, 16));

    // 1b. Fuzzy recall ("Бог так полюбив світ єдинородного Сина" surfaces John 3:16 & 1 John 4:9 in top-5 via relaxed OR!)
    let fuzzy_hits = vault
        .search_verses(&tr, "Бог так полюбив світ єдинородного Сина", 5)
        .unwrap();
    assert!(!fuzzy_hits.is_empty());
    assert!(fuzzy_hits
        .iter()
        .any(|h| h.verse_ref == VerseRef::new(43, 3, 16)));

    // 2. Accent-insensitive lookup ("Капернаум" matches "Капернау́м")
    let acc_hits = vault.search_verses(&tr, "Капернаум", 10).unwrap();
    assert!(!acc_hits.is_empty());

    // 3. Address -> Verse range lookup
    let range_quote = vault
        .format_verse_quote(&tr, VerseRange::new(1, 1, 1, 2))
        .unwrap();
    assert!(range_quote.contains("На початку Бог створив"));

    // 4. Verify study notes, footnotes & cross_refs loaded for Matthew 1:1
    let mt1 = vault.get_chapter(&tr, 40, 1).unwrap();
    let v1 = mt1.verses.iter().find(|v| v.verse == 1).unwrap();
    assert!(!v1.footnotes.is_empty());
    assert!(!v1.cross_refs.is_empty());
    assert!(!v1.study_notes.is_empty());

    println!(
        "Real 31,194-verse Bible vault open+index: {open_ms} ms | FTS search: {search_ms} ms"
    );

    // Ensure SaveOptions import is tested with clean compile
    let _ = SaveOptions::default();
}
