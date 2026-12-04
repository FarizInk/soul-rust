use laravel::db;
use laravel::testing::prelude::*;

/// Column lists copied from `.schema` of the production database (spec §3.2:
/// the app tables stay identical to soul's).
const SOUL_TABLES: &[(&str, &[&str])] = &[
    (
        "users",
        &[
            "id",
            "name",
            "email",
            "email_verified_at",
            "password",
            "two_factor_secret",
            "two_factor_recovery_codes",
            "two_factor_confirmed_at",
            "remember_token",
            "created_at",
            "updated_at",
            "is_admin",
            "role",
        ],
    ),
    (
        "personal_access_tokens",
        &[
            "id",
            "tokenable_type",
            "tokenable_id",
            "name",
            "token",
            "abilities",
            "last_used_at",
            "expires_at",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "api_keys",
        &[
            "id",
            "user_id",
            "name",
            "key",
            "key_prefix",
            "last_used_at",
            "revoked_at",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "notes",
        &[
            "id",
            "name",
            "link",
            "link_summarize",
            "description",
            "is_public",
            "is_favorite",
            "is_pinned",
            "created_at",
            "updated_at",
            "deleted_at",
            "link_summarize_failures",
        ],
    ),
    (
        "tags",
        &["id", "tag", "name", "color", "created_at", "updated_at", "deleted_at"],
    ),
    (
        "taggable_relations",
        &["tag_id", "related_type", "related_id", "created_at"],
    ),
    (
        "files",
        &[
            "id",
            "original_name",
            "filename",
            "mime_type",
            "size",
            "s3_key",
            "s3_location",
            "s3_bucket",
            "s3_region",
            "s3_etag",
            "related_type",
            "related_id",
            "upload_source",
            "metadata",
            "created_at",
            "updated_at",
            "deleted_at",
        ],
    ),
    (
        "drawings",
        &[
            "id",
            "user_id",
            "title",
            "data",
            "thumbnail",
            "is_public",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "transactions",
        &[
            "id",
            "type",
            "amount",
            "description",
            "transaction_date",
            "created_at",
            "updated_at",
            "deleted_at",
        ],
    ),
    ("metadata", &["id", "name", "data", "created_at", "updated_at"]),
    (
        "short_links",
        &[
            "id",
            "slug",
            "destination_url",
            "title",
            "is_active",
            "expires_at",
            "clicks_count",
            "last_clicked_at",
            "created_at",
            "updated_at",
        ],
    ),
    (
        "short_link_clicks",
        &[
            "id",
            "short_link_id",
            "clicked_at",
            "referrer_host",
            "referrer_url",
            "country",
            "device_type",
            "browser",
            "os",
            "is_bot",
            "visitor_hash",
            "query_string",
            "created_at",
        ],
    ),
];

async fn columns(table: &str) -> laravel::Result<Vec<String>> {
    db::query!("SELECT name FROM pragma_table_info({table}) ORDER BY cid")
        .select_as::<String>()
        .await
}

#[laravel::test]
async fn fresh_database_has_soul_tables(_app: Application) -> laravel::Result<()> {
    for (table, expected) in SOUL_TABLES {
        assert_eq!(columns(table).await?, *expected, "columns of `{table}`");
    }

    Ok(())
}

#[laravel::test]
async fn fresh_database_has_framework_tables(_app: Application) -> laravel::Result<()> {
    for table in ["sessions", "cache", "cache_locks", "jobs", "failed_jobs"] {
        assert!(!columns(table).await?.is_empty(), "`{table}` exists");
    }

    // The Rust queue's table, not soul's PHP one (Q7).
    assert!(columns("failed_jobs").await?.contains(&"job_id".to_string()));

    Ok(())
}
