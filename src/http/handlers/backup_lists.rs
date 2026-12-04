//! `GET /backups/list`: the page fetches the list after it renders, since listing a bucket
//! can be slow.

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::backups;

pub async fn index() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "backups": backups::list().await? })))
}
