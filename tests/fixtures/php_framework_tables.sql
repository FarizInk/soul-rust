-- Schema only (no rows) of soul's PHP framework tables, from `.schema` of production.
-- Used by tests/adopt_database.rs to rebuild a PHP-shaped database.
CREATE TABLE "cache" (
 "key" TEXT NOT NULL,
 "value" TEXT NOT NULL,
 "expiration" INTEGER NOT NULL,
 PRIMARY KEY ("key")

);
CREATE TABLE "cache_locks" (
 "key" TEXT NOT NULL,
 "owner" TEXT NOT NULL,
 "expiration" INTEGER NOT NULL,
 PRIMARY KEY ("key")

);
CREATE TABLE "jobs" (
 "id" INTEGER NOT NULL ,
 "queue" TEXT NOT NULL,
 "payload" TEXT NOT NULL,
 "attempts" INTEGER NOT NULL,
 "reserved_at" INTEGER DEFAULT NULL,
 "available_at" INTEGER NOT NULL,
 "created_at" INTEGER NOT NULL,
 PRIMARY KEY ("id")

);
CREATE TABLE "failed_jobs" (
 "id" INTEGER NOT NULL ,
 "uuid" TEXT NOT NULL,
 "connection" TEXT NOT NULL,
 "queue" TEXT NOT NULL,
 "payload" TEXT NOT NULL,
 "exception" TEXT NOT NULL,
 "failed_at" TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY ("id")

);
CREATE TABLE "job_batches" (
 "id" TEXT NOT NULL,
 "name" TEXT NOT NULL,
 "total_jobs" INTEGER NOT NULL,
 "pending_jobs" INTEGER NOT NULL,
 "failed_jobs" INTEGER NOT NULL,
 "failed_job_ids" TEXT NOT NULL,
 "options" TEXT,
 "cancelled_at" INTEGER DEFAULT NULL,
 "created_at" INTEGER NOT NULL,
 "finished_at" INTEGER DEFAULT NULL,
 PRIMARY KEY ("id")
);
CREATE TABLE "sessions" (
 "id" TEXT NOT NULL,
 "user_id" INTEGER DEFAULT NULL,
 "ip_address" TEXT DEFAULT NULL,
 "user_agent" TEXT,
 "payload" TEXT NOT NULL,
 "last_activity" INTEGER NOT NULL,
 PRIMARY KEY ("id")


);
