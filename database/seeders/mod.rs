use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Note, ShortLink, Tag, User};

/// Development data only. Production users are created with `user:create`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory().admin() {
        name: "Admin",
        email: "admin@soul.test",
    })
    .await?;

    let tags = Tag::factory().count(3).create().await?;
    for note in Note::factory().count(8).create().await? {
        note.tags()
            .attach(&tags[note.name.as_deref().map_or(0, str::len) % tags.len()])
            .await?;
    }
    ShortLink::factory().count(2).create().await?;

    Ok(())
}
