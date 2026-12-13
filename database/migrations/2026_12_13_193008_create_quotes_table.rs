use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.foreign_id("book_id").constrained().cascade_on_delete();
            table.text("body");
            table.integer("page").nullable();
            table.timestamps();
        })
        .await
}
