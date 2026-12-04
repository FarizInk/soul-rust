use laravel::db::AnyTransaction;

/// soul's application tables, exactly as production has them (spec §3.2).
/// `soul:adopt-database` records this migration as ran on the production file
/// instead of executing it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(include_str!("../sql/soul_tables.sql")).unprepared().await?;

    Ok(())
}
