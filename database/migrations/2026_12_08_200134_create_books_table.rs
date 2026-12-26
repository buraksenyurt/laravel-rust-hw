use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.string("title");
            table.string("author");
            table.date("discussed_on");
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}