use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("recipes", |table| {
            table.id();
            table.string("name").unique();
            table.json("ingredients");
            table.text("steps").nullable();
            table.timestamps();
        })
        .await
}
