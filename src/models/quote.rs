use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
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

#[factory(Quote)]
pub struct QuoteFactory;

impl QuoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Quote> {
        create!(Quote {
            book: Book::factory(),
            body: fake.sentence(),
            page: fake.number(1..=400_i64),
        })
    }
}
