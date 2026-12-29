use app::http::handlers::books;
use app::models::{Book, Quote};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn a_quote_is_stored_under_its_book(app: Application) -> laravel::Result<()> {
    let book = create!(Book {
        title: "Tutunamayanlar",
        author: "Oğuz Atay",
        discussed_on: civil::date(2026, 9, 12),
    })
    .await?;

    app.post(format!("/books/{}/quotes", book.id))
        .form([("body", "Hayatı anlamak için yaşamak gerekir."), ("page", "42")])
        .await
        .assert_redirect_to(route!(books::show, &book)?);

    assert_eq!(book.quotes().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_quote_cannot_be_deleted_through_another_book(app: Application) -> laravel::Result<()> {
    let first = Book::factory().create().await?;
    let second = Book::factory().create().await?;
    let quote = Quote::factory().for_(Quote::book, &first).create().await?;

    app.delete(format!("/books/{}/quotes/{}", second.id, quote.id))
        .await
        .assert_not_found();

    assert_eq!(first.quotes().count().await?, 1);

    Ok(())
}
