use laravel::inertia::{self, Page, props};

use crate::models::Book;

pub async fn scope_bindings() -> laravel::Result<Page> {
    let books = Book::query().with(Book::quotes).order_by(Book::title).get().await?;

    Ok(inertia::render("Lab/ScopeBindings", props! { books }))
}
