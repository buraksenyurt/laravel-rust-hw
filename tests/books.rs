use app::http::handlers::books;
use app::models::{Book, Quote};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn storing_a_book_redirects_to_its_page(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/books")
        .form([
            ("title", "Saatleri Ayarlama Enstitüsü"),
            ("author", "Ahmet Hamdi Tanpınar"),
            ("discussed_on", "2026-12-01"),
        ])
        .await;

    let book = Book::query()
        .filter(Book::title.eq("Saatleri Ayarlama Enstitüsü"))
        .first_or_fail()
        .await?;

    response.assert_redirect_to(route!(books::show, &book)?);

    Ok(())
}

#[laravel::test]
async fn a_book_page_shows_the_bound_book(app: Application) -> laravel::Result<()> {
    let book = create!(Book::factory() { title: "Tutunamayanlar" }).await?;

    app.get(format!("/books/{}", book.id))
        .await
        .assert_inertia()
        .component("Books/Show")
        .equals("book.title", "Tutunamayanlar");

    Ok(())
}

#[laravel::test]
async fn unknown_or_malformed_book_ids_return_404(app: Application) {
    app.get("/books/999999").await.assert_not_found();
    app.get("/books/abc").await.assert_not_found();
}

#[laravel::test]
async fn the_book_list_counts_quotes(app: Application) -> laravel::Result<()> {
    Book::factory()
        .has(Book::quotes, Quote::factory().count(3))
        .create()
        .await?;

    app.get("/books")
        .await
        .assert_inertia()
        .component("Books/Index")
        .equals("books.0.quotes_count", 3);

    Ok(())
}
