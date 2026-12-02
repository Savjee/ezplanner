use laravel::db::AnyTransaction;

// Same name as the Laravel PHP migration, so an existing database treats it as already run...
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("planning_items", |table| {
            table.id();
            table.date("date");
            table.string("section");
            table.string("value").nullable();
            table.timestamps();
        })
        .await
}
