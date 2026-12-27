use laravel::ai::{self, Attachment};
use laravel::config::Section;
use laravel::model::update;
use laravel::queue::{Queueable, job};
use laravel::storage;
use laravel::time::ToSpan;

use crate::config::services::DictationSettings;
use crate::events::DictationProcessed;
use crate::models::{Book, Dictation};

#[derive(Queueable)]
pub struct TranscribeDictation {
    pub dictation: Dictation,
}

#[job(tries = 2, backoff = 10.seconds(), timeout = 2.minutes())]
impl TranscribeDictation {
    async fn handle(self, settings: Section<DictationSettings>) -> laravel::Result<()> {
        let mut dictation = self.dictation;
        let path = dictation.audio_path.clone().unwrap_or_default();

        let text = if settings.fake {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            String::from(
                "Bu sahte bir çeviri. OPENAI_API_KEY eklenip DICTATION_FAKE=false yapıldığında burada sesli notun metni olacak.",
            )
        } else {
            // Diskteki dosyanın uzantısı (.webm) içerik türünü `video/webm` olarak tahmin ettiriyor.
            // OpenAI'ye bunun bir ses kaydı olduğunu açıkça söylüyoruz.
            let audio = Attachment::from_storage(path.as_str())
                .name("dictation.webm")
                .content_type("audio/webm");

            ai::transcribe(audio)
                .language("tr")
                .timeout(60.seconds())
                .await?
                .text
        };

        storage::delete(&path).await?;
        update!(dictation {
            status: "done",
            text: Some(text),
            audio_path: None::<String>
        })
        .await?;

        let book = Book::find_or_fail(dictation.book_id).await?;
        DictationProcessed {
            succeeded: true,
            book_id: book.id,
            book_title: book.title,
        }
        .dispatch()
        .await?;

        Ok(())
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut dictation = self.dictation;
        tracing::warn!(error = %error, dictation = dictation.id, "Sesli not çevrilemedi");

        if let Some(path) = dictation.audio_path.clone() {
            storage::delete(&path).await?;
        }
        update!(dictation {
            status: "failed",
            audio_path: None::<String>
        })
        .await?;

        let book = Book::find_or_fail(dictation.book_id).await?;
        DictationProcessed {
            succeeded: false,
            book_id: book.id,
            book_title: book.title,
        }
        .dispatch()
        .await?;

        Ok(())
    }
}
