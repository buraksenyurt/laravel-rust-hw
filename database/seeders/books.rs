use laravel::db::seeder;
use laravel::model::create;
use laravel::time::civil;

use crate::models::Book;

#[seeder]
pub async fn books() -> laravel::Result<()> {
    create!([
        Book {
            title: "Tutunamayanlar",
            author: "Oğuz Atay",
            discussed_on: civil::date(2026, 9, 12)
        },
        Book {
            title: "Kürk Mantolu Madonna",
            author: "Sabahattin Ali",
            discussed_on: civil::date(2026, 10, 10)
        },
        Book {
            title: "İnce Memed",
            author: "Yaşar Kemal",
            discussed_on: civil::date(2026, 11, 14),
            notes: "Çukurova betimlemeleri uzun uzun konuşuldu.",
        },
    ])
    .await?;

    Ok(())
}
