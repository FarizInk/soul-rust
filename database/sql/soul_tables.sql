-- soul's application tables, copied verbatim from `.schema` of the production database
-- (soul commit 37a6f4a). Do not edit: change the schema with a new forward migration instead.
-- The production file was converted from MySQL and has no secondary indexes apart from the
-- two short_links ones below; that is kept as-is (spec §3.2).
CREATE TABLE "users" (
 "id" INTEGER NOT NULL ,
 "name" TEXT NOT NULL,
 "email" TEXT NOT NULL,
 "email_verified_at" TEXT NULL DEFAULT NULL,
 "password" TEXT NOT NULL,
 "two_factor_secret" TEXT,
 "two_factor_recovery_codes" TEXT,
 "two_factor_confirmed_at" TEXT NULL DEFAULT NULL,
 "remember_token" TEXT DEFAULT NULL,
 "created_at" TEXT NULL DEFAULT NULL,
 "updated_at" TEXT NULL DEFAULT NULL,
 "is_admin" INTEGER NOT NULL DEFAULT '0',
 "role" TEXT NOT NULL DEFAULT 'user',
 PRIMARY KEY ("id")

);
CREATE TABLE "personal_access_tokens" (
 "id" INTEGER NOT NULL ,
 "tokenable_type" TEXT NOT NULL,
 "tokenable_id" INTEGER NOT NULL,
 "name" TEXT NOT NULL,
 "token" TEXT NOT NULL,
 "abilities" TEXT,
 "last_used_at" TEXT NULL DEFAULT NULL,
 "expires_at" TEXT NULL DEFAULT NULL,
 "created_at" TEXT NULL DEFAULT NULL,
 "updated_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id")



);
CREATE TABLE "api_keys" (
 "id" INTEGER NOT NULL ,
 "user_id" INTEGER NOT NULL,
 "name" TEXT NOT NULL,
 "key" TEXT NOT NULL,
 "key_prefix" TEXT NOT NULL,
 "last_used_at" TEXT NULL DEFAULT NULL,
 "revoked_at" TEXT NULL DEFAULT NULL,
 "created_at" TEXT NULL DEFAULT NULL,
 "updated_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id"),


 CONSTRAINT "api_keys_user_id_foreign" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE
);
CREATE TABLE "notes" (
 "id" TEXT NOT NULL,
 "name" TEXT DEFAULT NULL,
 "link" TEXT,
 "link_summarize" TEXT,
 "description" TEXT,
 "is_public" INTEGER NOT NULL DEFAULT '1',
 "is_favorite" INTEGER NOT NULL DEFAULT '0',
 "is_pinned" INTEGER NOT NULL DEFAULT '0',
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "updated_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "deleted_at" TEXT NULL DEFAULT NULL, "link_summarize_failures" integer not null default '0',
 PRIMARY KEY ("id")
);
CREATE TABLE "tags" (
 "id" TEXT NOT NULL,
 "tag" TEXT NOT NULL,
 "name" TEXT DEFAULT NULL,
 "color" TEXT DEFAULT NULL,
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "updated_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "deleted_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id")

);
CREATE TABLE "taggable_relations" (
 "tag_id" TEXT NOT NULL,
 "related_type" TEXT NOT NULL,
 "related_id" TEXT NOT NULL,
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY ("tag_id","related_type","related_id"),
 CONSTRAINT "taggable_relations_tag_id_foreign" FOREIGN KEY ("tag_id") REFERENCES "tags" ("id") ON DELETE CASCADE
);
CREATE TABLE "files" (
 "id" TEXT NOT NULL,
 "original_name" TEXT NOT NULL,
 "filename" TEXT NOT NULL,
 "mime_type" TEXT NOT NULL,
 "size" INTEGER NOT NULL,
 "s3_key" TEXT NOT NULL,
 "s3_location" TEXT NOT NULL,
 "s3_bucket" TEXT NOT NULL,
 "s3_region" TEXT NOT NULL,
 "s3_etag" TEXT DEFAULT NULL,
 "related_type" TEXT NOT NULL,
 "related_id" TEXT NOT NULL,
 "upload_source" TEXT NOT NULL DEFAULT 'api',
 "metadata" TEXT,
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "updated_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "deleted_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id")
);
CREATE TABLE "drawings" (
 "id" TEXT NOT NULL,
 "user_id" INTEGER NOT NULL,
 "title" TEXT NOT NULL DEFAULT 'Untitled Drawing',
 "data" TEXT,
 "thumbnail" TEXT,
 "is_public" INTEGER NOT NULL DEFAULT '0',
 "created_at" TEXT NULL DEFAULT NULL,
 "updated_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id"),

 CONSTRAINT "drawings_user_id_foreign" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE
);
CREATE TABLE "transactions" (
 "id" TEXT NOT NULL,
 "type" TEXT NOT NULL,
 "amount" INTEGER NOT NULL,
 "description" TEXT DEFAULT NULL,
 "transaction_date" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "updated_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "deleted_at" TEXT NULL DEFAULT NULL,
 PRIMARY KEY ("id")
);
CREATE TABLE "metadata" (
 "id" TEXT NOT NULL,
 "name" TEXT NOT NULL,
 "data" TEXT NOT NULL,
 "created_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 "updated_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY ("id")
);
CREATE TABLE "short_links" ("id" varchar not null, "slug" varchar not null, "destination_url" text not null, "title" varchar, "is_active" tinyint(1) not null default '1', "expires_at" datetime, "clicks_count" integer not null default '0', "last_clicked_at" datetime, "created_at" datetime, "updated_at" datetime, primary key ("id"));
CREATE UNIQUE INDEX "short_links_slug_unique" on "short_links" ("slug");
CREATE TABLE "short_link_clicks" ("id" varchar not null, "short_link_id" varchar not null, "clicked_at" datetime not null, "referrer_host" varchar, "referrer_url" text, "country" varchar, "device_type" varchar not null default 'unknown', "browser" varchar, "os" varchar, "is_bot" tinyint(1) not null default '0', "visitor_hash" varchar not null, "query_string" text, "created_at" datetime, foreign key("short_link_id") references "short_links"("id") on delete cascade, primary key ("id"));
CREATE INDEX "short_link_clicks_short_link_id_clicked_at_index" on "short_link_clicks" ("short_link_id", "clicked_at");
