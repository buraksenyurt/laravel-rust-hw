use laravel::db::seeder;
use laravel::model::Faker;

use crate::models::{Book, Quote};

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    Faker::seed(42);

    Book::factory()
        .with_notes()
        .count(12)
        .has(Book::quotes, Quote::factory().count(4))
        .create()
        .await?;

    Ok(())
}
