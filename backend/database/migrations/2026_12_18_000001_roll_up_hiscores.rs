use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The world writes a character's lines as it signs out, so reading a board never parses progress.
    tx.schema()
        .create("hiscores", |table| {
            table.foreign_id("character_id").constrained().cascade_on_delete();
            table.string("skill").length(40);
            table.integer("level");
            table.big_integer("xp");
            table.integer("recorded_at");

            table.primary(["character_id", "skill"]);
            table.index(["skill", "level", "xp"]);
        })
        .await
}
