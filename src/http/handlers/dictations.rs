use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::books;
use crate::jobs::TranscribeDictation;
use crate::models::Book;

#[laravel::input]
#[validate(anyone)]
pub struct StoreDictation {
    #[validate(
        required.message("Ses kaydı alınamadı."),
        mimes("audio/*", "video/webm").message("Ses kaydının biçimi desteklenmiyor."),
        max_kilobytes(2048).message("Ses kaydı en fazla 2 MB olabilir."),
        label = "Ses kaydı",
    )]
    audio: UploadedFile,
}

pub async fn store(book: Book, Valid(form): Valid<StoreDictation>) -> laravel::Result<Redirect> {
    let path = form.audio.store("dictations").await?;
    let dictation = create!(book.dictations() { audio_path: path, status: "pending" }).await?;

    TranscribeDictation { dictation }.dispatch().await?;

    inertia::flash("toast", "Kaydın alındı, metne çevriliyor. Bitince haber vereceğim.")?;

    Ok(redirect!(books::show, &book))
}
