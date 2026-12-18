use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("characters", |table| {
            table.double("run_energy").nullable();
            table.big_integer("energy_saved_ms").nullable();
        })
        .await
}
