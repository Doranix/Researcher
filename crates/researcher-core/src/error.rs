use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Помилка вводу-виводу: {0}")]
    Io(#[from] std::io::Error),

    #[error("Помилка SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Помилка JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Переклад не знайдено: {0}")]
    TranslationNotFound(String),

    #[error("Книгу #{0} не знайдено")]
    BookNotFound(u8),

    #[error("Розділ {0}:{1} не знайдено")]
    ChapterNotFound(u8, u16),

    #[error("Тему не знайдено: {0}")]
    TopicNotFound(String),

    #[error("Некоректний формат файлу: {0}")]
    InvalidFormat(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
