//! `POST /backups/settings`: the auto backup schedule, validated (soul saved anything sent, D9).

use laravel::prelude::*;

use crate::actions::backups::settings::{self, UpdateAutoBackupSettings};
use crate::http::handlers::backups::index;

pub async fn update(Valid(input): Valid<UpdateAutoBackupSettings>) -> laravel::Result<Redirect> {
    settings::update(input).await?;

    Ok(redirect!(index).with("result", "Auto backup settings updated."))
}
