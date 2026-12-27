use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dictations", |table| {
            table.id();
            table.foreign_id("book_id").constrained().cascade_on_delete();
            table.string("audio_path").nullable();
            table.string("status");
            table.text("text").nullable();
            table.timestamps();
        })
        .await
}
