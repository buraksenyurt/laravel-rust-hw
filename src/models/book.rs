use laravel::model::{HasMany, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::{Dictation, Quote};

#[model]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub discussed_on: Date,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub quotes: HasMany<Quote>,
    #[has_many]
    pub dictations: HasMany<Dictation>,
}
