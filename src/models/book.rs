use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub author: String,
    pub discussed_on: Date,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
