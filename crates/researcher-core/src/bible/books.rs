use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BookGroup {
    Pentateuch,
    Historical,
    Poetic,
    MajorProphets,
    MinorProphets,
    GospelsActs,
    Letters,
    Revelation,
}

impl BookGroup {
    pub fn title_uk(self) -> &'static str {
        match self {
            BookGroup::Pentateuch => "П’ятикнижжя",
            BookGroup::Historical => "Історичні",
            BookGroup::Poetic => "Поетичні",
            BookGroup::MajorProphets => "Великі пророки",
            BookGroup::MinorProphets => "Малі пророки",
            BookGroup::GospelsActs => "Євангелія та Дії",
            BookGroup::Letters => "Листи",
            BookGroup::Revelation => "Об’явлення",
        }
    }

    pub fn is_hebrew_scriptures(self) -> bool {
        matches!(
            self,
            BookGroup::Pentateuch
                | BookGroup::Historical
                | BookGroup::Poetic
                | BookGroup::MajorProphets
                | BookGroup::MinorProphets
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BookMeta {
    pub number: u8,
    pub slug: &'static str,
    pub short_name: &'static str,
    pub name: &'static str,
    pub group: BookGroup,
    pub single_chapter: bool,
    pub aliases: &'static [&'static str],
}

pub const BOOKS: [BookMeta; 66] = [
    BookMeta { number: 1, slug: "genesis", short_name: "Бт", name: "Буття", group: BookGroup::Pentateuch, single_chapter: false, aliases: &["бт", "бут", "буття", "книга буття", "gen", "genesis", "быт"] },
    BookMeta { number: 2, slug: "exodus", short_name: "Вх", name: "Вихід", group: BookGroup::Pentateuch, single_chapter: false, aliases: &["вх", "вих", "вихід", "книга вихід", "ex", "exod", "exodus", "исх"] },
    BookMeta { number: 3, slug: "leviticus", short_name: "Лв", name: "Левіт", group: BookGroup::Pentateuch, single_chapter: false, aliases: &["лв", "лев", "левіт", "левит", "книга левіт", "lev", "leviticus"] },
    BookMeta { number: 4, slug: "numbers", short_name: "Чс", name: "Числа", group: BookGroup::Pentateuch, single_chapter: false, aliases: &["чс", "чис", "числа", "книга числа", "num", "numbers"] },
    BookMeta { number: 5, slug: "deuteronomy", short_name: "Пв", name: "Повторення Закону", group: BookGroup::Pentateuch, single_chapter: false, aliases: &["пв", "повт", "повт. зак.", "повторення закону", "повторення", "втор", "второзаконня", "deut", "deuteronomy"] },

    BookMeta { number: 6, slug: "joshua", short_name: "ІсН", name: "Ісуса Навина", group: BookGroup::Historical, single_chapter: false, aliases: &["існ", "іс. н.", "ісус навин", "ісуса навина", "навин", "навина", "книга ісуса навина", "josh", "joshua"] },
    BookMeta { number: 7, slug: "judges", short_name: "Сд", name: "Суддів", group: BookGroup::Historical, single_chapter: false, aliases: &["сд", "суд", "суддів", "судді", "книга суддів", "judg", "judges"] },
    BookMeta { number: 8, slug: "ruth", short_name: "Рт", name: "Рут", group: BookGroup::Historical, single_chapter: false, aliases: &["рт", "рут", "руф", "рута", "книга рут", "ruth"] },
    BookMeta { number: 9, slug: "1_samuel", short_name: "1См", name: "1 Самуїла", group: BookGroup::Historical, single_chapter: false, aliases: &["1см", "1 см", "1сам", "1 сам", "1 самуїла", "перша самуїла", "перша книга самуїла", "1sam", "1 sam", "1 samuel"] },
    BookMeta { number: 10, slug: "2_samuel", short_name: "2См", name: "2 Самуїла", group: BookGroup::Historical, single_chapter: false, aliases: &["2см", "2 см", "2сам", "2 сам", "2 самуїла", "друга самуїла", "друга книга самуїла", "2sam", "2 sam", "2 samuel"] },
    BookMeta { number: 11, slug: "1_kings", short_name: "1Цр", name: "1 Царів", group: BookGroup::Historical, single_chapter: false, aliases: &["1цр", "1 цр", "1цар", "1 цар", "1 царів", "перша царів", "перша книга царів", "1ki", "1kgs", "1 kings"] },
    BookMeta { number: 12, slug: "2_kings", short_name: "2Цр", name: "2 Царів", group: BookGroup::Historical, single_chapter: false, aliases: &["2цр", "2 цр", "2цар", "2 цар", "2 царів", "друга царів", "друга книга царів", "2ki", "2kgs", "2 kings"] },
    BookMeta { number: 13, slug: "1_chronicles", short_name: "1Хр", name: "1 Хронік", group: BookGroup::Historical, single_chapter: false, aliases: &["1хр", "1 хр", "1хрон", "1 хрон", "1 хронік", "перша хронік", "перша книга хронік", "1 пар", "1chr", "1 chronicles"] },
    BookMeta { number: 14, slug: "2_chronicles", short_name: "2Хр", name: "2 Хронік", group: BookGroup::Historical, single_chapter: false, aliases: &["2хр", "2 хр", "2хрон", "2 хрон", "2 хронік", "друга хронік", "друга книга хронік", "2 пар", "2chr", "2 chronicles"] },
    BookMeta { number: 15, slug: "ezra", short_name: "Езд", name: "Ездри", group: BookGroup::Historical, single_chapter: false, aliases: &["езд", "ездра", "ездри", "книга ездри", "ezra"] },
    BookMeta { number: 16, slug: "nehemiah", short_name: "Не", name: "Неемії", group: BookGroup::Historical, single_chapter: false, aliases: &["не", "неєм", "неем", "неемії", "неемія", "неємії", "книга неемії", "neh", "nehemiah"] },
    BookMeta { number: 17, slug: "esther", short_name: "Ес", name: "Естер", group: BookGroup::Historical, single_chapter: false, aliases: &["ес", "ест", "естер", "есфір", "книга естер", "esth", "esther"] },

    BookMeta { number: 18, slug: "job", short_name: "Йв", name: "Йова", group: BookGroup::Poetic, single_chapter: false, aliases: &["йв", "йов", "йова", "іова", "книга йова", "job"] },
    BookMeta { number: 19, slug: "psalms", short_name: "Пс", name: "Псалми", group: BookGroup::Poetic, single_chapter: false, aliases: &["пс", "псал", "псалом", "псалми", "псалмів", "книга псалми", "ps", "psa", "psalm", "psalms"] },
    BookMeta { number: 20, slug: "proverbs", short_name: "Пр", name: "Прислів’я", group: BookGroup::Poetic, single_chapter: false, aliases: &["пр", "прис", "присл", "прислівя", "прислів'я", "прислів’я", "прип", "приповісті", "книга прислів'я", "prov", "proverbs"] },
    BookMeta { number: 21, slug: "ecclesiastes", short_name: "Ек", name: "Екклезіаста", group: BookGroup::Poetic, single_chapter: false, aliases: &["ек", "екк", "еккл", "екклезіаст", "екклезіаста", "еклезіаст", "еклезіаста", "книга екклезіаста", "eccl", "ecclesiastes"] },
    BookMeta { number: 22, slug: "song_of_solomon", short_name: "Псн", name: "Пісня над піснями", group: BookGroup::Poetic, single_chapter: false, aliases: &["псн", "пісн", "пісня", "пісня над піснями", "пісня пісень", "song", "ca", "cant"] },

    BookMeta { number: 23, slug: "isaiah", short_name: "Іс", name: "Ісаї", group: BookGroup::MajorProphets, single_chapter: false, aliases: &["іс", "ісая", "ісаї", "книга ісаї", "isa", "isaiah", "ис"] },
    BookMeta { number: 24, slug: "jeremiah", short_name: "Єр", name: "Єремії", group: BookGroup::MajorProphets, single_chapter: false, aliases: &["єр", "єрем", "єремія", "єремії", "книга єремії", "jer", "jeremiah", "иер"] },
    BookMeta { number: 25, slug: "lamentations", short_name: "Пл", name: "Плач Єремії", group: BookGroup::MajorProphets, single_chapter: false, aliases: &["пл", "плач", "плач єремії", "пл єр", "книга плач єремії", "lam", "lamentations"] },
    BookMeta { number: 26, slug: "ezekiel", short_name: "Єз", name: "Єзекіїля", group: BookGroup::MajorProphets, single_chapter: false, aliases: &["єз", "єзек", "єзекіїль", "єзекіїля", "книга єзекіїля", "ezek", "ezekiel", "иез"] },
    BookMeta { number: 27, slug: "daniel", short_name: "Дн", name: "Даниїла", group: BookGroup::MajorProphets, single_chapter: false, aliases: &["дн", "дан", "даниїл", "даниїла", "даніїла", "книга даниїла", "dan", "daniel"] },

    BookMeta { number: 28, slug: "hosea", short_name: "Ос", name: "Осії", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["ос", "осія", "осії", "книга осії", "hos", "hosea"] },
    BookMeta { number: 29, slug: "joel", short_name: "Йл", name: "Йоіла", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["йл", "йоіл", "йоіла", "йоїл", "йоїла", "книга йоіла", "joel"] },
    BookMeta { number: 30, slug: "amos", short_name: "Ам", name: "Амоса", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["ам", "амос", "амоса", "книга амоса", "amos"] },
    BookMeta { number: 31, slug: "obadiah", short_name: "Ов", name: "Овдія", group: BookGroup::MinorProphets, single_chapter: true, aliases: &["ов", "овд", "овдій", "овдія", "авдія", "книга овдія", "ob", "obad", "obadiah"] },
    BookMeta { number: 32, slug: "jonah", short_name: "Йн", name: "Йони", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["йн", "йона", "йони", "книга йони", "jon", "jonah"] },
    BookMeta { number: 33, slug: "micah", short_name: "Мх", name: "Михея", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["мх", "мих", "михей", "михея", "книга михея", "mic", "micah"] },
    BookMeta { number: 34, slug: "nahum", short_name: "Нм", name: "Наума", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["нм", "наум", "наума", "книга наума", "nah", "nahum"] },
    BookMeta { number: 35, slug: "habakkuk", short_name: "Ав", name: "Авакума", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["ав", "авак", "авакум", "авакума", "книга авакума", "hab", "habakkuk"] },
    BookMeta { number: 36, slug: "zephaniah", short_name: "Сф", name: "Софонії", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["сф", "соф", "софонія", "софонії", "книга софонії", "zeph", "zephaniah"] },
    BookMeta { number: 37, slug: "haggai", short_name: "Ог", name: "Огія", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["ог", "огій", "огія", "аггея", "книга огія", "hag", "haggai"] },
    BookMeta { number: 38, slug: "zechariah", short_name: "Зх", name: "Захарія", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["зх", "зах", "захарій", "захарія", "захарії", "книга захарія", "zech", "zechariah"] },
    BookMeta { number: 39, slug: "malachi", short_name: "Мл", name: "Малахії", group: BookGroup::MinorProphets, single_chapter: false, aliases: &["мл", "мал", "малахія", "малахії", "книга малахії", "mal", "malachi"] },

    BookMeta { number: 40, slug: "matthew", short_name: "Мт", name: "Матвія", group: BookGroup::GospelsActs, single_chapter: false, aliases: &["мт", "мат", "матв", "матвій", "матвія", "євангеліє від матвія", "matt", "mt", "matthew", "мф"] },
    BookMeta { number: 41, slug: "mark", short_name: "Мр", name: "Марка", group: BookGroup::GospelsActs, single_chapter: false, aliases: &["мр", "мар", "марк", "марка", "євангеліє від марка", "mk", "mr", "mark"] },
    BookMeta { number: 42, slug: "luke", short_name: "Лк", name: "Луки", group: BookGroup::GospelsActs, single_chapter: false, aliases: &["лк", "лук", "лука", "луки", "євангеліє від луки", "lk", "lu", "luke"] },
    BookMeta { number: 43, slug: "john", short_name: "Ів", name: "Івана", group: BookGroup::GospelsActs, single_chapter: false, aliases: &["ів", "іван", "івана", "йоан", "йоана", "євангеліє від івана", "jn", "joh", "john", "ин"] },
    BookMeta { number: 44, slug: "acts", short_name: "Дії", name: "Дії", group: BookGroup::GospelsActs, single_chapter: false, aliases: &["дії", "дій", "діяння", "дії апостолів", "acts", "ac", "деян"] },

    BookMeta { number: 45, slug: "romans", short_name: "Рм", name: "Римлян", group: BookGroup::Letters, single_chapter: false, aliases: &["рм", "рим", "римл", "римлян", "лист до римлян", "rom", "ro", "romans"] },
    BookMeta { number: 46, slug: "1_corinthians", short_name: "1Кр", name: "1 Коринфян", group: BookGroup::Letters, single_chapter: false, aliases: &["1кр", "1 кр", "1кор", "1 кор", "1 коринфян", "1 коринтян", "перший лист до коринфян", "1cor", "1 cor", "1 corinthians"] },
    BookMeta { number: 47, slug: "2_corinthians", short_name: "2Кр", name: "2 Коринфян", group: BookGroup::Letters, single_chapter: false, aliases: &["2кр", "2 кр", "2кор", "2 кор", "2 коринфян", "2 коринтян", "другий лист до коринфян", "2cor", "2 cor", "2 corinthians"] },
    BookMeta { number: 48, slug: "galatians", short_name: "Гл", name: "Галатів", group: BookGroup::Letters, single_chapter: false, aliases: &["гл", "гал", "галатів", "лист до галатів", "gal", "galatians"] },
    BookMeta { number: 49, slug: "ephesians", short_name: "Еф", name: "Ефесян", group: BookGroup::Letters, single_chapter: false, aliases: &["еф", "ефес", "ефесян", "лист до ефесян", "eph", "ephesians"] },
    BookMeta { number: 50, slug: "philippians", short_name: "Флп", name: "Філіппійців", group: BookGroup::Letters, single_chapter: false, aliases: &["флп", "філ", "філіппійців", "филип'ян", "лист до філіппійців", "phil", "php", "philippians"] },
    BookMeta { number: 51, slug: "colossians", short_name: "Кл", name: "Колоссян", group: BookGroup::Letters, single_chapter: false, aliases: &["кл", "кол", "колоссян", "колосян", "лист до колоссян", "col", "colossians"] },
    BookMeta { number: 52, slug: "1_thessalonians", short_name: "1Фс", name: "1 Фессалонікійців", group: BookGroup::Letters, single_chapter: false, aliases: &["1фс", "1 фс", "1фес", "1 фес", "1 фессалонікійців", "1 солунян", "перший лист до фессалонікійців", "1th", "1thess", "1 thessalonians"] },
    BookMeta { number: 53, slug: "2_thessalonians", short_name: "2Фс", name: "2 Фессалонікійців", group: BookGroup::Letters, single_chapter: false, aliases: &["2фс", "2 фс", "2фес", "2 фес", "2 фессалонікійців", "2 солунян", "другий лист до фессалонікійців", "2th", "2thess", "2 thessalonians"] },
    BookMeta { number: 54, slug: "1_timothy", short_name: "1Тм", name: "1 Тимофія", group: BookGroup::Letters, single_chapter: false, aliases: &["1тм", "1 тм", "1тим", "1 тим", "1 тимофія", "1 тимотея", "перший лист до тимофія", "1ti", "1tim", "1 timothy"] },
    BookMeta { number: 55, slug: "2_timothy", short_name: "2Тм", name: "2 Тимофія", group: BookGroup::Letters, single_chapter: false, aliases: &["2тм", "2 тм", "2тим", "2 тим", "2 тимофія", "2 тимотея", "другий лист до тимофія", "2ti", "2tim", "2 timothy"] },
    BookMeta { number: 56, slug: "titus", short_name: "Тит", name: "Тита", group: BookGroup::Letters, single_chapter: false, aliases: &["тит", "тита", "лист до тита", "tit", "titus"] },
    BookMeta { number: 57, slug: "philemon", short_name: "Флм", name: "Филимона", group: BookGroup::Letters, single_chapter: true, aliases: &["флм", "фил", "филимон", "филимона", "лист до филимона", "phm", "phlm", "philemon"] },
    BookMeta { number: 58, slug: "hebrews", short_name: "Єв", name: "Євреїв", group: BookGroup::Letters, single_chapter: false, aliases: &["єв", "євр", "євреїв", "лист до євреїв", "heb", "hebrews", "евр"] },
    BookMeta { number: 59, slug: "james", short_name: "Як", name: "Якова", group: BookGroup::Letters, single_chapter: false, aliases: &["як", "яків", "якова", "лист якова", "jas", "jam", "james", "иак"] },
    BookMeta { number: 60, slug: "1_peter", short_name: "1Пт", name: "1 Петра", group: BookGroup::Letters, single_chapter: false, aliases: &["1пт", "1 пт", "1пет", "1 пет", "1 петра", "перший лист петра", "1pe", "1pet", "1 peter"] },
    BookMeta { number: 61, slug: "2_peter", short_name: "2Пт", name: "2 Петра", group: BookGroup::Letters, single_chapter: false, aliases: &["2пт", "2 пт", "2пет", "2 пет", "2 петра", "другий лист петра", "2pe", "2pet", "2 peter"] },
    BookMeta { number: 62, slug: "1_john", short_name: "1Ів", name: "1 Івана", group: BookGroup::Letters, single_chapter: false, aliases: &["1ів", "1 ів", "1іван", "1 івана", "1 йоана", "перший лист івана", "1jn", "1joh", "1 john", "1ин"] },
    BookMeta { number: 63, slug: "2_john", short_name: "2Ів", name: "2 Івана", group: BookGroup::Letters, single_chapter: true, aliases: &["2ів", "2 ів", "2іван", "2 івана", "2 йоана", "другий лист івана", "2jn", "2joh", "2 john", "2ин"] },
    BookMeta { number: 64, slug: "3_john", short_name: "3Ів", name: "3 Івана", group: BookGroup::Letters, single_chapter: true, aliases: &["3ів", "3 ів", "3іван", "3 івана", "3 йоана", "третій лист івана", "3jn", "3joh", "3 john", "3ин"] },
    BookMeta { number: 65, slug: "jude", short_name: "Юд", name: "Юди", group: BookGroup::Letters, single_chapter: true, aliases: &["юд", "юда", "юди", "лист юди", "jude", "jud", "иуд"] },

    BookMeta { number: 66, slug: "revelation", short_name: "Об", name: "Об’явлення", group: BookGroup::Revelation, single_chapter: false, aliases: &["об", "обяв", "об'яв", "об’яв", "обявлення", "об'явлення", "об’явлення", "книга об'явлення", "книга об’явлення", "об'явлення, дане івану", "об’явлення, дане івану", "rev", "revelation", "откр"] },
];

pub fn book_meta(book_number: u8) -> Option<&'static BookMeta> {
    if (1..=66).contains(&book_number) {
        Some(&BOOKS[(book_number - 1) as usize])
    } else {
        None
    }
}

pub fn normalize_book_token(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.trim().chars() {
        let c = match ch {
            '’' | 'ʼ' | '`' => '\'',
            '.' => continue,
            other if other.is_whitespace() => ' ',
            other => other,
        };
        if c == ' ' {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

pub fn find_book_by_name(query: &str) -> Option<&'static BookMeta> {
    let norm = normalize_book_token(query);
    if norm.is_empty() {
        return None;
    }
    let norm_compact: String = norm.chars().filter(|c| !c.is_whitespace()).collect();

    // 1. Exact alias or canonical match
    for book in &BOOKS {
        if normalize_book_token(book.short_name) == norm
            || normalize_book_token(book.name) == norm
        {
            return Some(book);
        }
        for alias in book.aliases {
            let na = normalize_book_token(alias);
            if na == norm || na.replace(' ', "") == norm_compact {
                return Some(book);
            }
        }
    }

    // 2. Prefix match if at least 2 chars
    if norm_compact.chars().count() >= 2 {
        for book in &BOOKS {
            let nname = normalize_book_token(book.name);
            if nname.starts_with(&norm) || nname.replace(' ', "").starts_with(&norm_compact) {
                return Some(book);
            }
        }
    }

    None
}
