use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::books;
use crate::models::{Book, Dictation, Quote};

#[laravel::input(fills = Quote)]
#[validate(anyone)]
pub struct StoreQuote {
    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(2000).message(":Attribute en fazla :max karakter olabilir."),
        label = "Alıntı",
    )]
    body: String,

    #[validate(
        min_value(1).message(":Attribute en az :min olabilir."),
        invalid = "Sayfa numarası bir tam sayı olmalı.",
        label = "Sayfa",
    )]
    page: Option<i64>,
}

pub async fn store(book: Book, Valid(form): Valid<StoreQuote>) -> laravel::Result<Redirect> {
    create!(book.quotes() { ..form }).await?;

    inertia::flash("toast", "Alıntı deftere işlendi.")?;

    Dictation::query()
        .filter(Dictation::book_id.eq(book.id))
        .filter(Dictation::status.eq("done"))
        .delete()
        .await?;

    Ok(redirect!(books::show, &book))
}

pub async fn destroy(book: Book, quote: Quote) -> laravel::Result<Redirect> {
    quote.delete().await?;

    inertia::flash("toast", "Alıntı silindi.")?;

    Ok(redirect!(books::show, &book))
}
