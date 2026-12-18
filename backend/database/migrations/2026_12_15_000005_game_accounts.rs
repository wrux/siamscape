use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("game_accounts", |table| {
            table.id();
            table.string("username").length(24).unique();
            table.string("owner_hash").length(64).unique();
            table.string("password");
            table.string("recovery_hash").length(64);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("game_sessions", |table| {
            table.string("digest").length(64).primary();
            table.foreign_id("account_id").references("game_accounts").cascade_on_delete();
            table.integer("expires_at").index();
        })
        .await?;

    // A ticket dies with the browser session that requested it...
    tx.schema()
        .alter("world_tickets", |table| {
            table.string("session_digest").length(64).nullable();
            table.foreign(["session_digest"]).references("game_sessions", ["digest"]).cascade_on_delete();
        })
        .await
}
