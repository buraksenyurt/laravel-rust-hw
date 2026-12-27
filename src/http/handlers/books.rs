use crate::models::{Book, Dictation, Quote};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

#[laravel::input(fills = Book)]
#[validate(anyone)]
pub struct StoreBook {
    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(255).message(":Attribute en fazla :max karakter olabilir."),
        label = "Kitap adı",
    )]
    title: String,

    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        max_length(255).message(":Attribute en fazla :max karakter olabilir."),
        label = "Yazar",
    )]
    author: String,

    #[validate(
        required.message(":Attribute boş bırakılamaz."),
        today_or_before.message(":Attribute ileri bir tarih olamaz."),
        invalid = "Geçerli bir tarih girin.",
        label = "Konuşulma tarihi",
    )]
    discussed_on: Date,

    #[validate(max_length(2000).message(":Attribute en fazla :max karakter olabilir."), label = "Notlar")]
    notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let books = Book::query()
        .with_count(Book::quotes)
        .order_by(Book::discussed_on.desc())
        .get()
        .await?;

    Ok(inertia::render("Books/Index", props! { books }))
}

pub async fn show(mut book: Book) -> laravel::Result<Page> {
    book.load(Book::quotes.query(|quotes| quotes.order_by(Quote::created_at.desc())))
        .await?;

    // Bu kitap için metne çevrilmiş, henüz alıntıya dönüştürülmemiş son sesli not
    let draft = Dictation::query()
        .filter(Dictation::book_id.eq(book.id))
        .filter(Dictation::status.eq("done"))
        .order_by(Dictation::updated_at.desc())
        .first()
        .await?;

    Ok(inertia::render("Books/Show", props! { book, draft }))
}

pub async fn create() -> Page {
    inertia::render("Books/Create", props! {})
}

pub async fn store(Valid(form): Valid<StoreBook>) -> laravel::Result<Redirect> {
    let book = create!(Book { ..form }).await?;

    inertia::flash("toast", "Kitap deftere eklendi.")?;

    Ok(redirect!(show, &book))
}
