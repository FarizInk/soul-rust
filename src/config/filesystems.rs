use laravel::config::filesystems::{Filesystems, LocalDisk, S3Disk};
use laravel::config::{self, Env};

/// Adds soul's backup disk as `backup`: `BACKUP_DISK=s3` is a bucket from `AWS_BACKUP_*`
/// (each falling back to its `AWS_*` twin), anything else the local directory `BACKUP_ROOT`.
#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    if env.get::<String>("BACKUP_DISK").as_deref() == Some("s3") {
        filesystems.add_disk("backup", backup_bucket(env));
    } else {
        let root = filled(env, "BACKUP_ROOT").unwrap_or_else(|| "storage/app/backup".to_owned());
        filesystems.add_disk("backup", LocalDisk::new(root));
    }

    filesystems
}

fn backup_bucket(env: &Env) -> S3Disk {
    let backup_or_default =
        |name: &str| filled(env, &format!("AWS_BACKUP_{name}")).or_else(|| filled(env, &format!("AWS_{name}")));

    let mut disk = S3Disk::new(
        backup_or_default("BUCKET").unwrap_or_default(),
        filled(env, "AWS_BACKUP_REGION")
            .or_else(|| filled(env, "AWS_DEFAULT_REGION"))
            .unwrap_or_else(|| "us-east-1".to_owned()),
    );
    disk.endpoint = backup_or_default("ENDPOINT");
    disk.public_url = backup_or_default("URL");
    disk.path_style =
        backup_or_default("USE_PATH_STYLE_ENDPOINT").is_some_and(|value| matches!(value.as_str(), "true" | "1"));
    if let (Some(access_key), Some(secret_key)) = (
        backup_or_default("ACCESS_KEY_ID"),
        backup_or_default("SECRET_ACCESS_KEY"),
    ) {
        disk = disk.credentials(access_key, secret_key);
    }

    disk
}

fn filled(env: &Env, name: &str) -> Option<String> {
    env.get::<String>(name).filter(|value| !value.is_empty())
}
