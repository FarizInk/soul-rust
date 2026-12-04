use laravel::console::{Console, command};

use crate::actions::backups::{self, Backup};
use crate::config::backups::Backups;

/// List database backups on the backup disk, newest first.
#[command("db:list")]
pub async fn list_backups(
    /// Only print the newest backup's file name.
    #[arg(long)]
    latest_only: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let list = backups::list().await?;
    if latest_only {
        if let Some(latest) = list.first() {
            console.line(&latest.name);
        }
        return Ok(());
    }

    print_list(console, &list);
    Ok(())
}

/// soul's `db:list` listing, numbered from 1 so `db:restore <n>` can pick one.
pub fn print_list(console: &mut Console, list: &[Backup]) {
    let config = laravel::config().section::<Backups>().clone();
    console.info(format!("Backup disk: {} ({}/)", config.disk, config.name()));
    if list.is_empty() {
        console.warn("No backups found.");
        return;
    }

    for (index, backup) in list.iter().enumerate() {
        let legacy = if backup.legacy {
            " (old format, can't be restored)"
        } else {
            ""
        };
        console.line(format!("  [{}] {}{legacy}", index + 1, backup.name));
        console.line(format!(
            "      Size: {} | Date: {}",
            backup.size_formatted,
            backup.date.strftime("%Y-%m-%d %H:%M:%S UTC")
        ));
    }
}
