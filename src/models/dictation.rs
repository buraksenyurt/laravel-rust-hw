use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Book;

#[model]
pub struct Dictation {
    pub id: i64,
    pub book_id: i64,
    pub audio_path: Option<String>,
    pub status: String,
    pub text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub book: BelongsTo<Book>,
}
