use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("characters", |table| {
            table.double("last_x").nullable();
            table.double("last_z").nullable();
        })
        .await
}
