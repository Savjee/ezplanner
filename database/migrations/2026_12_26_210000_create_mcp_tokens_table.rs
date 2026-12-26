use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mcp_tokens", |table| {
            table.id();
            table.string("name");
            table.string("token_hash").unique();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
