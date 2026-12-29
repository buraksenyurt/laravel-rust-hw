use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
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

#[factory(Dictation)]
pub struct DictationFactory;

impl DictationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Dictation> {
        create!(Dictation {
            book: Book::factory(),
            status: "pending",
            audio_path: "dictations/ornek.webm",
        })
    }

    pub fn done(self) -> Self {
        self.state(|dictation, fake| {
            dictation
                .status("done")
                .text(fake.sentence())
                .audio_path(None::<String>)
        })
    }

    pub fn failed(self) -> Self {
        self.state(|dictation, _| dictation.status("failed").audio_path(None::<String>))
    }
}
