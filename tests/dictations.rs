use app::jobs::TranscribeDictation;
use app::models::{Book, Dictation};
use laravel::ai;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;

const TRANSCRIPT: &str = "Hayatı anlamak için yaşamak gerekir.";

async fn sample_book() -> laravel::Result<Book> {
    Book::factory().create().await
}

fn recording() -> Attachment {
    Attachment::from_data(b"RIFF....WAVE".as_slice(), "note.wav")
}

async fn dictation_of(book: &Book) -> laravel::Result<Dictation> {
    Dictation::query()
        .filter(Dictation::book_id.eq(book.id))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_recording_is_stored_and_queued(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let queue = queue::fake();
    let book = sample_book().await?;

    app.post(format!("/books/{}/dictations", book.id))
        .attach("audio", recording())
        .await
        .assert_redirect();

    queue.assert_pushed::<TranscribeDictation>();

    let dictation = dictation_of(&book).await?;
    assert_eq!(dictation.status, "pending");
    assert!(dictation.audio_path.is_some());

    Ok(())
}

#[laravel::test]
async fn the_transcript_is_saved_and_the_audio_is_deleted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let fake = ai::fake_transcriptions()
        .reply(TRANSCRIPT)
        .prevent_stray_transcriptions();
    let book = sample_book().await?;

    app.post(format!("/books/{}/dictations", book.id))
        .attach("audio", recording())
        .await
        .assert_redirect();

    let dictation = dictation_of(&book).await?;
    assert_eq!(dictation.status, "done");
    assert_eq!(dictation.text.as_deref(), Some(TRANSCRIPT));
    assert!(dictation.audio_path.is_none());

    fake.assert_generated(|request| request.language.as_deref() == Some("tr"));
    fake.assert_generated_times(1);

    Ok(())
}

#[laravel::test]
async fn the_book_page_receives_the_draft(app: Application) -> laravel::Result<()> {
    let book = sample_book().await?;
    create!(book.dictations() { status: "done", text: TRANSCRIPT }).await?;

    app.get(format!("/books/{}", book.id))
        .await
        .assert_inertia()
        .component("Books/Show")
        .equals("draft.text", TRANSCRIPT);

    Ok(())
}

#[laravel::test]
async fn saving_a_quote_clears_the_draft(app: Application) -> laravel::Result<()> {
    let book = sample_book().await?;
    create!(book.dictations() { status: "done", text: TRANSCRIPT }).await?;

    app.post(format!("/books/{}/quotes", book.id))
        .form([("body", TRANSCRIPT)])
        .await
        .assert_redirect();

    assert_eq!(book.quotes().count().await?, 1);
    assert_eq!(book.dictations().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn files_that_are_not_audio_are_rejected(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let queue = queue::fake();
    let book = sample_book().await?;

    app.post(format!("/books/{}/dictations", book.id))
        .attach("audio", Attachment::fake_image("kapak.png", 10, 10))
        .await
        .assert_invalid_messages(&[("audio", "biçimi desteklenmiyor")]);

    queue.assert_nothing_pushed();
    assert_eq!(book.dictations().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn saving_a_quote_keeps_pending_dictations(app: Application) -> laravel::Result<()> {
    let book = sample_book().await?;
    Dictation::factory()
        .done()
        .for_(Dictation::book, &book)
        .create()
        .await?;
    Dictation::factory().for_(Dictation::book, &book).create().await?;

    app.post(format!("/books/{}/quotes", book.id))
        .form([("body", TRANSCRIPT)])
        .await
        .assert_redirect();

    let remaining = dictation_of(&book).await?;
    assert_eq!(remaining.status, "pending");

    Ok(())
}
