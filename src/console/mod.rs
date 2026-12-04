mod adopt_database;
mod cleanup_temp_uploads;
mod create_user;
mod list_backups;
mod restore_database;
mod summarize_pending_notes;

use laravel::schedule::{self, Schedule};

use crate::actions::backups;

/// Hours soul kept failed jobs before its daily prune (inventory §18).
const FAILED_JOB_HOURS: u32 = 7 * 24;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Overlap locks must be visible to every `schedule:run`, whatever CACHE_STORE says.
    schedule.use_cache("database");

    schedule
        .command("notes:summarize-pending")
        .every_fifteen_minutes()
        .without_overlapping();
    schedule.command("temp-upload:cleanup").hourly().without_overlapping();
    // Checks `auto-backup-setting` every minute and backs up only in the minute it names;
    // `on_one_runner` stops a scheduler restart within that minute from backing up twice.
    schedule
        .call(backups::run_auto_backup)
        .name("auto-backup")
        .every_minute()
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("queue:flush")
        .args([format!("--hours={FAILED_JOB_HOURS}")])
        .daily()
        .without_overlapping();
}
