//! Data-compatibility spike (Phase 1, Task 2): can laravel-rust read rows that
//! soul (Laravel PHP) wrote? Every test is `#[ignore]`d and runs against a
//! throwaway copy of the production database, never against the original:
//!
//!   sqlite3 -readonly <soul>/database/database.sqlite ".backup storage/prod-copy/soul.sqlite"
//!   cp storage/prod-copy/soul.sqlite storage/prod-copy/spike.sqlite
//!   cargo test --test compat_prod_copy -- --ignored --nocapture
//!
//! Findings are recorded in docs/laravel-rust-notes.md ("Spike: kompatibilitas data").

use laravel::db;
use laravel::hash::{self, PasswordHash};
use laravel::model::model;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

/// A PHP `password_hash("spike-password", PASSWORD_BCRYPT, ["cost" => 4])`.
const PHP_BCRYPT_HASH: &str = "$2y$04$wJvnfePM06TvAlfxH6ZIUum7q6RxnYaUOtzyT8GyKKhjMHFeFPdvG";

fn spike_db_url() -> String {
    let path = std::env::var("SPIKE_DB").unwrap_or_else(|_| "storage/prod-copy/spike.sqlite".into());
    format!("sqlite://{path}?mode=rw")
}

/// The real application against the spike copy, without `refresh_database`.
fn prod_copy_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", spike_db_url())
        .create()
}

#[model]
pub struct Note {
    pub id: Uuid,
    pub name: Option<String>,
    pub link: Option<String>,
    pub is_public: bool,
    pub is_pinned: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct ShortLink {
    pub id: Uuid,
    pub slug: String,
    pub created_at: Option<Timestamp>,
}

#[model(table = "metadata")]
pub struct Metadata {
    pub id: Uuid,
    pub name: String,
    pub data: serde_json::Value,
}

#[model]
pub struct File {
    pub id: Uuid,
    pub original_name: String,
    pub metadata: Option<serde_json::Value>,
}

#[model]
pub struct User {
    pub id: u64,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
}

#[laravel::test(app = prod_copy_app)]
#[ignore]
async fn q1_uuid_v4_text_ids_load() -> laravel::Result<()> {
    let notes = Note::query().limit(5).get().await?;
    let links = ShortLink::query().limit(2).get().await?;
    println!(
        "Q1 notes: {:?}",
        notes.iter().map(|n| n.id.to_string()).collect::<Vec<_>>()
    );
    println!(
        "Q1 short_links: {:?}",
        links.iter().map(|l| l.id.to_string()).collect::<Vec<_>>()
    );
    assert_eq!(notes.len(), 5);
    Ok(())
}

#[laravel::test(app = prod_copy_app)]
#[ignore]
async fn q2_php_timestamps_load_and_rust_format() -> laravel::Result<()> {
    let note = Note::query().first().await?.expect("a note");
    println!("Q2 read created_at = {:?}", note.created_at);

    let slug = format!("spike-{}", laravel::now().timestamp().as_second());
    db::query!(
        "INSERT INTO short_links (id, slug, destination_url, is_active, clicks_count) VALUES ('spike-row', {slug}, 'https://example.com', 1, 0)"
    )
    .insert()
    .await?;
    let now = laravel::now().timestamp();
    db::query!("UPDATE short_links SET created_at = {now} WHERE id = 'spike-row'")
        .update()
        .await?;

    let raw = db::query!("SELECT created_at FROM short_links WHERE id = 'spike-row'")
        .select_one()
        .await?
        .expect("row");
    let written: String = raw.try_get("created_at")?;
    println!("Q2 rust-written created_at raw = {written:?}");
    Ok(())
}

#[laravel::test(app = prod_copy_app)]
#[ignore]
async fn q3_integer_booleans_load() -> laravel::Result<()> {
    let public = Note::query().filter(Note::is_public.eq(true)).count().await?;
    let private = Note::query().filter(Note::is_public.eq(false)).count().await?;
    println!("Q3 public={public} private={private}");
    assert!(public + private > 0);
    Ok(())
}

#[laravel::test(app = prod_copy_app)]
#[ignore]
async fn q4_json_text_columns_load() -> laravel::Result<()> {
    let metadata = Metadata::query().get().await?;
    for m in &metadata {
        let keys: Vec<_> = m
            .data
            .as_object()
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default();
        println!("Q4 metadata {} keys={keys:?}", m.name);
    }
    let files = File::query().limit(3).get().await?;
    println!(
        "Q4 files metadata: {:?}",
        files.iter().map(|f| f.metadata.is_some()).collect::<Vec<_>>()
    );
    assert!(!metadata.is_empty());
    Ok(())
}

#[laravel::test(app = prod_copy_app)]
#[ignore]
async fn q5_php_bcrypt_hash_verifies() -> laravel::Result<()> {
    let user = User::query().first().await?.expect("a user");
    let id = user.id;
    db::query!("UPDATE users SET password = {PHP_BCRYPT_HASH} WHERE id = {id}")
        .update()
        .await?;

    let user = User::query().filter(User::id.eq(id)).first().await?.expect("user");
    let ok = hash::check("spike-password", &user.password).await;
    let bad = hash::check("wrong-password", &user.password).await;
    println!("Q5 check(correct)={ok} check(wrong)={bad}");
    assert!(ok);
    assert!(!bad);
    Ok(())
}
