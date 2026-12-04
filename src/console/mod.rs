mod adopt_database;
mod cleanup_temp_uploads;
mod create_user;
mod inspire;
mod summarize_pending_notes;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .command("notes:summarize-pending")
        .every_fifteen_minutes()
        .without_overlapping();
    schedule.command("temp-upload:cleanup").hourly().without_overlapping();
}
