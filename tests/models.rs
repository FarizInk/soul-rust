use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{
    ApiKey, Drawing, File, Metadata, Note, PersonalAccessToken, ShortLink, ShortLinkClick, Tag, Transaction, User,
};

/// What laravel-rust writes with `DB_TIME_PRECISION=0`, and what
/// `soul:adopt-database` turns soul's PHP timestamps into (spike Q2).
fn assert_rust_timestamp(raw: &str) {
    let shape: String = raw.chars().map(|c| if c.is_ascii_digit() { 'd' } else { c }).collect();
    assert!(
        shape == "dddd-dd-ddTdd:dd:dd+dd:dd" && raw.ends_with("+00:00"),
        "`{raw}` is not YYYY-MM-DDTHH:MM:SS+00:00"
    );
}

#[laravel::test]
async fn models_round_trip(_app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let found = User::find_or_fail(user.id).await?;
    assert!(found.is_admin);
    assert_eq!(found.role, "user");

    let token = create!(PersonalAccessToken {
        tokenable_type: "App\\Models\\User",
        tokenable_id: user.id,
        name: "fariz.dev",
        token: "a".repeat(64),
        abilities: serde_json::json!(["*"]),
    })
    .await?;
    assert_eq!(PersonalAccessToken::find_or_fail(token.id).await?.name, "fariz.dev");

    let key = create!(ApiKey {
        user_id: user.id,
        name: "cli",
        key: "b".repeat(64),
        key_prefix: "sk_live_abcd",
    })
    .await?;
    assert_eq!(ApiKey::find_or_fail(key.id).await?.key_prefix, "sk_live_abcd");

    let note = Note::factory().create().await?;
    assert_eq!(Note::find_or_fail(note.id).await?.name, note.name);

    let tag = Tag::factory().create().await?;
    assert_eq!(Tag::find_or_fail(tag.id).await?.tag, tag.tag);

    let file = create!(File {
        original_name: "a.png",
        filename: "a.png",
        mime_type: "image/png",
        size: 10,
        s3_key: "notes/a.png",
        s3_location: "https://s3/notes/a.png",
        s3_bucket: "soul",
        s3_region: "auto",
        related_type: "note",
        related_id: note.id,
        metadata: serde_json::json!({"width": 1}),
    })
    .await?;
    assert_eq!(File::find_or_fail(file.id).await?.size, 10);

    let drawing = create!(Drawing {
        user_id: user.id,
        data: serde_json::json!({"elements": []})
    })
    .await?;
    assert_eq!(Drawing::find_or_fail(drawing.id).await?.title, "Untitled Drawing");

    let transaction = create!(Transaction {
        kind: "expense",
        amount: 15_000,
        transaction_date: laravel::now(),
    })
    .await?;
    assert_eq!(Transaction::find_or_fail(transaction.id).await?.amount, 15_000);

    let metadata = create!(Metadata {
        name: "finance_summary",
        data: serde_json::json!({"total": 1})
    })
    .await?;
    assert_eq!(Metadata::find_or_fail(metadata.id).await?.data["total"], 1);

    let link = ShortLink::factory().create().await?;
    let click = create!(ShortLinkClick {
        short_link_id: link.id,
        clicked_at: laravel::now(),
        visitor_hash: "hash",
    })
    .await?;
    let found = ShortLinkClick::find_or_fail(click.id).await?;
    assert_eq!(found.device_type, "unknown");
    assert_eq!(found.short_link_id, link.id);

    Ok(())
}

#[laravel::test]
async fn soft_deleted_notes_are_hidden_by_default(_app: Application) -> laravel::Result<()> {
    let mut trashed = Note::factory().create().await?;
    Note::factory().create().await?;

    trashed.soft_delete().await?;

    assert!(trashed.deleted_at.is_some());
    assert_eq!(Note::active().count().await?, 1);
    assert_eq!(Note::only_trashed().count().await?, 1);
    assert_eq!(Note::with_trashed().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn restore_clears_deleted_at(_app: Application) -> laravel::Result<()> {
    let mut note = Note::factory().create().await?;
    note.soft_delete().await?;

    note.restore().await?;

    assert!(Note::find_or_fail(note.id).await?.deleted_at.is_none());
    assert_eq!(Note::active().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn force_delete_removes_row(_app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;

    note.force_delete().await?;

    assert_eq!(Note::with_trashed().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn note_tags_load_through_taggable_relations(_app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;
    let tag = Tag::factory().create().await?;
    Tag::factory().create().await?;
    let (tag_id, note_id) = (tag.id, note.id);
    db::query!(
        "INSERT INTO taggable_relations (tag_id, related_type, related_id, created_at)
         VALUES ({tag_id}, 'note', {note_id}, '2026-01-01T00:00:00+00:00')"
    )
    .insert()
    .await?;

    let note = Note::query().with(Note::tags).find_or_fail(note.id).await?;

    assert_eq!(note.tags.iter().map(|t| t.id).collect::<Vec<_>>(), vec![tag.id]);

    Ok(())
}

#[laravel::test]
async fn attached_tags_get_rust_timestamps(_app: Application) -> laravel::Result<()> {
    let note = Note::factory().create().await?;
    let tag = Tag::factory().create().await?;

    note.tags().attach(&tag).await?;

    let created_at = db::query!("SELECT created_at FROM taggable_relations")
        .scalar::<String>()
        .await?
        .expect("pivot row");
    assert_rust_timestamp(&created_at);

    Ok(())
}

#[laravel::test]
async fn written_timestamps_sort_with_adopted_rows(_app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO notes (id, name, created_at, updated_at)
         VALUES ('0b9c5f0e-6a43-4d5e-9d2a-3f1c2b7e8a90', 'adopted', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00')"
    )
    .insert()
    .await?;
    let written = Note::factory().create().await?;
    let id = written.id;

    let names = db::query!("SELECT name FROM notes ORDER BY created_at")
        .select_as::<String>()
        .await?;
    let raw = db::query!("SELECT created_at FROM notes WHERE id = {id}")
        .scalar::<String>()
        .await?
        .expect("row");

    assert_eq!(names.first().map(String::as_str), Some("adopted"));
    assert_rust_timestamp(&raw);

    Ok(())
}

#[laravel::test]
async fn user_serialization_hides_secrets(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    db::query!("UPDATE users SET two_factor_secret = 'secret', remember_token = 'remember'")
        .update()
        .await?;
    let user = User::find_or_fail(user.id).await?;

    let json = serde_json::to_value(&user)?;

    for hidden in [
        "password",
        "remember_token",
        "two_factor_secret",
        "two_factor_recovery_codes",
    ] {
        assert!(json.get(hidden).is_none(), "`{hidden}` leaked");
    }
    assert_eq!(json["email"], user.email);

    Ok(())
}

#[laravel::test]
async fn secret_columns_are_not_serialized(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let key = create!(ApiKey {
        user_id: user.id,
        name: "cli",
        key: "secret-hash",
        key_prefix: "sk_live_abcd",
    })
    .await?;
    let note = Note::factory().create().await?;
    let file = create!(File {
        original_name: "a.png",
        filename: "a.png",
        mime_type: "image/png",
        size: 10,
        s3_key: "notes/a.png",
        s3_location: "https://s3/notes/a.png",
        s3_bucket: "soul",
        s3_region: "auto",
        related_type: "note",
        related_id: note.id,
    })
    .await?;

    let key_json = serde_json::to_value(&key)?;
    let file_json = serde_json::to_value(&file)?;

    assert!(key_json.get("key").is_none());
    for hidden in ["s3_key", "s3_location", "s3_bucket", "s3_region", "s3_etag"] {
        assert!(file_json.get(hidden).is_none(), "`{hidden}` leaked");
    }

    Ok(())
}
