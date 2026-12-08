use std::path::PathBuf;
use anyhow::{bail, Result};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        bail!("Використання: bible-importer <шлях_до_.jwpub> [шлях_до_vault]");
    }
    let jwpub_path = PathBuf::from(&args[1]);
    let vault_dir = args
        .get(2)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("vault"));

    println!("Імпортую {} → {} ...", jwpub_path.display(), vault_dir.display());
    let stats = bible_importer::import_jwpub_to_vault(&jwpub_path, &vault_dir)?;

    println!("Успішно імпортовано!");
    println!("  ID перекладу:         {}", stats.translation_id);
    println!("  Назва:                {}", stats.translation_name);
    println!("  Книг:                 {}", stats.books);
    println!("  Розділів:             {}", stats.chapters);
    println!("  Віршів:               {}", stats.verses);
    println!("  Виносок:              {}", stats.footnotes);
    println!("  Перехресних посилань: {}", stats.cross_refs);
    println!("  Навчальних приміток:  {}", stats.study_notes);
    println!("  Пунктів огляду:       {}", stats.outline_entries);
    Ok(())
}
