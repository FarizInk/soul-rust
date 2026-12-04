# soul-rust Fase 1: Fondasi — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Aplikasi Laravel for Rust yang berjalan di Docker dev, membaca database SQLite soul apa adanya, dengan frontend Vue (dan pulau React Excalidraw) yang sudah terpasang, login web, dan auth API yang kompatibel dengan fariz.dev.

**Architecture:** Skeleton resmi `laravel/rust` (0.2.x) diubah ke SQLite + Vue. Skema app soul dibuat oleh satu migration yang menjalankan DDL verbatim dari DB produksi. DB produksi yang sudah ada "diadopsi" oleh command `soul:adopt-database` tanpa menjalankan DDL. Auth API memakai `RequestGuard` sendiri yang kompatibel dengan token Sanctum dan API key `sk_live_`.

**Tech Stack:** Rust ≥ 1.99, `laravel-rust` 0.2.x (feature `database-sqlite`, `s3`), Inertia v3 + Vue 3 + TypeScript + Tailwind 4, React 19 (khusus Excalidraw), Vite Plus, Docker Compose.

**Spec:** [`docs/superpowers/specs/2026-12-04-soul-rust-migration-design.md`](../specs/2026-12-04-soul-rust-migration-design.md). Perilaku yang harus direproduksi ada di [`2026-12-04-soul-behavior-inventory.md`](../specs/2026-12-04-soul-behavior-inventory.md) ("Inventaris §N").

**Fase berikutnya** (rencana terpisah, ditulis setelah Fase 1 selesai karena hasil spike Task 2 memengaruhinya):
- **Fase 2:** Shortlinks (§4.9).
- **Fase 3:** Notes + Tags + Files (S3) + Search + Summarizer/job summarize (§4.4, §4.5, §4.7, §4.11, §4.13).
- **Fase 4:** Finance, Dashboard, API keys, Settings, Drawings, Temp upload/file share (§4.3, §4.6, §4.8, §4.10, §4.12, §4.16).
- **Fase 5:** Spotify, Backup, scheduler, benchmark, `docs/deploy-vps.md`, gladi cutover di salinan DB (§4.14, §4.15, §4.19, §6).

## Global Constraints

- Docs framework: baca dari crate `laravel-rust` di `~/.cargo/registry/src/*/laravel-rust-*/docs/` (laravel.com memblokir fetch otomatis). Skill agent bawaan skeleton ada di `.agents/skills/`.
- Library aplikasi tetap bernama `app` (`[lib] name = "app"`). Nama package: `soul-rust`.
- Database: SQLite saja. Feature `database-postgres`, `redis` dan `sqs` dihapus. Default `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000`.
- Skema tabel app **identik** dengan soul (spec §3.2). Tidak ada rename kolom atau tipe.
- Kontrak publik (path, method, kunci JSON, status) sama dengan soul kecuali yang tercantum di spec §4.20.
- Setiap solusi sementara diberi komentar `// LARAVEL-RUST-UPGRADE: <apa yang dicek>` dan baris di tabel "Register LARAVEL-RUST-UPGRADE" spec.
- Setiap keanehan atau kendala framework dicatat di `docs/laravel-rust-notes.md` (tanggal, versi crate, apa yang terjadi, workaround).
- Data produksi hanya dibaca. Salinannya disimpan di `storage/prod-copy/` (di-`.gitignore`) dan **tidak pernah di-commit** atau dipakai sebagai fixture.
- Semua perintah dijalankan di dalam container dev: `docker compose run --rm app <cmd>` atau `docker compose exec app <cmd>`.
- Commit message mengikuti Conventional Commits (`feat:`, `chore:`, `test:`, `docs:`) dan diakhiri `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Tidak ada push tanpa permintaan Fariz.

## Review Focus

1. **Token lama fariz.dev setelah cutover.** Token `<id>|<plain>` yang diterbitkan Sanctum PHP harus tetap ter-autentikasi. Dipin di Task 7 (`old_sanctum_token_authenticates`).
2. **Header Bearer yang aneh:** `bearer` huruf kecil, token tanpa `|`, `abc|xyz` (id bukan angka), `|`, atau string kosong. Hasilnya harus 401 (atau tamu di route opsional), **tidak pernah 500**. Dipin di Task 7 (`malformed_tokens_are_rejected_not_errors`).
3. **Tiga proses (web, queue, scheduler) menulis ke satu file SQLite.** Tanpa WAL dan `busy_timeout`, akan muncul error `database is locked`. Dipin di Task 1 (`sqlite_runs_in_wal_mode`).
4. **Email login dengan huruf besar** (`Fariz@Example.com`). Web soul me-lowercase input (Fortify `lowercase_usernames`), dan API diputuskan ikut me-lowercase. Dipin di Task 6 dan Task 7 (`login_is_case_insensitive_on_email`).
5. **Timestamp tulisan Rust vs tulisan PHP.** Kalau formatnya berbeda (misalnya `T`/`Z` vs spasi), perbandingan string di SQL (`deleted_at`, `expires_at < now`) dan rollback ke soul PHP bisa salah. Dipin di Task 2 (pertanyaan Q2) dan Task 4 (`written_timestamps_sort_with_php_rows`).

---

## File Structure (Fase 1)

```
soul-rust/
├── Dockerfile.dev, docker-compose.yml, .dockerignore         # Task 1
├── Dockerfile, docker-compose.prod.yml, .github/workflows/docker-image.yml  # Task 8
├── Cargo.toml, build.rs, .cargo/config.toml, .env.example     # Task 1 (dari skeleton)
├── database/
│   ├── migrations/2026_12_04_000000_create_soul_tables.rs     # Task 3: jalankan soul_tables.sql
│   ├── migrations/<framework tables>.rs                       # Task 3: cache/queue macro sesuai hasil spike
│   ├── sql/soul_tables.sql                                    # Task 3: DDL verbatim dari prod
│   └── seeders/mod.rs                                         # Task 4: seeder dev
├── src/
│   ├── app.rs, main.rs, lib.rs, testing.rs                    # Task 1, 6, 7
│   ├── config/{database.rs, cors.rs, services.rs, mod.rs}     # Task 1, 7
│   ├── console/{mod.rs, adopt_database.rs, create_user.rs}    # Task 3, 6
│   ├── models/{mod.rs, user.rs, personal_access_token.rs, api_key.rs, note.rs, tag.rs,
│   │           file.rs, drawing.rs, transaction.rs, metadata.rs, short_link.rs,
│   │           short_link_click.rs}                           # Task 4
│   ├── support/{mod.rs, soft_deletes.rs, sanctum.rs}          # Task 4, 7
│   ├── auth/{mod.rs, api_token_guard.rs}                      # Task 7
│   ├── http/handlers/{auth.rs, api_auth.rs, health.rs, home.rs, dashboard.rs}  # Task 6, 7
│   ├── http/middleware/{handle_inertia_requests.rs, is_admin.rs, require_api_auth.rs}  # Task 6, 7
│   └── routes/{web.rs, api.rs, channels.rs}
├── resources/
│   ├── js/app.ts, js/excalidraw.ts, js/pages/**, js/components/**, js/layouts/**,
│   │   js/composables/**, js/lib/**, js/routes/** (helper manual), js/wayfinder/index.ts  # Task 5
│   ├── css/**                                                 # Task 5
│   └── views/{app.html, excalidraw/*.html}                    # Task 5 (excalidraw: kerangka saja)
├── tests/{compat_prod_copy.rs, schema.rs, models.rs, web_auth.rs, api_auth.rs, health.rs}
└── docs/{laravel-rust-notes.md, superpowers/...}
```

---

### Task 1: Lingkungan dev Docker + scaffold aplikasi

**Files:**
- Create: `Dockerfile.dev`, `docker-compose.yml`, `.dockerignore`, `docs/laravel-rust-notes.md`
- Create (dari skeleton): seluruh isi skeleton `laravel/rust`, disalin ke root repo tanpa menimpa `docs/`
- Modify: `Cargo.toml`, `.env.example`, `src/config/database.rs`, `.gitignore`
- Test: `tests/database.rs`

**Interfaces:**
- Produces: perintah `docker compose run --rm app <cmd>`; `docker compose up` menjalankan server di `:8000` dan Vite di `:5173`; aplikasi memakai SQLite di `storage/app/database.sqlite`.

- [ ] **Step 1: `git init` di `~/projects/fariz/soul-rust`.** `.gitignore` awal: `/target`, `/node_modules`, `/public/build`, `/bootstrap/ssr`, `.env`, `/storage/app/*.sqlite*`, `/storage/prod-copy/`.
- [ ] **Step 2: Tulis `Dockerfile.dev`.**
  - Base `rust:1-bookworm`. Tambahkan Node.js 24 LTS, `sqlite3`, `git`, `curl`.
  - User non-root dengan `ARG UID=1000`/`GID=1000` supaya file di bind mount tetap milik user host.
  - Pasang Laravel CLI baru: `curl -fsSL https://laravel.com/install.sh | sh` sebagai user tersebut, lalu tambahkan `~/.laravel/bin` ke `PATH`.
  - **Kalau install.sh gagal** (laravel.com sering mengembalikan 403 untuk klien otomatis), jangan pasang CLI. Pakai padanannya: `cargo run -- <cmd>` untuk command app dan `npm run dev` untuk `laravel dev`. Catat keputusan ini di notes.
- [ ] **Step 3: Tulis `docker-compose.yml`.** Satu service `app`:
  - build `Dockerfile.dev`, `working_dir: /app`;
  - volume: `.:/app`, named volume `cargo-home:/usr/local/cargo` (berisi registry dan `build-dir` skeleton `{cargo-cache-home}/build/laravel-rust`), dan `node_modules:/app/node_modules`;
  - port `8000:8000`, `5173:5173`;
  - env `SERVER_HOST=0.0.0.0`, `TZ=Asia/Jakarta`;
  - command `npm run dev`.
- [ ] **Step 4: Verifikasi toolchain.**
  Run: `docker compose run --rm app sh -c 'rustc --version && node --version && (laravel --version || true)'`
  Expected: `rustc 1.99` atau lebih baru, `v24.x`, dan `Laravel CLI …` kalau CLI terpasang.
- [ ] **Step 5: Scaffold.** Di container, jalankan `laravel new /tmp/app --rust`. Fallback tanpa CLI: `git clone --depth 1 https://github.com/laravel/rust /tmp/app && rm -rf /tmp/app/.git`. Salin isinya ke `/app` tanpa menimpa `docs/`. Lalu jalankan `npm install` dan, kalau `.env` belum ada, `cargo run -- key:generate`.
- [ ] **Step 6: Ubah ke SQLite.**
  - `Cargo.toml`: `name = "soul-rust"`, `laravel-rust = { version = "0.2", features = ["database-sqlite", "s3"] }`.
  - `src/config/database.rs`: koneksi default `sqlite` dengan URL dari Global Constraints, menggantikan `postgres`.
  - `.env.example`: `APP_NAME=Soul`, `DB_CONNECTION=sqlite`, `DATABASE_URL=…` (Global Constraints), `SERVER_HOST=0.0.0.0`, `CACHE_STORE=database`, `QUEUE_CONNECTION=database`, `SESSION_DRIVER=database`.
  - Hapus env Redis/SQS yang tidak dipakai.
- [ ] **Step 7: Tulis test `sqlite_runs_in_wal_mode`** di `tests/database.rs`. Jalankan `PRAGMA journal_mode` lewat `db::query!(...)` dan pastikan hasilnya `wal`. Catatan: `testing.rs` boleh memakai DB test terpisah; test ini memastikan opsi URL benar-benar diterapkan pada koneksi.
- [ ] **Step 8: Jalankan semua test.**
  Run: `docker compose run --rm app cargo test`
  Expected: test skeleton (`the_welcome_page_renders`, `the_api_reports_laravels_version`) dan `sqlite_runs_in_wal_mode` PASS. Kalau test WAL gagal, perbaiki URL atau konfigurasi koneksi, jangan hapus test-nya.
- [ ] **Step 9: Smoke test server.** Run: `docker compose up -d`, lalu `curl -s -o /dev/null -w '%{http_code}' localhost:8000/up`. Expected: `200`. Setelah itu `docker compose down`.
- [ ] **Step 10: Buat `docs/laravel-rust-notes.md`** dengan bagian "Setup", berisi waktu compile pertama, apakah CLI terpasang, dan versi crate dari `Cargo.lock`.
- [ ] **Step 11: Commit** dengan pesan `chore: scaffold laravel-rust app with sqlite and docker dev env`.

---

### Task 2: Spike kompatibilitas data (terhadap salinan DB produksi)

Tujuannya **menjawab pertanyaan**, bukan menghasilkan kode produksi. Hasilnya adalah bagian "Spike: kompatibilitas data" di `docs/laravel-rust-notes.md` yang berisi jawaban Q1–Q7. Task 3 dan Task 4 bergantung pada jawaban ini.

**Files:**
- Create: `tests/compat_prod_copy.rs` (semua test `#[ignore]`, dijalankan manual)
- Modify: `docs/laravel-rust-notes.md`

**Interfaces:**
- Consumes: salinan DB dari Step 1.
- Produces: jawaban Q1–Q7 beserta keputusan yang dipakai Task 3 dan Task 4.

- [ ] **Step 1: Salin DB produksi (read-only).** Jalankan `sqlite3 -readonly ~/projects/fariz/soul/database/database.sqlite ".backup storage/prod-copy/soul.sqlite"` di host. Salinan ini konsisten walau ada file WAL. Jangan pernah membuka file aslinya untuk menulis.
- [ ] **Step 2: Tulis test spike** di `tests/compat_prod_copy.rs`. Test berjalan dengan `DATABASE_URL=sqlite://storage/prod-copy/<copy>.sqlite` pada salinan kedua yang boleh rusak. Struct `#[model]` sementara didefinisikan di file test.
  - `q1_uuid_v4_text_ids_load`: baca 5 `notes` (UUID v4) dan 2 `short_links` (UUID v7) dengan `id: Uuid`.
  - `q2_php_timestamps_load_and_rust_format`: baca `created_at` (`YYYY-MM-DD HH:MM:SS`) sebagai `Timestamp`, buat satu baris baru lewat model, lalu baca string mentahnya dengan `db::query!`.
  - `q3_integer_booleans_load`: `notes.is_public` dibaca sebagai `bool`.
  - `q4_json_text_columns_load`: `metadata.data` dan `files.metadata` dibaca sebagai `serde_json::Value` atau tipe JSON ORM.
  - `q5_php_bcrypt_hash_verifies`: buat hash dengan `php -r 'echo password_hash("spike-password", PASSWORD_BCRYPT, ["cost"=>4]);'` (`$2y$04$…`). Simpan ke user di salinan, lalu `hash::check("spike-password", …)` harus `true`.
- [ ] **Step 3: Jalankan.**
  Run: `docker compose run --rm -e DATABASE_URL=… app cargo test --test compat_prod_copy -- --ignored --nocapture`
  Catat hasil tiap test (lolos atau error persisnya).
- [ ] **Step 4: Q6, tabel migrations.** Di salinan yang boleh rusak, jalankan `cargo run -- migrate:status` (atau command "checking which migrations have run" di `docs/migrations.md`), lalu `cargo run -- migrate`. Yang dicatat:
  - nama dan kolom tabel migrations Laravel Rust;
  - apakah baris PHP di tabel `migrations` (`id, migration, batch`) dibaca atau bentrok;
  - apa yang terjadi pada tabel yang sudah ada.
- [ ] **Step 5: Q7, tabel framework.** Bandingkan DDL `cache`, `cache_locks`, `jobs`, `failed_jobs`, `job_batches` dan `sessions` milik PHP (`.schema`) dengan yang dibuat `laravel::cache::tables!()`, `laravel::queue::tables!()` dan migration sessions skeleton (jalankan di DB kosong). Catat mana yang identik dan mana yang berbeda.
- [ ] **Step 6: Tulis keputusan di notes** dengan aturan berikut:
  - **Q1 gagal** → kolom id UUID memakai `id: String`, dan id baru dibuat sebagai UUID v7 string. `// LARAVEL-RUST-UPGRADE`.
  - **Q2:**
    - Kalau `Timestamp` tidak bisa membaca format PHP, buat newtype `PhpTimestamp` di `src/support/` dengan Decode/Encode format `%Y-%m-%d %H:%M:%S`, dan pakai di semua model. `// LARAVEL-RUST-UPGRADE`.
    - Kalau bisa membaca tapi **menulis** format berbeda (`T`, `Z`, atau pecahan detik), cek apakah `DB_TIME_PRECISION` atau opsi lain bisa menyamakannya. Kalau tidak bisa, tetap pakai `PhpTimestamp` supaya urutan string dan rollback ke PHP aman.
  - **Q3/Q4 gagal** → newtype serupa per tipe, beserta catatan dan penanda.
  - **Q5 gagal** → **berhenti** dan laporkan ke Fariz sebelum lanjut. Login dengan password lama adalah syarat spec.
  - **Q6/Q7** → tuliskan langkah persis yang akan dilakukan `soul:adopt-database` (Task 3): tabel PHP apa yang di-rename menjadi `php_<nama>`, tabel framework apa yang dipakai ulang, dan baris apa yang dimasukkan ke tabel migrations Rust.
- [ ] **Step 7: Commit** dengan pesan `test: data compatibility spike against prod copy (ignored)`. File test boleh tetap ada dengan `#[ignore]` sebagai dokumentasi.

---

### Task 3: Skema baseline + command adopsi DB produksi

**Files:**
- Create: `database/sql/soul_tables.sql`, `database/migrations/2026_12_04_000000_create_soul_tables.rs`, `src/console/adopt_database.rs`, `tests/schema.rs`
- Modify: `database/migrations/` (hapus migration users skeleton; framework tables sesuai hasil Q7), `src/console/mod.rs`

**Interfaces:**
- Consumes: keputusan Q6/Q7 dari Task 2.
- Produces: DB baru (dev/test) dengan skema identik produksi. Command `soul:adopt-database` dengan opsi `--dry-run`.

- [ ] **Step 1: Buat `database/sql/soul_tables.sql`.** Isinya hasil `sqlite3 storage/prod-copy/soul.sqlite ".schema <tabel>"`, **verbatim**, termasuk index, untuk tabel: `users`, `sessions` (kalau Q7 identik), `personal_access_tokens`, `api_keys`, `notes`, `tags`, `taggable_relations`, `files`, `drawings`, `transactions`, `metadata`, `short_links` dan `short_link_clicks`. Tabel `events`, `password_reset_tokens` dan tabel framework PHP tidak dimasukkan.
- [ ] **Step 2: Tulis test** di `tests/schema.rs`.
  - `fresh_database_has_soul_tables`: untuk setiap tabel di Step 1, `PRAGMA table_info(<tabel>)` mengembalikan nama kolom yang sama persis dengan konstanta yang ditulis tangan di test (diambil dari `.schema` produksi).
  - `fresh_database_has_framework_tables`: `cache`, `cache_locks`, `jobs` dan `failed_jobs` ada.
- [ ] **Step 3: Jalankan test, harus FAIL.** Run: `cargo test --test schema`. Expected: FAIL (tabel belum ada).
- [ ] **Step 4: Migration `2026_12_04_000000_create_soul_tables.rs`.** Isinya `db::query!(include_str!("../sql/soul_tables.sql")).unprepared()` atau padanan API migration yang menerima SQL mentah (cek `docs/migrations.md`). Hapus `0001_01_01_000000_create_users_table.rs` milik skeleton. Pertahankan atau sesuaikan migration cache/jobs skeleton sesuai Q7.
- [ ] **Step 5: Jalankan test, harus PASS.** Run: `cargo test --test schema`.
- [ ] **Step 6: Implementasikan command `soul:adopt-database [--dry-run]`** di `src/console/adopt_database.rs` (pola command di `docs/console.md`). Perilakunya mengikuti langkah yang ditulis di notes Task 2 Step 6:
  1. Tolak dengan exit ≠ 0 kalau tabel app soul (Step 1) tidak lengkap.
  2. Rename tabel PHP yang bentrok menjadi `php_<nama>`.
  3. Buat tabel framework yang belum ada.
  4. Catat semua migration soul-rust saat ini sebagai sudah berjalan **tanpa** menjalankannya.
  
  Command harus idempoten: menjalankannya kedua kali tidak mengubah apa pun dan exit 0. `--dry-run` hanya mencetak rencananya.
- [ ] **Step 7: Verifikasi di salinan produksi** (salinan baru dari `storage/prod-copy/soul.sqlite`):
  Run: `DATABASE_URL=sqlite://storage/prod-copy/adopt-test.sqlite cargo run -- soul:adopt-database`, lalu `cargo run -- migrate`, lalu `cargo run -- soul:adopt-database` lagi.
  Expected:
  - `migrate` melaporkan tidak ada migration tertunda.
  - Jumlah baris `notes`, `files`, `short_links`, `short_link_clicks` dan `personal_access_tokens` sama dengan sebelum adopsi (bandingkan dengan `select count(*)`).
  - Run kedua mencetak "already adopted" dan exit 0.
- [ ] **Step 8: Commit** dengan pesan `feat: soul baseline schema and soul:adopt-database command`.

---

### Task 4: Model + helper soft delete

**Files:**
- Create: `src/models/{personal_access_token,api_key,note,tag,file,drawing,transaction,metadata,short_link,short_link_click}.rs`, `src/support/{mod.rs,soft_deletes.rs}`, `tests/models.rs`
- Modify: `src/models/{mod.rs,user.rs}`, `src/lib.rs`, `database/seeders/mod.rs`

**Interfaces:**
- Consumes: tipe id/timestamp hasil Task 2 (`Uuid` atau `String`, `Timestamp` atau `PhpTimestamp`).
- Produces (dipakai semua fase):
  - `#[model]` struct dengan kolom persis seperti `soul_tables.sql`: `User` (+`is_admin: bool`, `role: String`, kolom 2FA tidak dideklarasikan), `PersonalAccessToken`, `ApiKey`, `Note`, `Tag`, `File`, `Drawing`, `Transaction`, `Metadata`, `ShortLink` dan `ShortLinkClick`. Kolom nullable memakai `Option<T>`, dan field rahasia memakai `#[serde(skip)]` (`password`, `remember_token`, `ApiKey.key`, `PersonalAccessToken.token`, `File.s3_*`, sesuai `$hidden` di soul).
  - Relasi: `Note.tags`/`Tag.notes`/`Tag.transactions` lewat `taggable_relations` (pakai relasi many-to-many polimorfik bawaan kalau bisa membaca pivot komposit tanpa kolom `id`; kalau tidak, tambahkan fungsi `Note::tags(&self) -> Result<Vec<Tag>>` dan sejenisnya dengan query manual, plus penanda), `Note.files` (`related_type='note'`), `ApiKey.user`, dan `Drawing.user`.
  - Trait `SoftDeletes` di `src/support/soft_deletes.rs`, diterapkan pada `Note`, `Tag` dan `Transaction`:
    - `active()` → query `deleted_at IS NULL` (dipakai sebagai default oleh semua kode);
    - `only_trashed()`, `with_trashed()`;
    - `async fn soft_delete(&self)` (isi `deleted_at = now`);
    - `async fn restore(&self)` (kosongkan `deleted_at`);
    - `async fn force_delete(self)` (hapus baris).
    
    Mekanismenya (trait generik, macro, atau method inherent) dipilih implementer. Di atas trait: `// LARAVEL-RUST-UPGRADE: ganti dengan soft delete bawaan (withTrashed/onlyTrashed/restore) bila sudah ada di laravel-rust`.
  - Factory untuk `User` (`admin()` state), `Note`, `Tag` dan `ShortLink`, dipakai test semua fase.

- [ ] **Step 1: Tulis test** di `tests/models.rs`:
  - `models_round_trip`: buat lalu baca ulang satu baris per model lewat factory atau `create!`, dan pastikan field kunci sama.
  - `soft_deleted_notes_are_hidden_by_default`: `soft_delete()` pada 1 dari 2 note → `Note::active()` hitung 1, `only_trashed()` hitung 1, `with_trashed()` hitung 2.
  - `restore_clears_deleted_at` dan `force_delete_removes_row`.
  - `note_tags_load_through_taggable_relations`: masukkan baris pivot dengan `related_type='note'`, lalu tags milik note termuat.
  - `written_timestamps_sort_with_php_rows`: sisipkan note dengan `created_at = '2026-01-01 00:00:00'` lewat SQL mentah dan satu note lewat model (now). `ORDER BY created_at` mengembalikan baris PHP lebih dulu, dan string mentah tulisan model cocok dengan regex `^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}`.
  - `user_serialization_hides_secrets`: JSON `User` tidak memuat `password`, `remember_token` atau `two_factor_secret`.
- [ ] **Step 2: Jalankan test, harus FAIL** (model belum ada). Run: `cargo test --test models`.
- [ ] **Step 3: Implementasikan model, relasi, `SoftDeletes` dan factory** sesuai Interfaces.
- [ ] **Step 4: Jalankan test, harus PASS.** Run: `cargo test --test models`.
- [ ] **Step 5: Seeder dev** di `database/seeders/mod.rs`: satu admin `admin@soul.test` / `password` dan beberapa note/tag contoh. Verifikasi dengan `cargo run -- db:seed`.
- [ ] **Step 6: Commit** dengan pesan `feat: models for soul tables with manual soft deletes`.

---

### Task 5: Frontend Vue + pulau React + helper route manual

**Files:**
- Create: `resources/js/app.ts`, `resources/js/excalidraw.ts`, `resources/js/wayfinder/index.ts`, `resources/js/routes/**` (manual), `resources/views/excalidraw/{index,editor,share}.html` (kerangka yang memuat entry Excalidraw; datanya disambungkan di Fase 4)
- Copy dari soul: `resources/js/{pages,components,layouts,composables,lib,types,excalidraw,config}/**`, `resources/css/**`, `resources/images/**`, `public/fonts/**`
- Delete: `resources/js/app.tsx`, `resources/js/pages/{Welcome,Error}.tsx`, `resources/js/welcome/**`
- Modify: `package.json`, `vite.config.ts`, `tsconfig.json`, `resources/views/app.html`
- Test: `npm run check`, `npm run build`

**Interfaces:**
- Produces: modul `@/routes/...` dan `@/actions/...` dengan **nama ekspor dan bentuk panggilan yang sama** dengan hasil generate Wayfinder di soul. Satu helper `defineRoute(method, pattern)` di `resources/js/wayfinder/index.ts` mengembalikan fungsi dengan `.url(args?, options?)`, pemanggilan `fn(args?)` yang menghasilkan `{ url, method }`, dan `.form(args?)` yang menghasilkan `{ action, method }`. Fase 2–5 hanya menambah backend; helper route untuk semua route soul sudah ada sejak task ini.

- [ ] **Step 1: Ganti dependensi.**
  - Hapus `@inertiajs/react`, `@vitejs/plugin-react`, `vgpu` dan `@vgpu/wgsl`.
  - Tambah `@inertiajs/vue3`, `@vitejs/plugin-vue`, `vue`, `vue-tsc`, `react`, `react-dom` dan `@excalidraw/excalidraw`, plus seluruh dependensi UI soul (`reka-ui`, `lucide-vue-next`, `class-variance-authority`, `clsx`, `tailwind-merge`, `vue-input-otp` kalau masih dipakai setelah 2FA dibuang, dan seterusnya). Versi disalin dari `soul/package.json`.
  - Pertahankan `vite-plus`, `laravel-vite-plugin` dan skrip `dev`/`build`/`check` skeleton.
- [ ] **Step 2: `vite.config.ts`.**
  - Plugin: `laravel({ input: ['resources/js/app.ts', 'resources/js/excalidraw.ts'], refresh: ['resources/views/**'], detectTls: false })`, `inertia()` kalau kompatibel dengan Vue, `vue(...)` (opsi `transformAssetUrls` dari soul), dan `tailwindcss()`.
  - Dari soul `vite.config.ts`, bawa: `oxc.jsx` (runtime `automatic`, `importSource: 'react'`) dan `optimizeDeps.include`/`resolve.dedupe` untuk React. Bawa juga `build.rollupOptions` (penggabungan chunk lucide/Reka) beserta komentar alasannya.
  - Server: `host: '0.0.0.0'`, `hmr.host: 'localhost'`, dan `watch.ignored` dari skeleton.
  - Kalau `vite-plus` menolak plugin Vue, ganti ke `vite` biasa dan catat di notes (spec §3.4).
- [ ] **Step 3: `resources/views/app.html`.** Ganti baris vite menjadi `{{ vite("resources/js/app.ts", "resources/js/pages/" ~ page.component ~ ".vue") }}` dan hapus `vite_react_refresh()`. Bawa script bootstrap tema dari `soul/resources/views/app.blade.php` (tema `localStorage.theme`, default gelap) sebelum first paint, serta font yang dipakai soul.
- [ ] **Step 4: Salin kode frontend soul** (daftar di Files). **Jangan** salin `resources/js/actions/**`, `resources/js/routes/**` dan `resources/js/wayfinder/**` hasil generate. Hapus halaman yang dibuang spec (`settings/TwoFactor.vue`, `auth/TwoFactorChallenge.vue`, `auth/VerifyEmail.vue`, `auth/ConfirmPassword.vue`, `auth/Register.vue`, dan halaman Filament/Scribe kalau ada) beserta tautannya di navigasi dan settings.
- [ ] **Step 5: `resources/js/app.ts`.** Isinya `createInertiaApp` dari `@inertiajs/vue3` dengan resolver halaman `./pages/**/*.vue` dan progress bar, sesuai `soul/resources/js/app.ts` tanpa bagian SSR. Pertahankan listener `laravel:restarted` dari `app.tsx` skeleton (versi Vue: `router.reload()`). Halaman error memakai komponen yang di-set `error_page()` di middleware Inertia. Buat `pages/Error.vue` kalau soul belum punya.
- [ ] **Step 6: Helper route manual.**
  1. Daftar semua import dengan `grep -rhoE "from '@/(routes|actions|wayfinder)[^']*'" resources/js | sort -u`.
  2. Untuk setiap modul, buat file dengan nama ekspor yang sama. Path dan method diambil dari tabel route di Inventaris (atau `php artisan route:list` di soul), dikurangi route yang dibuang.
  3. Di `resources/js/wayfinder/index.ts`: `// LARAVEL-RUST-UPGRADE: cek apakah laravel-rust sudah punya generator route TS (padanan Wayfinder); kalau ada, ganti helper manual ini`.
- [ ] **Step 7: Entry Excalidraw.** Salin `soul/resources/js/excalidraw.ts` dan `resources/js/excalidraw/**`. Buat tiga view kerangka di `resources/views/excalidraw/` yang memanggil `{{ vite_react_refresh() }}` dan `{{ vite("resources/js/excalidraw.ts") }}` (handler-nya di Fase 4).
- [ ] **Step 8: Verifikasi.**
  Run: `docker compose run --rm app npm run check`. Expected: lint dan type check lolos tanpa error.
  Run: `docker compose run --rm app npm run build`. Expected: build sukses, `public/build/manifest.json` memuat entry `resources/js/app.ts` dan `resources/js/excalidraw.ts`.
- [ ] **Step 9: Commit** dengan pesan `feat: vue frontend with react excalidraw island and manual route helpers`.

---

### Task 6: Auth web, shared props, admin, `user:create`

**Files:**
- Create: `src/http/handlers/{auth.rs,home.rs,dashboard.rs}`, `src/http/middleware/is_admin.rs`, `src/console/create_user.rs`, `tests/web_auth.rs`
- Modify: `src/app.rs`, `src/routes/web.rs`, `src/http/middleware/{mod.rs,handle_inertia_requests.rs}`, `src/console/mod.rs`

**Interfaces:**
- Consumes: `User` dan factory `User::factory().admin()` (Task 4).
- Produces:
  - Route `GET /` → Inertia `Index`. `GET /login` → `auth/Login {canRegister:false, status}`. `POST /login` (email, password, remember). `POST /logout`.
  - `GET /dashboard` (auth) → Inertia `Dashboard` dengan **bentuk props Inventaris §10 berisi nilai nol/kosong**, ditandai `// TODO(fase-4): data nyata`.
  - Middleware `IsAdmin`: kalau gagal, request JSON mendapat 403 `{success:false,error:{code:"FORBIDDEN",message:"Admin access required"}}`, selain itu 403 dengan pesan `Admin access required.`.
  - Shared props: `name`, `auth.user` (User terserialisasi atau null), `sidebarOpen`, `flash{result,success,error,newKey,summary}` dan `errors`.
  - Command `user:create {name} {email} [--admin]` yang menanyakan password secara interaktif (tanpa echo).

- [ ] **Step 1: Tulis test** di `tests/web_auth.rs`:
  - `guests_are_redirected_to_login`: `GET /dashboard` → redirect ke `/login`.
  - `users_can_log_in_and_reach_dashboard`: post form yang benar → `assert_redirect_to("/dashboard")` dan `assert_authenticated_as(&user)`.
  - `php_bcrypt_hash_logs_in`: update `users.password` lewat SQL mentah dengan hash `$2y$04$…` yang dibuat PHP untuk password `secret-password` (konstanta di test) → login berhasil.
  - `login_is_case_insensitive_on_email`: user `fariz@example.com`, login dengan `Fariz@Example.com` → berhasil.
  - `wrong_password_fails_and_sixth_attempt_is_throttled`: 5 kali gagal tetap kembali dengan error `email`, percobaan ke-6 mendapat pesan throttle atau 429.
  - `logout_ends_the_session`: `assert_guest` setelah logout.
  - `inertia_shares_auth_user_and_flash`: `assert_inertia` pada `/dashboard` memuat `props.auth.user.email` dan kunci `props.flash.result`.
  - `non_admin_json_request_gets_forbidden_shape`: daftarkan route test sementara di belakang `IsAdmin` (lewat builder `testing.rs`) → 403 dengan JSON sesuai Interfaces.
  - `removed_auth_routes_are_gone`: `/register`, `/two-factor-challenge`, `/user/two-factor-authentication` dan `/email/verify` → 404.
- [ ] **Step 2: Jalankan test, harus FAIL.** Run: `cargo test --test web_auth`.
- [ ] **Step 3: Daftarkan session guard** di `src/app.rs` (sudah ada di skeleton: `auth.session::<model::Users<User>>()`). Handler login di `auth.rs`:
  - lowercase dan trim email;
  - throttle 5/menit dengan key `lower(email)|ip`, mengikuti `docs/authentication.md#throttling-login-attempts` (`hit` hanya saat gagal);
  - `Auth::attempt` dengan remember;
  - redirect intended ke `/dashboard`;
  - respons JSON `{"two_factor":false}` untuk request `wantsJson` tanpa header `X-Inertia` (Inventaris §1, `LoginResponse`).
- [ ] **Step 4: Implementasikan** shared props, `IsAdmin`, route `/`, `/dashboard` sementara, dan `user:create`.
- [ ] **Step 5: Jalankan test, harus PASS.** Run: `cargo test --test web_auth`.
- [ ] **Step 6: Uji manual.** `docker compose up`, lalu buka `http://localhost:8000/login`, login dengan admin seeder, dan pastikan dashboard (data kosong) tampil dengan layout soul serta toggle tema berfungsi.
- [ ] **Step 7: Commit** dengan pesan `feat: web session auth, shared inertia props, admin middleware, user:create`.

---

### Task 7: Auth API (fariz.dev): guard token, `/api/login|logout|me|health`, CORS

**Files:**
- Create: `src/support/sanctum.rs`, `src/auth/{mod.rs,api_token_guard.rs}`, `src/http/middleware/require_api_auth.rs`, `src/http/handlers/{api_auth.rs,health.rs}`, `tests/api_auth.rs`, `tests/health.rs`
- Modify: `src/routes/api.rs`, `src/app.rs`, `src/config/cors.rs`, `src/lib.rs`, `Cargo.toml` (`sha2`, `hex`, `crc32fast`, `subtle`, `rand` kalau belum di-reexport laravel)

**Interfaces:**
- Consumes: `User`, `PersonalAccessToken`, `ApiKey` (Task 4).
- Produces (dipakai Fase 2–5 untuk semua route `/api/*`):
  - `src/support/sanctum.rs`:
    - `pub fn generate_plain_token() -> String`: 40 karakter alfanumerik acak dari CSPRNG + `crc32b(40 karakter itu)` dalam hex huruf kecil 8 digit. Prefix kosong (`SANCTUM_TOKEN_PREFIX` soul kosong).
    - `pub fn hash_token(plain: &str) -> String`: `hex(sha256(plain))`.
    - `pub async fn issue_token(user: &User, name: &str) -> laravel::Result<String>`: menyisipkan `personal_access_tokens` (`tokenable_type='App\Models\User'`, `tokenable_id=user.id`, `name`, `token=hash_token(plain)`, `abilities='["*"]'`) dan mengembalikan `"{id}|{plain}"`.
  - `src/auth/api_token_guard.rs`:
    - `pub enum ApiCredential { AccessToken(PersonalAccessToken), ApiKey(ApiKey) }`
    - `pub async fn resolve_bearer(request: &Request) -> laravel::Result<Option<(User, ApiCredential)>>`. Urutannya:
      1. Kalau token mengandung `|`, pecah sekali; bagian kiri harus angka. Cari token berdasarkan `id` lalu bandingkan `hash_token(kanan)` secara constant-time. Kalau tidak ada `|`, cari berdasarkan `token = hash_token(seluruh token)`.
      2. Tolak kalau `expires_at` terisi dan sudah lewat.
      3. Kalau sukses, update `last_used_at`.
      4. Kalau gagal, coba API key: `api_keys.key = hash_token(token) AND revoked_at IS NULL`, lalu update `last_used_at`.
      
      Input yang malformed mengembalikan `Ok(None)`, tidak pernah `Err`.
    - `pub struct ApiTokenGuard;` mengimplementasikan `RequestGuard<User = User>` dengan memanggil `resolve_bearer`, sehingga `Authenticated<User>` bisa dipakai handler.
    - `pub async fn optional_user(request: &Request) -> Option<User>`: untuk route "optional auth" (Fase 3, `GET /api/notes*`). Semua error ditelan dan hasilnya `None`.
  - Middleware `RequireApiAuth` (atau `Authenticate::via::<ApiTokenGuard>()` ditambah penyesuaian respons): tanpa header Bearer → 401 `{"message":"Authentication required."}`; token tidak valid → 401 `{"message":"Invalid API key."}`.
  - Route:
    - `POST /api/login`: validasi `email required|email`, `password required|string|min:8`, dengan email di-lowercase. Sukses → 200 `{token, token_type:"Bearer", expires_in:43200, user:{id,name,email,is_admin}}`. Kredensial salah → 401 `{message:"Invalid credentials"}`. Throttle 5 kegagalan/menit per `lower(email)|ip` → 429.
    - `POST /api/logout` (wajib auth) → hapus token yang dipakai kalau `AccessToken` (API key tidak dicabut) → `{message:"Logged out successfully"}`.
    - `GET /api/me` (wajib auth) → User terserialisasi.
    - `GET /api/health` → `{status:"ok", service:"api", timestamp:<ISO8601>, version:"1.0.0"}`.
    - Health framework `/up` tetap ada.
  - CORS di `src/config/cors.rs`: `api/*` dari semua origin, tanpa credentials (spec §4.2).

- [ ] **Step 1: Tulis test** di `tests/api_auth.rs`:
  - `login_returns_sanctum_format_token`: token cocok dengan `^\d+\|[A-Za-z0-9]{40}[0-9a-f]{8}$`, `token_type == "Bearer"`, `expires_in == 43200`, dan `user` punya tepat kunci `id,name,email,is_admin`.
  - `issued_token_authenticates_me`: login lalu `GET /api/me` dengan `Authorization: Bearer <token>` → 200 dengan email yang benar.
  - `old_sanctum_token_authenticates`: sisipkan baris `personal_access_tokens` lewat SQL mentah dengan `token = sha256("FixturePlainToken0000000000000000000000000abcd1234")` (konstanta di test) → `Bearer <id>|FixturePlainToken…` mendapat 200 di `/api/me`, dan `last_used_at` terisi.
  - `api_key_authenticates_and_revoked_key_does_not`: key `sk_live_` + 40 karakter, disimpan sha256 → 200. Setelah `revoked_at` diisi → 401 `{"message":"Invalid API key."}`.
  - `missing_token_is_401_authentication_required`: `GET /api/me` tanpa header → 401 dengan JSON persis `{"message":"Authentication required."}`.
  - `malformed_tokens_are_rejected_not_errors`: untuk setiap `["", "|", "abc|xyz", "123|", "bearer-without-scheme", "999999|whatever"]` hasilnya 401, bukan 500. Header `authorization: bearer <token-valid>` (huruf kecil) → 200.
  - `expired_token_is_rejected`: `expires_at` kemarin → 401.
  - `logout_deletes_only_current_token`: dua token milik user yang sama, logout dengan token A → A terhapus dan B masih 200.
  - `logout_with_api_key_keeps_key`: logout memakai API key → 200 dan key masih berlaku.
  - `wrong_password_is_401_invalid_credentials` dan `login_validation_errors_are_422_json`: dengan `Accept: application/json`, bentuknya `{message, errors:{email:[…]}}`.
  - `login_is_case_insensitive_on_email`.
  - `failed_logins_are_throttled`: percobaan ke-6 yang gagal dalam semenit → 429.
  - `cors_allows_any_origin_on_api`: `OPTIONS /api/me` dengan `Origin: https://fariz.dev` → header `access-control-allow-origin` ada.
  
  Di `tests/health.rs`: `api_health_shape` (`assert_json_path("status","ok")`, `version` `"1.0.0"`, `service` `"api"`) dan `framework_health_is_up` (`/up` → 200).
- [ ] **Step 2: Jalankan test, harus FAIL.** Run: `cargo test --test api_auth --test health`.
- [ ] **Step 3: Implementasikan `src/support/sanctum.rs`** dan unit test-nya di file yang sama:
  - `hash_token` cocok dengan vektor `sha256("abc")` = `ba7816bf…20015ad`;
  - `generate_plain_token` panjangnya 48 dan 8 karakter terakhir = `crc32b` dari 40 karakter pertama.
- [ ] **Step 4: Implementasikan guard, middleware, handler, route dan CORS** sesuai Interfaces. Tambahkan di atas `ApiTokenGuard`: `// LARAVEL-RUST-UPGRADE: cek apakah laravel-rust sudah punya API token bawaan (padanan Sanctum); kalau ada, migrasikan guard ini dan tabel personal_access_tokens`. Isi baris register di spec kalau ada penanda baru.
- [ ] **Step 5: Jalankan test, harus PASS.** Run: `cargo test --test api_auth --test health` lalu `cargo test` (semua).
- [ ] **Step 6: Uji manual terhadap salinan produksi yang sudah diadopsi** (Task 3 Step 7): jalankan server dengan `DATABASE_URL` mengarah ke salinan itu, lalu login lewat `curl -X POST localhost:8000/api/login` memakai akun Fariz. **Fariz yang memasukkan password**; agent tidak menyimpan password. Lalu `GET /api/me` dengan token hasil login → 200.
- [ ] **Step 7: Commit** dengan pesan `feat: sanctum-compatible api token guard, api login/logout/me/health, cors`.

---

### Task 8: Image produksi + compose produksi + CI build

**Files:**
- Create: `Dockerfile`, `docker-compose.prod.yml`, `.github/workflows/docker-image.yml`, `.env.production.example`
- Modify: `.github/workflows/ci.yml` (dari skeleton: ubah ke SQLite, hapus service Postgres/Redis), `docs/laravel-rust-notes.md`

**Interfaces:**
- Produces: image `ghcr.io/farizink/soul-rust` dengan entrypoint binary `soul-rust`. Compose produksi berisi service `web`, `queue` dan `scheduler` dari image yang sama, dengan volume bersama `soul-storage:/app/storage`. Fase 5 menulis `docs/deploy-vps.md` di atas ini.

- [ ] **Step 1: `Dockerfile` multi-stage.**
  1. `node:24-bookworm-slim`: `npm ci && npm run build`.
  2. `rust:1-bookworm`: `cargo build --release --locked`, dengan dependensi di-cache lewat layer `Cargo.toml`/`Cargo.lock` terlebih dulu.
  3. `debian:bookworm-slim`: `ca-certificates`, `sqlite3` (untuk backup/debug), user non-root, binary di `/app/soul-rust`, `public/` (termasuk `build/`), `resources/views/` dan `storage/` kosong. `ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000`. `EXPOSE 8000`. `HEALTHCHECK` memanggil `/up` (pakai `curl` yang dipasang, atau binary kalau framework punya command health).
- [ ] **Step 2: `docker-compose.prod.yml`.**
  - `web`: `image: ghcr.io/farizink/soul-rust:${TAG:-latest}`, `env_file: .env`, port `${APP_PORT:-8000}:8000`, `restart: unless-stopped`, logging json-file `10m`×3 (sama dengan soul).
  - `queue`: command `queue:work` (dengan opsi timeout/concurrency yang ditentukan Fase 3).
  - `scheduler`: command `schedule:work`.
  - Ketiganya mount `soul-storage:/app/storage`, dengan `DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000`.
- [ ] **Step 3: Workflow `docker-image.yml`.** Build image di setiap push dan PR. Push ke GHCR (`ghcr.io/${{ github.repository }}`) hanya di push ke `main` dan tag `v*`, memakai `GITHUB_TOKEN`. Cache build dengan `cache-from/cache-to: type=gha`. `ci.yml` menjalankan `cargo test` dan `npm run check` di SQLite.
- [ ] **Step 4: Verifikasi lokal.**
  Run: `docker build -t soul-rust:local .` → sukses.
  Run: `docker compose -f docker-compose.prod.yml up -d` dengan `TAG=local` (image lokal ditag ulang) dan `.env` dari `.env.production.example` + `APP_KEY` dev.
  Expected:
  - `curl localhost:8000/up` → 200 dan `curl localhost:8000/api/health` → `{"status":"ok",…}`;
  - `docker compose -f docker-compose.prod.yml ps` → ketiga service `running`.
- [ ] **Step 5: Ukur jejak awal.** Catat di `docs/laravel-rust-notes.md`: ukuran image (`docker images soul-rust:local`), memori idle per service (`docker stats --no-stream`), dan waktu build release. Tulis juga pembanding dengan soul (±980MB, `soul/docs/benchmarks/2026-08-22-post-sqlite.md`).
- [ ] **Step 6: Matikan stack** (`docker compose -f docker-compose.prod.yml down`), lalu **commit** dengan pesan `chore: production image, compose (web/queue/scheduler) and CI`.

---

## Selesai Fase 1 bila

- `cargo test` dan `npm run check` hijau di container dev.
- `docker compose up` menyajikan halaman login dengan UI soul. Admin bisa login, dan dashboard (data kosong) tampil.
- Token Sanctum lama dan API key berfungsi terhadap salinan DB produksi yang sudah diadopsi.
- Image produksi ter-build. Memori idle tercatat di notes.
- Notes berisi hasil spike Q1–Q7, dan register `LARAVEL-RUST-UPGRADE` di spec sesuai dengan penanda di kode.
