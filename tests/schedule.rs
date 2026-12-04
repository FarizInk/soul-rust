//! The schedule (spec §4.19) and when the auto backup is due (spec §4.15, D9).

use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use serde_json::Value;

use app::actions::backups::settings::{AutoBackupSettings, Frequency};

fn settings(schedule: Frequency, time: &str) -> AutoBackupSettings {
    AutoBackupSettings {
        enabled: true,
        schedule,
        schedule_time: time.to_owned(),
        max_backups: 3,
    }
}

fn jakarta(time: &str) -> ZonedDateTime {
    format!("{time}+07:00[Asia/Jakarta]").parse().unwrap()
}

#[laravel::test]
async fn every_task_is_scheduled_without_overlapping(app: Application) {
    let response = app.command("schedule:list --json").await;
    response.assert_successful();
    let output = response.output().to_owned();
    let tasks: Value = serde_json::from_str(&output).expect("JSON from schedule:list");
    let tasks = tasks.as_array().expect("a list of tasks");

    let find = |needle: &str| {
        tasks
            .iter()
            .find(|task| task.to_string().contains(needle))
            .unwrap_or_else(|| panic!("{needle} is scheduled: {output}"))
    };
    assert_eq!(find("notes:summarize-pending")["expression"], "*/15 * * * *");
    assert_eq!(find("temp-upload:cleanup")["expression"], "0 * * * *");
    assert_eq!(find("auto-backup")["expression"], "* * * * *");
    assert_eq!(find("queue:flush")["expression"], "0 0 * * *");
    assert_eq!(find("auto-backup")["on_one_server"], true);
    assert_eq!(tasks.len(), 4, "{output}");
}

#[test]
fn daily_backups_are_due_at_the_set_minute_in_jakarta() {
    let daily = settings(Frequency::Daily, "02:30");

    assert!(daily.is_due(&jakarta("2026-12-04T02:30:00")));
    assert!(daily.is_due(&jakarta("2026-12-04T02:30:59")));
    assert!(!daily.is_due(&jakarta("2026-12-04T02:31:00")));
    assert!(!daily.is_due(&jakarta("2026-12-04T14:30:00")));
}

#[test]
fn weekly_backups_run_on_sunday_and_monthly_on_the_first() {
    let weekly = settings(Frequency::Weekly, "00:00");
    let monthly = settings(Frequency::Monthly, "00:00");

    assert!(weekly.is_due(&jakarta("2026-12-06T00:00:00")), "a Sunday");
    assert!(!weekly.is_due(&jakarta("2026-12-07T00:00:00")));
    assert!(monthly.is_due(&jakarta("2026-12-01T00:00:00")));
    assert!(!monthly.is_due(&jakarta("2026-12-02T00:00:00")));
}

#[test]
fn a_disabled_schedule_is_never_due() {
    let mut daily = settings(Frequency::Daily, "00:00");
    daily.enabled = false;

    assert!(!daily.is_due(&jakarta("2026-12-04T00:00:00")));
}
