use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().alter("users", |table| {
        table.string("email").nullable().change();
        table.string("password").nullable().change();
        table.string("username").nullable().unique();
        table.big_integer("access_version").default(0);
    }).await?;

    tx.schema().create("access_credentials", |table| {
        table.id();
        table.foreign_id("user_id").unique().constrained().cascade_on_delete();
        table.string("purpose");
        table.string("secret_hash").unique();
        table.timestamp("expires_at").nullable();
        table.timestamps();
    }).await
}
