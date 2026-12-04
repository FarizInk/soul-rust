use laravel::config::Section;

/// soul's spatie backup settings, kept by name so the production `.env` carries over.
#[derive(Debug, Clone, Section)]
pub struct Backups {
    /// `s3` or anything else for the local `BACKUP_ROOT`; the `backup` disk itself is built in
    /// `config/filesystems.rs`. Shown on the `/backups` page.
    #[env("BACKUP_DISK", default = "local")]
    pub disk: String,
    /// The folder on the disk and the file name stem. Unset falls back to `APP_NAME`, like spatie.
    #[env("BACKUP_NAME")]
    pub name: Option<String>,
    /// The zone `schedule_time` is read in. soul ignored the setting and always ran at 00:00 UTC.
    #[env("BACKUP_TIMEZONE", default = "Asia/Jakarta")]
    pub timezone: String,
}

impl Backups {
    pub fn name(&self) -> String {
        match self.name.as_deref().filter(|name| !name.is_empty()) {
            Some(name) => name.to_owned(),
            None => laravel::config().app.name.clone(),
        }
    }
}
