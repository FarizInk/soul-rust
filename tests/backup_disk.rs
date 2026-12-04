//! The `backup` disk from soul's env (inventory §13, §16): `BACKUP_DISK=s3` reads `AWS_BACKUP_*`,
//! each falling back to its `AWS_*` twin; anything else is the local `BACKUP_ROOT`.

use laravel::config::filesystems::DiskConfig;
use laravel::testing::prelude::*;

fn backup_disk() -> DiskConfig {
    laravel::config().filesystems.disks["backup"].clone()
}

fn on_s3() -> Application {
    app::testing::configure()
        .with_envs([
            ("BACKUP_DISK", "s3"),
            ("AWS_BACKUP_BUCKET", "soul-backups"),
            ("AWS_BACKUP_ENDPOINT", ""),
            ("AWS_BACKUP_ACCESS_KEY_ID", "backup-key"),
            ("AWS_BACKUP_SECRET_ACCESS_KEY", "backup-secret"),
            ("AWS_BACKUP_USE_PATH_STYLE_ENDPOINT", ""),
            ("AWS_BUCKET", "soul-files"),
            ("AWS_DEFAULT_REGION", "auto"),
            ("AWS_ENDPOINT", "https://objects.example.com"),
            ("AWS_USE_PATH_STYLE_ENDPOINT", "true"),
        ])
        .create()
}

fn on_a_local_root() -> Application {
    app::testing::configure()
        .with_env("BACKUP_ROOT", "storage/app/elsewhere")
        .create()
}

#[laravel::test(app = on_s3)]
async fn s3_backups_use_their_own_bucket_and_fall_back_to_the_file_bucket_settings() {
    let DiskConfig::S3(disk) = backup_disk() else {
        panic!("an S3 disk");
    };
    assert_eq!(disk.bucket, "soul-backups");
    assert_eq!(disk.region, "auto");
    assert_eq!(disk.endpoint.as_deref(), Some("https://objects.example.com"));
    assert!(disk.path_style);
    let credentials = disk.credentials.expect("credentials");
    assert_eq!(credentials.access_key, "backup-key");
    assert_eq!(credentials.secret_key, "backup-secret");
}

#[laravel::test(app = on_a_local_root)]
async fn other_disks_are_the_local_backup_root() {
    let DiskConfig::Local(disk) = backup_disk() else {
        panic!("a local disk");
    };
    assert!(format!("{disk:?}").contains("storage/app/elsewhere"), "{disk:?}");
}
