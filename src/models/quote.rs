use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Book;

#[model]
pub struct Quote {
    pub id: i64,
    pub book_id: i64,
    pub body: String,
    pub page: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub book: BelongsTo<Book>,
}
