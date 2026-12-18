use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("characters", |table| {
            table.id();
            table.string("owner_hash").length(64);
            table.string("name").length(24);
            table.string("name_key").length(24);
            table.text("progress").nullable();
            table.timestamps();

            table.unique(["owner_hash", "name_key"]);
        })
        .await?;

    tx.schema()
        .create("world_tickets", |table| {
            table.string("digest").length(64).primary();
            table.foreign_id("character_id").constrained().cascade_on_delete();
            table.integer("expires_at").index();
        })
        .await
}
