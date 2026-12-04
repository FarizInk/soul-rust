//! soul's `AutoBackupSetting`: the `auto-backup-setting` metadata row, same JSON shape so a
//! rollback to soul reads it unchanged.

use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ZonedDateTime;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::Metadata;

const NAME: &str = "auto-backup-setting";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    Daily,
    /// Sundays, like soul's `getCronExpression()`.
    Weekly,
    /// The first of the month.
    Monthly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AutoBackupSettings {
    pub enabled: bool,
    pub schedule: Frequency,
    /// `HH:MM` in `BACKUP_TIMEZONE`.
    pub schedule_time: String,
    pub max_backups: u32,
}

impl Default for AutoBackupSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            schedule: Frequency::Daily,
            schedule_time: "00:00".to_owned(),
            max_backups: 3,
        }
    }
}

impl AutoBackupSettings {
    /// soul saved the request without validation, so each stored field falls back to its
    /// default on its own when it can't be read.
    fn from_stored(data: &Value) -> Self {
        let defaults = Self::default();
        let enabled = match &data["enabled"] {
            Value::Bool(enabled) => Some(*enabled),
            Value::Number(number) => number.as_i64().map(|n| n != 0),
            Value::String(text) => match text.as_str() {
                "1" | "true" | "on" | "yes" => Some(true),
                "0" | "false" | "off" | "no" | "" => Some(false),
                _ => None,
            },
            _ => None,
        };
        let schedule = serde_json::from_value(data["schedule"].clone()).ok();
        let schedule_time = data["schedule_time"].as_str().and_then(parse_time);
        let max_backups = match &data["max_backups"] {
            Value::Number(number) => number.as_u64(),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
        .and_then(|max| u32::try_from(max).ok())
        .filter(|max| *max > 0);

        Self {
            enabled: enabled.unwrap_or(defaults.enabled),
            schedule: schedule.unwrap_or(defaults.schedule),
            schedule_time: schedule_time
                .map(|(hour, minute)| format!("{hour:02}:{minute:02}"))
                .unwrap_or(defaults.schedule_time),
            max_backups: max_backups.unwrap_or(defaults.max_backups),
        }
    }

    /// Whether `local` (a time in `BACKUP_TIMEZONE`) is the minute an automatic backup is due.
    pub fn is_due(&self, local: &ZonedDateTime) -> bool {
        let Some((hour, minute)) = parse_time(&self.schedule_time) else {
            return false;
        };
        let day_matches = match self.schedule {
            Frequency::Daily => true,
            Frequency::Weekly => local.weekday() == laravel::time::civil::Weekday::Sunday,
            Frequency::Monthly => local.day() == 1,
        };

        self.enabled && day_matches && local.hour() == hour && local.minute() == minute
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAutoBackupSettings {
    #[validate(required)]
    pub enabled: bool,
    #[validate(required)]
    pub schedule: Frequency,
    #[validate(required, regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z"))]
    pub schedule_time: String,
    #[validate(required, min_value(1), max_value(100))]
    pub max_backups: u32,
}

pub async fn get() -> laravel::Result<AutoBackupSettings> {
    Ok(find_row()
        .await?
        .map(|row| AutoBackupSettings::from_stored(&row.data))
        .unwrap_or_default())
}

pub async fn update(input: UpdateAutoBackupSettings) -> laravel::Result<()> {
    let data = json!(AutoBackupSettings {
        enabled: input.enabled,
        schedule: input.schedule,
        schedule_time: input.schedule_time,
        max_backups: input.max_backups,
    });

    match find_row().await? {
        Some(mut row) => row.update().data(data).await?,
        None => {
            create!(Metadata { name: NAME, data: data }).await?;
        }
    }

    Ok(())
}

async fn find_row() -> laravel::Result<Option<Metadata>> {
    Metadata::query().filter(Metadata::name.eq(NAME)).first().await
}

/// `H:MM` or `HH:MM` (seconds ignored), as soul stored it.
fn parse_time(time: &str) -> Option<(i8, i8)> {
    let (hour, minute) = time.trim().split_once(':')?;
    let hour: i8 = hour.parse().ok()?;
    let minute: i8 = minute.get(..2)?.parse().ok()?;

    ((0..24).contains(&hour) && (0..60).contains(&minute)).then_some((hour, minute))
}
