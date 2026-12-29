use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, ToSpan, civil::Date};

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

#[factory(Book)]
pub struct BookFactory;

impl BookFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Book> {
        create!(Book {
            title: fake.words(3),
            author: fake.name(),
            discussed_on: fake.past_date(365.days()),
        })
    }

    pub fn with_notes(self) -> Self {
        self.state(|book, fake| book.notes(fake.paragraph()))
    }
}
