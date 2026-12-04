use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::actions::backups::{self, restore};
use crate::console::list_backups::print_list;

/// Restore the database from a backup: a name or number from `db:list`, or a local file.
/// Runtime tables (sessions, cache, queue, migrations) keep their current rows.
#[command("db:restore")]
pub async fn restore_database(
    /// The backup's file name, or its number in `db:list`. Without it, lists the backups.
    backup: Option<String>,
    /// Restore a local `.sqlite.gz` or `.sqlite` file instead.
    #[arg(long)]
    path: Option<PathBuf>,
    /// Don't ask for confirmation.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if let Some(path) = path {
        let label = path.display().to_string();
        if !confirmed(console, &label, force).await? {
            return Ok(1);
        }
        let restored = if label.ends_with(".gz") {
            restore::from_archive(&path).await?
        } else {
            restore::from_sqlite(&path).await?
        };
        report(console, &label, &restored);
        return Ok(0);
    }

    let list = backups::list().await?;
    let Some(wanted) = backup else {
        print_list(console, &list);
        return Ok(0);
    };
    let found = match wanted.parse::<usize>() {
        Ok(number) => number.checked_sub(1).and_then(|index| list.get(index)),
        Err(_) => list.iter().find(|backup| backup.name == wanted),
    };
    let Some(backup) = found else {
        console.error(format!(
            "Backup `{wanted}` not found. Run `db:list` to see the backups."
        ));
        return Ok(1);
    };
    if backup.legacy {
        console.error("This backup is in the old format (.zip, spatie) and can't be restored.");
        return Ok(1);
    }
    if !confirmed(console, &backup.name, force).await? {
        return Ok(1);
    }

    let restored = restore::restore(backup).await?;
    report(console, &backup.name, &restored);
    Ok(0)
}

async fn confirmed(console: &mut Console, label: &str, force: bool) -> laravel::Result<bool> {
    if force {
        return Ok(true);
    }
    let confirmed = console
        .confirm(format!("Restore {label} over the current database?"))
        .default(false)
        .await?;
    if !confirmed {
        console.warn("Restore cancelled. Pass --force to skip this question.");
    }
    Ok(confirmed)
}

fn report(console: &mut Console, label: &str, restored: &restore::Restored) {
    for (table, rows) in &restored.tables {
        console.line(format!("  {table}: {rows} rows"));
    }
    console.success(format!("Database restored from {label}."));
}
