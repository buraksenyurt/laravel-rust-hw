use laravel::inertia::{self, Page, props};

use crate::models::Book;

pub async fn index() -> laravel::Result<Page> {
    let books = Book::query().order_by(Book::discussed_on.desc()).get().await?;

    Ok(inertia::render("Books/Index", props! { books }))
}
