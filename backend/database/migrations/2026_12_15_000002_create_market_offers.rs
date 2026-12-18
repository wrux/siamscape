use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("market_offers", |table| {
            table.id();
            table.foreign_id("seller_id").references("characters").restrict_on_delete();
            table.string("item");
            table.integer("quantity");
            table.integer("price");
            table.boolean("sold").default(false);

            table.index(["seller_id", "sold"]);
        })
        .await
}
