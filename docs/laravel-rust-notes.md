# Catatan pengalaman Laravel for Rust

Catatan migrasi soul (Laravel PHP) ke soul-rust. Isinya hal yang enak, hal yang menyulitkan, bug framework, dan
workaround, beserta versi crate saat ditemukan. Lihat juga spec §7.

## Setup (2026-12-04, `laravel-rust` 0.2.0)

- **Toolchain di container dev** (`Dockerfile.dev`): `rustc 1.100.1`, Node `v24.23.0`, npm `11.21.3`.
- **Laravel CLI `0.5.0`** terpasang lewat `curl -fsSL https://laravel.com/install.sh | sh` tanpa masalah. Yang memblokir klien otomatis hanya halaman docs laravel.com (403), bukan installer-nya.
- **Docs bundel:** `laravel new` tidak punya opsi `--database` untuk Rust. Pilihan driver dilakukan manual lewat feature Cargo (`database-sqlite`) dan `DATABASE_URL`. Docs bundel di crate (`docs/*.md`) adalah referensi utama dan cocok dengan versinya.
- **Waktu:** `laravel new app --rust` (download skeleton, `npm install`, compile pertama) selesai dalam **80 detik** di mesin dev. Isi `Cargo.lock`: 465 paket.
- **Masalah 1: volume `node_modules` milik root.** Named volume yang di-mount ke `/app/node_modules` dibuat root, sehingga user `dev` tidak bisa menulis. Solusinya: buat dan `chown` mount point di `Dockerfile.dev` sebelum `USER dev`. Ini bukan bug framework, tapi jebakan Docker yang wajar dicatat.
- **Masalah 2: setelan `journal_mode=wal` menempel di file DB.** Sekali file diset WAL, file itu tetap WAL walaupun URL tidak lagi menyebut `journal_mode`. Test `sqlite_runs_in_wal_mode` baru terbukti gagal saat diarahkan ke file baru. Test memakai file per worker, `storage/app/<nama>_1.sqlite`.
- **Server:** `npm run dev` (server, queue dan Vite lewat `concurrently` + `nodemon`) menyala, dan `/up` mengembalikan 200 dalam hitungan detik setelah compile tersimpan di cache.

## Spike: kompatibilitas data (2026-12-04, `laravel-rust` 0.2.0)

Dijalankan terhadap salinan backup produksi (`storage/prod-copy/`, tidak di-commit) dengan
`cargo test --test compat_prod_copy -- --ignored --nocapture`. Sumber kebenaran skema adalah produksi
setelah commit soul `37a6f4a`. Commit itu menambah `notes.link_summarize_failures`, yang belum ada saat spec
ditulis dari `f399394`.

| # | Pertanyaan | Hasil | Keputusan |
|---|---|---|---|
| Q1 | `id: Uuid` membaca UUID v4 (notes) dan v7 (short_links) berbentuk teks | ✅ lolos | Pakai `laravel::str::Uuid` untuk semua id UUID. |
| Q2 | `Timestamp` membaca `YYYY-MM-DD HH:MM:SS` buatan PHP | ✅ terbaca (`2026-05-13T10:59:55Z`) | — |
| Q2 | Format yang **ditulis** Rust | ⚠️ `2026-12-04T02:51:19.995039+00:00`. Dengan `DB_TIME_PRECISION=0`: `2026-12-04T02:51:34+00:00`. Tetap ada `T` dan `+00:00`, tidak ada opsi untuk menulis format PHP. | **Normalisasi data lama, bukan tipe kustom.** Presisi diset 0. `soul:adopt-database` mengubah semua kolom timestamp teks berformat PHP menjadi `YYYY-MM-DDTHH:MM:SS+00:00`, sehingga seluruh DB satu format dan perbandingan string SQL aman. Newtype `PhpTimestamp` ditolak karena populasi otomatis `created_at`/`updated_at` dari ORM hanya berlaku untuk tipe `Timestamp`. Rollback ke PHP tetap aman karena rollback memakai salinan DB sebelum cutover (spec §6). |
| Q3 | Boolean `INTEGER 0/1` → `bool` | ✅ (74 publik / 44 privat) | — |
| Q4 | Kolom JSON teks (`metadata.data`, `files.metadata`) → `serde_json::Value` | ✅ | — |
| Q5 | Hash bcrypt PHP `$2y$04$…` diverifikasi `hash::check` | ✅ benar=true, salah=false | Password lama tetap bisa dipakai login. Catatan: `hash::check` itu **async**. |
| Q6 | Tabel `migrations` | ✅ **Format sama dengan PHP** (`id, migration, batch`). Baris PHP terbaca: `migrate:status` menampilkannya sebagai `ran, not registered`. Migration skeleton `0001_01_01_00000{0,1,2}_create_{users,cache,jobs}_table` **bernama sama** dengan milik PHP, sehingga dianggap sudah `ran` di DB produksi dan **tidak akan pernah dijalankan**. | Migration skeleton `0001_*` dihapus. Tabel framework dibuat oleh migration baru bertimestamp 2026-12-04, dan tabel app oleh `create_soul_tables`. Di DB produksi, `soul:adopt-database` mencatat `create_soul_tables` sebagai sudah berjalan, lalu `migrate` biasa menjalankan migration tabel framework. |
| Q7 | Tabel framework PHP vs Rust | ❌ semuanya berbeda. `cache`/`cache_locks`: `expiration` INTEGER vs `datetime`. `jobs`: waktu INTEGER vs `datetime`. `failed_jobs`: `uuid`/`exception` vs `job_id`/`error`. `job_batches`: kolom berbeda. `job_batch_jobs`: baru. `sessions`: `last_activity` INTEGER vs `datetime`. Format payload juga berbeda. | `soul:adopt-database` **me-rename** keenam tabel PHP menjadi `php_<nama>`. Isinya tidak dipakai lagi (cache, sesi dan job PHP); `php_failed_jobs` (±9.000 baris) disimpan sementara untuk referensi. Setelah itu `migrate` membuat tabel versi Rust. Semua user perlu login ulang sekali, dan itu bisa diterima. |

Catatan lain:
- DDL PHP memakai `DEFAULT CURRENT_TIMESTAMP` (format SQLite `YYYY-MM-DD HH:MM:SS`) di beberapa kolom. Insert lewat model selalu mengisi timestamp sendiri dengan format Rust. Insert mentah atau bulk yang **tidak** mengisi kolom tersebut akan menghasilkan format PHP, jadi selalu isi timestamp secara eksplisit.
- Membuka `soul.sqlite` tanpa `-readonly` membuat file `-wal`/`-shm`. Salinan "murni" hanya dibuka dengan `sqlite3 -readonly`.

## Skema baseline & `soul:adopt-database` (2026-12-04, `laravel-rust` 0.2.0)

- **Nama migration:** DB produksi sudah punya migration PHP `2026_12_04_000000_add_link_summarize_failures_to_notes_table`. Karena itu, migration soul-rust memakai seri `2026_12_04_1000xx` (`100000_create_soul_tables`, `100001_create_sessions_table`, `100002_create_cache_tables`, `100003_create_queue_tables`). Nama-nama itu tidak bentrok dan urutannya jatuh setelah semua migration PHP.
- **Alur adopsi di produksi:**
  1. `soul:adopt-database` me-rename tabel framework PHP, menormalisasi timestamp, lalu mencatat **hanya** `create_soul_tables` sebagai sudah berjalan.
  2. `migrate` biasa membuat tabel framework Rust.
  3. `migrate` berikutnya mencetak `No pending migrations found`.

  Diverifikasi di salinan produksi: jumlah baris notes/files/short_links/clicks/tokens/users sama sebelum dan sesudah, dan tidak ada timestamp format PHP yang tersisa.
- **Jebakan `migrations!`:** `git rm` pada file migration terakhir ikut menghapus direktori `database/migrations`, lalu macro `migrations!` gagal compile ("there's no migrations directory").
- **SQL dinamis ditolak saat compile.** `db::query!` hanya menerima literal (bukan `include_str!`), dan `AnyConnection::query` hanya menerima `&'static str`. Untuk SQL dari file, pakai `tx.query(include_str!(..))` atau `db::default_connection()?.query(include_str!(..))`. Untuk identifier dinamis, bungkus dengan `laravel::db::sqlx::AssertSqlSafe(..)`, dan hanya untuk nilai dari konstanta sendiri.
- **Tipe kembalian:** `.unprepared()` mengembalikan `AnyQueryResult`, bukan `()`. Migration harus `?;` lalu `Ok(())`.
- **Index di produksi:** DB produksi (hasil konversi dari MySQL) **tidak punya index sekunder**. Yang ada hanya PK dan dua index `short_links`; `users.email` dan `personal_access_tokens.token` tidak punya unique index. Sesuai spec §3.2, ini dipertahankan apa adanya. Kandidat migration maju setelah cutover kalau dibutuhkan.
- **Tabel lama yang dibiarkan:** `events` dan `password_reset_tokens` tidak dipakai soul-rust dan tidak disentuh adopsi.
- **Image `rust:1-bookworm`** tidak menyertakan `clippy`/`rustfmt`, jadi `Dockerfile.dev` menambahkannya lewat `rustup component add`.

## Frontend Vue + pulau React (2026-12-04, `laravel-rust` 0.2.0, `vite-plus` 1.8.0)

- **`vite-plus` menerima `@vitejs/plugin-vue` tanpa masalah**, jadi tidak perlu kembali ke `vite` biasa (spec §3.4). `inertia()` dari `@inertiajs/vite` juga tetap jalan bersama resolver halaman manual di `app.ts`.
- **Versi `@inertiajs/vite` harus sama dengan `@inertiajs/vue3`.** Skeleton memasang `@inertiajs/vite` 3.8 dan soul memakai `@inertiajs/vue3` 3.11. Akibatnya ada dua salinan `@inertiajs/core`, dan tipe `VisitOptions` bentrok (`Type '"query"' is not assignable`). Keduanya dinaikkan ke `^3.11.0`.
- **`vp check` tidak memeriksa tipe di SFC `.vue`.** Yang diperiksa hanya `.ts`/`.tsx`. Pemeriksaan tipe Vue tetap lewat `npm run types:check` (`vue-tsc --noEmit`), dan CI menjalankan keduanya.
- **JSX:** satu-satunya JSX di proyek ini adalah pulau React Excalidraw, karena tidak ada SFC yang memakai `lang="tsx"`. Karena itu `tsconfig.json` memakai `jsx: react-jsx` + `jsxImportSource: react`. Dengan `jsx: preserve` + `jsxImportSource: vue` warisan soul, komponen React terbaca sebagai VNode Vue dan `React.createElement` gagal di type check.
- **`vp fmt` mengabaikan `resources/css/**`.** CSS soul menyalin token fariz.dev, dan test `bridge-contrast.test.ts` mencari selector apa adanya (`[data-theme="dark"]`). Formatter mengubah tanda kutip sehingga test gagal. Kode TS/Vue diformat sekali dengan gaya skeleton (lebar 120); soul sendiri belum konsisten 80 kolom.
- **Test frontend soul (Vitest, 18 file, 81 test)** dipindahkan dan dijalankan lewat `vp test run` (`npm run test:js`), dengan blok `test` di `vite.config.ts`. Tidak perlu `vitest.config.ts` terpisah.
- **Helper route manual (`resources/js/wayfinder`).** Bentuk panggilannya sama dengan output Wayfinder, kecuali `.form()` yang mengembalikan verb asli (`put`/`patch`/`delete`), bukan `post` + `?_method=`. Alasannya: spoofing laravel-rust hanya membaca field body `_method`, bukan query string, sedangkan Inertia memang mengirim PUT/PATCH/DELETE asli.
- **Warning build `Unknown at rule: @utility`** berasal dari entry Excalidraw yang meng-import `fariz-tokens.css` tanpa Tailwind. Ini sama dengan di soul dan tidak berbahaya.
- **Kode soul yang ikut diperbaiki saat porting:** `types/index.ts` me-reexport `./ui` yang tidak ada (bug lama soul yang tidak tertangkap karena soul tidak menjalankan type check), tipe `Editor` tiptap 3.35, `mount(el!)`, serta beberapa `no-floating-promises` dan `no-useless-fallback-in-spread` di kode Excalidraw.

## Auth API fariz.dev (2026-12-04, `laravel-rust` 0.2.0)

- **`Authenticate::via::<G>()` saja tidak cukup untuk kontrak soul.** Saat guard mengembalikan `None`, framework memberi respons tamu standar: 401 JSON hanya kalau klien minta JSON, selain itu redirect ke login, dan pesannya tidak bisa diatur. soul selalu menjawab 401 JSON dengan dua pesan berbeda (`Authentication required.` / `Invalid API key.`). Karena itu route wajib-auth memakai tuple `(require_api_auth, Authenticate::via::<ApiTokenGuard>())`:
  - `require_api_auth` mencari token, mengembalikan 401 milik soul, lalu menyimpan `ApiAuthenticated { user, credential }` di extensions request.
  - `ApiTokenGuard` membaca extension itu dulu (tidak ada query kedua), sehingga handler tetap bisa memakai `Authenticated<User>`.
  - Logout membaca `credential` dari extension untuk tahu apakah yang dipakai token login (dihapus) atau API key (dibiarkan).
- **Nama modul middleware tidak boleh sama dengan nama fungsinya** (`mod require_api_auth` + `pub use require_api_auth::require_api_auth` → E0255). Sama seperti `admin.rs`/`is_admin`, jadi filenya `middleware/api_auth.rs`.
- **Acak untuk token:** `laravel::str::random(40)` sudah memakai CSPRNG OS, jadi crate `rand` tidak ditambahkan. Yang ditambahkan: `sha2`, `hex`, `crc32fast` (checksum Sanctum), dan `subtle` (perbandingan constant-time).
- **`u64::from_str` menerima `+123`.** Bagian id `<id>|<plain>` divalidasi digit-saja dulu supaya perilakunya sama dengan lookup id Sanctum.
- **Throttle `/api/login` berbagi key dengan login web** (`login:{email}|{ip}`). Kegagalan di salah satu jalur dihitung bersama, jadi brute-force tidak bisa berpindah jalur untuk mendapat jatah 5 lagi.
- **`/api/version` bawaan skeleton dihapus.** soul tidak punya route itu, dan route tersebut membocorkan versi framework ke publik.

## Image produksi & jejak awal (2026-12-04, `laravel-rust` 0.2.0)

- **`Dockerfile` multi-stage:** `node:24-bookworm-slim` (aset) → `rust:1-bookworm` (`cargo build --release --locked`, dependensi di-cache lewat crate stub) → `debian:bookworm-slim` (binary + `public/` + `resources/views/` + `storage/` kosong, user non-root `soul`, `HEALTHCHECK` ke `/up` lewat `curl`). `sqlite3` ikut dipasang untuk backup dan debug.
- **Satu image, tiga service** di `docker-compose.prod.yml`: `web` (binary tanpa argumen = `serve`), `queue` (`queue:work`), dan `scheduler` (`schedule:work`; perintah ini ada di 0.2.0 walaupun docs deployment hanya menyebut cron `schedule:run`). Ketiganya berbagi volume `soul-storage:/app/storage`, tempat SQLite dan file lokal berada. `init: true` dipakai supaya sinyal SIGTERM sampai ke binary.
- **`public/hot` wajib di-exclude dari image** (`.dockerignore` + `rm -f` di stage akhir). Kalau file itu ada, helper `vite()` mengarahkan aset ke dev server Vite.
- **`migrate --force`** dijalankan terpisah sebelum `up` (`docker compose -f docker-compose.prod.yml run --rm web migrate --force`). Urutan cutover lengkap (adopt → migrate → up) ditulis di `docs/deploy-vps.md` (Fase 5).
- **Hasil ukur lokal** (laptop, belum ada trafik, DB kosong):

  | | soul-rust | soul (PHP, `soul/docs/benchmarks/2026-08-22-post-sqlite.md`) |
  |---|---|---|
  | Ukuran image | 240 MB disk / 60 MB terkompresi (`soul-rust:local`) | — |
  | Memori idle `web` | ~26 MiB | Octane + task worker: bagian dari ±980 MiB |
  | Memori idle `queue` | ~17 MiB | 3 worker ≈ 92 MB |
  | Memori idle `scheduler` | ~17 MiB | ≈ 7 MB |
  | **Total idle** | **~60 MiB** | **±980 MiB** (cgroup, stack dev) |
  | Build release (cold, tanpa cache) | 229 detik total; layer dependensi 206 detik, crate app 16 detik | — |

  Angka soul adalah stack dev (ada 18 task worker idle), jadi pembandingnya kasar. Yang jelas, headroom di VPS 1 GB jauh lebih besar. Ukur ulang di VPS setelah cutover.

## Perbaikan dari review akhir Fase 1 (2026-12-04)

- **Id token di atas `i64::MAX` membuat 500.** Driver database mem-bind `u64` sebagai i64 lewat `i64::try_from`, jadi `Bearer 9223372036854775808|x` gagal di-encode dan menjadi server error, bukan 401. Sekarang `parse_id` mem-parse sebagai `i64`. Pelajaran: kunci `u64` dari input pengguna harus dibatasi ke `i64::MAX` sebelum dipakai di query.
- **`TRUSTED_PROXIES` (section `config::proxies::Proxies`) wajib diisi di produksi.** soul ada di belakang Cloudflare. Tanpa proxy tepercaya, `request.ip()` adalah IP proxy untuk semua klien, sehingga throttle login `email|ip` berubah menjadi lockout yang bisa dipicu siapa saja yang tahu email Fariz. Redirect juga memakai `http://`. Nilainya berupa CIDR Cloudflare, atau `*` hanya kalau port origin tidak bisa diakses kecuali lewat proxy. Ini item wajib di checklist cutover (`docs/deploy-vps.md`, Fase 5).
- **TrustHosts:** di `APP_ENV=production`, framework hanya melayani host dari `APP_URL`. Jadi `APP_URL` harus domain publik yang benar, atau semua request dibalas 400.

## Shortlinks — Fase 2 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.9 / inventaris §7: redirect publik `GET /s/{slug}`, pencatatan klik, API admin `/api/links`
(paginator mentah, CRUD, toggle, stats) dan halaman Inertia `/links`. Kode: `src/actions/short_links/`
(padanan `App\Actions\ShortLink\*` + FormRequest), `src/support/visitor_context.rs`, `src/rules.rs`,
handler `short_link*`/`api_short_link*`, route `src/routes/edge.rs`. Semua test Pest shortlink punya padanan di
`tests/short_link_*.rs`, `tests/visitor_context.rs`, `tests/build_destination_url.rs`.

Temuan framework:
- **Grup tanpa middleware = `routing.routes(..)`.** Route di file itu tidak menjalankan grup `web`/`api`: tidak ada
  sesi, cookie, maupun CSRF (`route:list -v` menampilkan `/s/{slug}` tanpa middleware). Hanya middleware global yang
  jalan, sama seperti grup `edge` YALR di soul. Diuji dengan `assert_header_missing("set-cookie")`; di route web
  test client memang melihat `set-cookie` (`XSRF-TOKEN`), jadi asersinya bermakna.
- **Route GET juga melayani HEAD, dan `request.method()` tetap `HEAD` di handler**, jadi "HEAD tidak dihitung" cukup
  dengan membandingkan method.
- **Router tidak punya constraint regex** (padanan `->where('slug', '[A-Za-z0-9-]{1,64}')`). Validasi dilakukan di
  handler, lalu `abort!(404)`. Hasil ke klien sama: 404 HTML (atau JSON kalau minta JSON).
- **`Redirect::to` menolak `Location` dengan byte non-ASCII** (memakai `HeaderValue::try_from(&String)`), lalu
  menjawab 500. PHP `redirect()->away()` mengirim URL apa adanya. Respons 302 dibangun manual dengan
  `HeaderValue::from_bytes` (ditandai `LARAVEL-RUST-UPGRADE`).
- **`APP_KEY` format `base64:…` diterima apa adanya** (`config().app.key` berisi string mentah, `Encrypter` yang
  men-decode). Jadi `APP_KEY` soul bisa dipakai ulang dan `SHORTLINK_HASH_KEY` tidak diperlukan.
- **Validasi:** pesan bawaan (`url`, `regex`, `unique`, `max_length`, `required`) sama persis dengan pesan Laravel PHP.
  `TrimStrings` + `ConvertEmptyStringsToNull` global juga berlaku untuk body JSON, jadi `prepareForValidation` soul
  (trim + `''` → null) cukup ditambah `#[transform(lowercase)]`. Validasi gagal di grup `api` selalu 422 JSON, walau
  tanpa `Accept: application/json` (PHP akan 302); ini lebih baik untuk klien API.
- **`Sometimes<T>` cocok 1:1 dengan `sometimes|required` / `sometimes|nullable`** di `UpdateShortLinkRequest`.
- **`unique(.., ignore = route("short_link"))`** butuh nama parameter route `{short_link}` (snake case model), bukan
  `{shortLink}`. Helper TS `resources/js/routes/links` ikut diganti namanya; URL tidak berubah.
- **Tidak ada `rand`:** slug acak 6 karakter diambil dari `laravel::str::random(16)` (CSPRNG) dengan membuang
  karakter di luar alfabet, sehingga tetap seragam.
- **jiff mem-bundle tzdb** (`tzdb-bundle-always` di `laravel-rust-core`), jadi `in_tz("Asia/Jakarta")` jalan di image
  `debian:bookworm-slim` tanpa paket `tzdata`.
- **Test DB:** trigger `RAISE(ABORT, ..)` yang dibuat di dalam test ikut di-rollback, jadi cocok untuk mensimulasikan
  kegagalan DB (padanan `$this->mock(RecordShortLinkClick)->andThrow(..)`).

### Keputusan & alasan

1. **`APP_KEY` dipakai mentah, termasuk prefix `base64:`**, karena soul memakai `config('app.key')` (string dari env,
   bukan hasil decode). Dibuktikan dengan test vektor `visitor_hash_matches_soul`. Biaya kalau salah: unique visitor
   lama dan baru terbelah.
2. **Pencatatan klik sinkron di request redirect, dalam satu transaksi**, persis soul (tidak ada job). Error dicatat
   `tracing::warn!` lalu diabaikan supaya redirect tetap jalan. Bedanya: PHP menangkap `\Throwable`, Rust hanya
   menangkap `Err` (panic tidak ditangkap).
3. **Format tanggal JSON** mengikuti Fase 1 (`/api/me`): RFC 3339 `2026-12-04T08:28:03Z`, bukan
   `2026-12-04T08:28:03.000000Z` milik PHP. Keduanya ISO 8601 dan dibaca `new Date()` dengan hasil sama.
4. **Respons `POST /api/links` memuat semua kolom** (`title`, `expires_at`, `last_clicked_at` bernilai `null`). PHP
   hanya mengirim atribut yang di-set saat `create`. Ini superset, jadi klien lama tidak rusak.
5. **404 JSON** memakai `{"message":"Not Found"}` bawaan framework, bukan
   `No query results for model [App\\Models\\ShortLink] <id>`. Status code sama.
6. **`expires_at` (`date`)** memakai rule sendiri `PhpDate`/`AfterNow` (`src/rules.rs`) yang menerima RFC 3339
   (`toISOString()` dari halaman Vue), `Y-m-d H:i:s`, `Y-m-d\TH:i[:s]` dan `Y-m-d`; waktu tanpa offset dianggap UTC
   (zona app soul). `strtotime` PHP menerima lebih banyak (`tomorrow`, `+1 day`); klien yang mengirim bentuk itu
   akan mendapat 422.
7. **Urutan daftar:** `created_at desc` lalu `id desc` sebagai tie-breaker (UUID v7 berurutan waktu). PHP `latest()`
   tidak punya tie-breaker, jadi urutan baris dengan detik yang sama tidak terdefinisi.
8. **`Cache-Control: no-store, max-age=0`** persis seperti spec. Symfony sebenarnya mengirim
   `max-age=0, no-store, private`; karena `no-store` sudah melarang cache, efeknya sama.
9. **Input struct (`StoreShortLink`, `UpdateShortLink`) ada di `src/actions/short_links/`**, bukan di handler,
   karena dipakai bersama oleh handler web dan API (padanan FormRequest yang dipakai dua controller).
10. **User-Agent yang bukan UTF-8** terbaca kosong oleh `request.header()` sehingga dianggap bot. PHP memakai byte
    mentahnya. Sangat jarang terjadi.
11. **Label rank** diurutkan per byte saat jumlahnya sama. PHP `sortBy` memakai `<=>`, yang membandingkan string
    numerik secara numerik; hanya berbeda kalau label berupa angka.

## Notes, Tags, Files & summarizer — Fase 3 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.4, §4.5, §4.7, §4.13 (poin 1–4, 6, 7) / inventaris §2, §3, §5, §11. Kode: `src/actions/{notes,tags,files,summarizer}/`,
`src/jobs/summarize_link.rs`, `src/console/summarize_pending_notes.rs`, handler `api_notes`, `api_note_*`,
`api_trashed_notes`, `api_files`, `api_tags`, `notes`, `note_pins`, `note_summaries`, `tags`. Test Pest
NoteApi/Notebook/NoteWeb/NoteSummarizeStatus/NoteSummarizeTrigger/TagApi/TagManager/SummarizerService (+ kasus tag di
RegressionTest) punya padanan di `tests/{note,tag,file}_*.rs`, `tests/summarize*.rs`, `tests/summarizer_service.rs`.
`S3ConnectionTest` (butuh bucket sungguhan) tidak diport; storage diuji dengan `storage::fake("s3")`.

Temuan framework:
- **Route model binding ikut menemukan baris yang di-soft-delete** (framework tidak tahu soft delete). Makro
  `soft_deletes!` dapat `untrashed()` yang menjawab 404, dipanggil di setiap handler yang menerima `Note`/`Tag`.
- **`#[model(route_key = "tag")]`** membuat binding pakai slug (`getRouteKeyName()`), dan
  `unique(Tag::tag, ignore = route("tag"))` tetap membandingkan primary key model yang di-bind. Cocok 1:1.
- **Referensi relasi statis (`Tag::notes.count_where(..)`, `.query(..)`) butuh `use laravel::model::Relation;`**.
  Tanpa itu error-nya menyesatkan ("no method found for fn item `Tag::notes`"), karena prelude tidak mengimpor trait
  itu.
- **`note.files()` pada `#[has_many]` langsung mengembalikan `Builder<File>`** (tanpa `.query()`), sedangkan
  many-to-many mengembalikan `ManyToMany`.
- **Relasi morph-to-many yang di-load diserialisasi sebagai `join: {related: {type, id}, created_at}`**, bukan
  `pivot` ala Eloquent. Bentuk soul (`pivot: {related_id, tag_id}`) dibangun manual di `NoteJson`/`NoteTag`.
  `created_at` di join row diisi otomatis oleh `attach`/`sync`.
- **Handle `client::fake()` harus disimpan** (`let _http = client::fake()...`). Kalau langsung di-drop, request
  berikutnya keluar ke jaringan sungguhan tanpa error (satu test sempat memanggil `93.184.215.14` betulan).
- **Pola `client::fake().with(..)` cocok di mana saja dalam URL**, dan URL Jina memuat URL target
  (`https://reader.test/http://93.184.215.14/post`). Urutan `.with` penting: daftarkan `reader.test/*` lebih dulu.
- **Di test, `dispatch().on_connection("database")` tetap dijalankan sinkron**, jadi status `pending` diuji dengan
  menyisipkan baris `jobs` manual (bentuk payload `{"job":"notes.summarize-link","data":{..}}`, sama dengan yang
  dicek di `tests/queue.rs` milik crate), persis cara test soul.
- **`app.job(..)` tidak memanggil `failed`**, tapi `failed` yang ditulis `pub async fn` di impl `#[job]` tetap method
  biasa dan bisa dipanggil langsung dari test. Atribut `#[job(backoff = 60.seconds())]` tidak butuh impor prelude.
- **`Vec<UploadedFile>` + `max_kilobytes`** melaporkan error di kunci `files` (bukan `files.0`); `each(exists(..))`
  melaporkan di `tag_ids.0`. `LimitUploads::megabytes` menerima `usize`; batas bawaan 16 MB / 20 file per form.
- **`storage::fake("s3")`** menghasilkan `temporary_url` berbentuk `{APP_URL}/s3/<path>?expires=..`, jadi
  `presigned_url` tidak null di test. `put`/`store_as` tidak mengembalikan ETag.
- **`UploadedFile::content_type()` hanya mengenali format biner** (gambar, PDF, arsip). Teks polos menghasilkan `None`,
  jadi `mime_type` jatuh ke tipe yang dikirim browser (PHP `getMimeType()` memakai finfo).
- **Raw string berisi `"#`** (prompt soul memuat `"## Summary"`) memicu error token Rust 2024; pakai `r###"…"###`.
- **`tokio::net::lookup_host`** (cek SSRF) butuh fitur tokio `net` di `Cargo.toml`.
- **Flaky sekali:** satu test gagal boot dengan `database is locked` saat `refresh_database` menulis
  `refreshed_database`, ketika banyak test jalan paralel. Diulang 4× (dan suite penuh) lolos.

### Keputusan & alasan

1. **`summarize_status = pending` dicek dari payload tabel `jobs` milik Laravel Rust**
   (`LIKE '%"notes.summarize-link"%'` + id note), sama seperti soul. Dipilih ketimbang penanda cache karena selalu
   mengikuti isi antrean (penanda cache bisa basi kalau worker dibunuh). Ditandai `LARAVEL-RUST-UPGRADE`. Biaya kalau
   salah: dengan driver antrean lain (redis/sqs) status tidak pernah `pending`, sehingga regenerate bisa dispatch dua
   kali.
2. **`failed` diturunkan dari kolom `link_summarize_failures > 0`**, yang dinaikkan hook `failed` setelah semua retry
   habis. Tidak perlu migrasi. Pesan singkatnya (`summarize_error`) disimpan di cache
   `notes:{id}:summarize-error` selama 7 hari. Urutan status: `null` (tanpa link) → `done` → `pending` → `failed` →
   `idle`. "failed dihapus saat dispatch baru" terpenuhi karena `pending` menang selama job antre, dan pesan error
   dihapus saat dispatch. Hitungan gagal tidak di-reset saat dispatch supaya batas `MAX_FAILURES = 3` di
   `notes:summarize-pending` tetap jalan. `summarize_error` selalu ada di `GET /api/notes/{note}` (null kecuali
   `failed`). Biaya kalau salah: setelah 7 hari status tetap `failed` tetapi pesannya `null`.
3. **Job membaca link note saat jalan**, berhenti tanpa error kalau note hilang, di-trash atau link kosong. Ringkasan
   hanya disimpan kalau link tidak berubah selama proses, dan kegagalan hanya dihitung kalau note masih punya link
   yang di-dispatch (`url` di payload), jadi kegagalan link lama tidak menghukum link baru.
4. **Antrean terpisah `summarize`** dengan service `summarizer` sendiri (`queue:work --queue=summarize
   --concurrency=2`, `stop_grace_period: 65m`, lebih dari 2× timeout job 30 menit sesuai docs queue). Service `queue`
   hanya `--queue=default`. Dev: satu worker `--queue=default,summarize --concurrency=2`. Biaya: deploy bisa menunggu
   sampai 65 menit kalau ringkasan sedang jalan; `docker compose kill summarizer` aman karena job diulang.
5. **Summarizer mengikuti soul `57529aa`, bukan inventaris §11** (yang masih memakai `fetch-combo` hard-coded dan
   timeout fetch 300 s): fetch berurutan 9router web fetch (hanya kalau `NINEROUTER_FETCH_MODEL` diisi, 120 s) → Jina
   Reader (`JINA_READER_URL`, `JINA_API_KEY` opsional, 90 s) → fetch HTML langsung (30 s). Chat non-streaming
   (`stream: false`, 300 s), model bawaan `ollama/glm-5.3-flash`, fallback `reasoning_content`, toleran `data: [DONE]`.
   Env baru: `NINEROUTER_FETCH_MODEL`, `JINA_READER_URL`, `JINA_API_KEY`.
   **Diganti setelah port (2026-12-04, permintaan Fariz, "cleansing" provider):** 9router dan Jina dibuang. Sekarang
   hanya dua pipa: (1) isi halaman dari web fetch Ollama, `POST {OLLAMA_API_URL}/api/web_fetch` (Bearer
   `OLLAMA_API_KEY`, 90 s, respons `{title, content, links}`), lalu fetch HTML langsung kalau gagal atau key kosong;
   (2) ringkasan dari satu endpoint chat kompatibel OpenAI, `POST {AI_BASE_URL}/chat/completions` (default
   `https://ollama.com/v1`, model `glm-5.3-flash`, `stream: false`, 300 s). Alasan: setiap update provider (kredit
   Jina di 9router habis, fetch Ollama via 9router 502 lalu cooldown) merusak summarizer. Format OpenAI dipilih
   untuk chat karena Ollama Cloud, 9router, OpenRouter dan Z.ai sama-sama menerimanya, jadi pindah provider cukup
   ganti `AI_*` di env. Web fetch tetap spesifik Ollama (9router tidak punya search Ollama, dan summarizer tidak
   butuh search). Key fetch sengaja terpisah (`OLLAMA_API_KEY`) supaya key provider chat lain tidak terkirim ke
   ollama.com. Fallback teks: `content` → `reasoning_content` → `reasoning` (Ollama), dan string kosong juga
   dilewati (PHP hanya jatuh ke `reasoning_content` saat null). Toleransi `data: [DONE]` dipertahankan untuk
   gateway seperti 9router. Fetch HTML langsung dipertahankan karena bukan provider (tanpa key, tanpa biaya); kalau
   ingin benar-benar satu pipa, hapus `fetch_direct` di `src/actions/summarizer/fetch.rs`. Env lama
   `NINEROUTER_*`/`JINA_*` dihapus; env baru `AI_BASE_URL`, `AI_API_KEY`, `AI_MODEL`, `OLLAMA_API_URL`,
   `OLLAMA_API_KEY`. Menyimpang dari soul PHP. Catatan lain di dokumen ini yang menyebut 9router/Jina adalah
   histori sebelum perubahan ini.
6. **Fetch HTML langsung memakai regex**, bukan DOMDocument: buang script/style/nav/header/footer/aside/form/iframe/svg,
   ambil `<article>` → `<main>` → `<body>`. Cek SSRF lebih ketat dari PHP: IPv6 (loopback, ULA, link-local), CGNAT,
   alamat IPv4-mapped, dan redirect tidak diikuti.
7. **Chunking berhenti di potongan terakhir.** PHP mengulang sekali lagi dan mengirim sisa overlap (≤1000 karakter)
   sebagai potongan tambahan ke LLM; di sini satu panggilan LLM lebih sedikit. Ukuran tetap 100k karakter, overlap 1k.
8. **Hapus biasa = soft delete saja (D10):** file dan tag tetap ada supaya restore utuh; respons
   `deleted_files_count: 0`, pesan `Note deleted successfully.`. Hapus permanen menghapus objek S3, baris file, relasi
   tag, lalu note.
9. **`delete_file_ids` menerima array atau string JSON** (fariz.dev mengirim string di multipart). Bentuk lain 422
   "The delete file ids field must be an array.". Hanya file milik note itu yang bisa dihapus.
10. **`tag_ids` bertipe UUID dengan `each(exists(Tag::id))`:** id asing jadi 422, bukan 500 (FK) seperti soul. Id ganda
    di-dedupe (primary key pivot).
11. **`link` hanya http/https** (rule `url` bawaan). PHP `url` juga menerima skema lain seperti `ftp://`. Biaya: link
    seperti itu sekarang 422.
12. **`POST /api/files/upload` mewajibkan `related_id`** karena kolomnya NOT NULL (soul `nullable` selalu gagal di
    insert dengan 500). `related_type` bawaan `note`.
13. **D3 diperbaiki:** ketiga endpoint file memakai `temporary_url` (1 jam). ETag tidak tersedia dari API storage,
    jadi `s3_etag=''` dan `s3_location=bucket` (fallback soul).
14. **Pencarian tag mengelompokkan `name OR tag`**; `orWhere` soul tanpa grup membuat tag yang di-trash ikut muncul.
    Hapus tag tetap membersihkan semua relasinya (termasuk transaksi), sama dengan `detach()` soul.
15. **`sort_order` API:** `asc` hanya kalau nilainya (huruf apa pun) `asc`, selain itu `desc` (PHP 500 untuk nilai lain).
    Tie-breaker `id desc`. `limit=0` → 15 seperti `paginate(0)` Laravel.
16. **Batas upload 150 MB per request** di `POST /api/notes`, `PUT|PATCH /api/notes/{note}` dan `/api/files/upload`
    (10 file × 10 MB, sama dengan batas body Octane soul).
17. **Note/tag yang di-trash lewat route binding → 404.** Restore dan hapus permanen memakai `{note_id}` dan
    `with_trashed`; id bukan UUID → 404.
18. **`Summarizer` adalah struct dengan field publik + `from_config()`** supaya halaman `/summarizer` (Fase 7) dan test
    memakainya tanpa env.

## Finance — Fase 4 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.6 / inventaris §4: API `/api/finance*` (transaksi CRUD, daftar trash, restore, ringkasan, recalculate),
`RecalculateFinanceSummaryJob` (queue `default`) dan halaman Inertia `/finance` (`finance/index` +
`components/finance/TransactionModal.vue`). Kode: `src/actions/finance/` (padanan `App\Actions\Finance\*` + validasi
kedua controller), `src/jobs/recalculate_finance_summary.rs`, handler `api_transactions`, `api_trashed_transactions`,
`api_transaction_restores`, `api_finance_summaries`, `api_finance_recalculations`, `finance`. `LedgerTest` dan kasus
finance di `RegressionTest` punya padanan di `tests/finance_web.rs`; kontrak semua endpoint API di
`tests/finance_api.rs`. Salinan produksi (2026-12-04): 0 transaksi, baris `finance_summary` berisi nol semua.

Temuan framework:
- **Update model sudah "dirty check" seperti Eloquent.** `update!` dan builder `model.update().field(..)` melewati
  query (dan `updated_at` tidak berubah) kalau tidak ada nilai yang berubah. Jadi `$transaction->update([... ?? lama])`
  soul cukup diterjemahkan dengan setter untuk nilai yang dikirim; tidak perlu membandingkan manual.
- **`#[serde(rename = "type")]` didukung `#[laravel::input]` dan `#[laravel::query]`.** Kunci error tetap `type` dan
  pesannya sama dengan PHP (`The selected type is invalid.`), jadi field bernama keyword Rust tidak perlu `r#type`.
- **`Column::date()` di SQLite menjadi `strftime('%Y-%m-%d', kolom)`**, identik dengan `whereDate` Laravel PHP, dan
  bisa dibandingkan dengan string mentah dari query (`from`/`to`). Karena semua timestamp sudah dinormalisasi ke
  `…T…+00:00` (UTC), hari yang dibandingkan adalah hari UTC, sama dengan soul.
- **`i64` + `min_value(1)`** menerima angka berbentuk teks (`"1500"`) dan menolak `1.5` dengan pesan PHP
  `The amount field must be an integer.`.
- **Test client: `.json(..)` mengirim `Accept: application/json`**, sehingga validasi gagal di route web dijawab 422
  JSON, bukan redirect. Untuk meniru form Inertia, set `X-Inertia: true` dan `Accept: text/html, application/xhtml+xml`
  *setelah* `.json(..)` (atau pakai `.form(..)`). Aplikasi sungguhan tidak terpengaruh (Inertia mengirim Accept HTML).
- `RequestBuilder::from` menerima `&str`, bukan `String`.
- Suite penuh dijalankan dua kali di fase ini tanpa `database is locked` (lihat catatan flaky Fase 3).

### Keputusan & alasan

1. **"Bulan berjalan" = bulan UTC**, persis soul (`config/app.php` timezone `UTC`, `now()->startOfMonth()`); diuji di
   `the_current_month_is_the_utc_month`. Akibatnya (sama seperti soul): pukul 00:00–06:59 WIB pada tanggal 1, halaman
   masih membuka bulan sebelumnya, sedangkan tombol bulan di Vue (`thisMonth()`) memakai jam browser. Biaya kalau
   salah: tujuh jam pertama tiap bulan menampilkan bulan lalu; ganti dengan `now().in_tz("Asia/Jakarta")` kalau Fariz
   ingin WIB.
2. **`transaction_date` memakai `PhpDate`/`parse_php_date` dari Fase 2** (RFC 3339, `Y-m-d H:i:s`, `Y-m-d\TH:i[:s]`,
   `Y-m-d`; tanpa offset = UTC). Waktu dengan offset dikonversi ke UTC; PHP menyimpan jam dinding offset itu tanpa
   konversi (`2026-10-10T05:00+07:00` → `05:00:00`). Bentuk relatif `strtotime` (`yesterday`) → 422. Halaman Vue
   hanya mengirim `Y-m-d`, jadi tidak berdampak di UI.
3. **`tag_ids` = UUID + `each(exists(Tag::id))`, id ganda di-dedupe**, sama dengan notes (Fase 3). soul `tag_ids.*
   string` menghasilkan 500 (FK / primary key pivot). Update dengan `tag_ids: []` mengosongkan tag, `null`/tidak
   dikirim mempertahankan tag (`isset` PHP).
4. **Relasi tag transaksi dibaca dengan filter `related_type = 'transaction'`** (`MorphToMany` bawaan). soul
   `belongsToMany` tanpa filter tipe; hasilnya sama karena id UUID tidak bentrok antartabel.
5. **Urutan daftar:** `sort_by` ∈ {transaction_date, amount, created_at, updated_at}, lainnya `transaction_date desc`
   (persis soul). `sort_order` `asc` (huruf apa pun) atau `desc`; nilai lain jadi `desc` (PHP 500), seperti Fase 3.
   Tie-breaker `created_at, id` searah dengan urutan utama — penting karena transaksi dari UI semuanya pukul 00:00.
   soul tanpa tie-breaker (SQLite mengembalikan urutan rowid).
6. **`search` kosong/spasi = tanpa filter.** soul memakai `has('search')`, sehingga `?search=` di API menjadi
   `LIKE '%%'` yang menyembunyikan transaksi tanpa deskripsi. Selain itu persis soul: daftar mencocokkan
   `strtolower(search)`, total periode mencocokkan teks apa adanya.
7. **Prop `filters`** berisi kunci yang dikirim request saja (`$request->only`), ditambah `from`/`to` default bulan
   berjalan. Parameter kosong (`?search=`) tidak dikirim (PHP mengirim `null`); Vue memperlakukan keduanya sama.
   `limit` default 50 dan bisa ditimpa `?limit=` (`mergeIfMissing`).
8. **Ringkasan dihitung dengan dua `SUM` bertipe (income, expense)**, bukan satu `SUM(CASE ..)`; hasil sama.
   `GET /api/finance/summary` membaca baris `finance_summary` dengan cast `(int)` PHP (angka, float terpotong, string
   numerik) dan menghitung ulang + menyimpan kalau barisnya belum ada.
9. **Hapus = soft delete saja** (tag tetap untuk restore). Transaksi ter-trash lewat binding → 404 (`untrashed()`),
   termasuk `GET /finance/{id}`; `?edit=` untuk transaksi ter-trash memberi `editing: null` (`find` soul memakai scope
   soft delete). Restore pakai `{transaction_id}` + `only_trashed`, bukan UUID / tidak ter-trash → 404.
10. **Deskripsi kosong saat update mempertahankan deskripsi lama** (`'' → null → ?? lama` di soul), jadi deskripsi
    tidak bisa dikosongkan lewat form. Dipertahankan persis; diuji di `the_ledger_modal_updates_and_deletes_transactions`.
11. **Job `finance.recalculate-summary`**: queue `default`, `tries = 3`, `backoff = 10s` seperti soul; struct tanpa
    field. Hanya `POST /api/finance/recalculate` yang men-dispatch; setiap tulis menghitung ulang secara sinkron.
12. **Refactor kecil kode Fase 3 agar dipakai bersama:** `Pagination`, `per_page`, `php_boolean` pindah ke
    `src/support/listing.rs`; `NoteTag`/`Pivot` menjadi `actions::tags::{PivotedTag, Pivot}`; opsi tag picker
    (`allTags`) menjadi `actions::tags::options()`. Perilaku notes tidak berubah (test notes tetap hijau).

## Temp upload & file share — Fase 5 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.8 / inventaris §6: `POST /api/temp-upload/upload`, `POST /api/temp-upload/shortlink`,
`GET /api/temp-upload/shortlink/{code}` (publik, dipanggil fariz.dev dari origin lain), halaman publik
`/files/{code}` (Inertia `file-share/index`), halaman admin `/temp-upload` (`temp-upload/index`) dan command
`temp-upload:cleanup` (tiap jam, `without_overlapping`). Kode: `src/actions/temp_uploads/` (padanan
`App\Actions\TempUpload\*`), handler `api_temp_uploads`, `api_temp_upload_shortlinks`, `temp_uploads`, `file_shares`,
`src/console/cleanup_temp_uploads.rs`. `FileShareTest` punya padanan di `tests/temp_upload_web.rs`; kontrak API +
D4/D5/D7 + CORS di `tests/temp_upload_api.rs`; cleanup + D6 di `tests/temp_upload_cleanup.rs`.

Temuan framework:
- **Upload multipart di-stream ke file sementara, tidak ditahan di memori.** `laravel::http::upload::read` (crate
  `laravel-rust-http`) memakai `multer`: field teks masuk memori (dibatasi `LimitBody`), setiap file ditulis ke
  `tempfile` di `std::env::temp_dir()` (`/tmp` di container) dan dihapus setelah request selesai. `store_as(..).disk("s3")`
  membuka file itu dan mengirimnya lewat S3 multipart upload per 8 MB (`storage/bucket.rs`, `PART = 8 MiB`). Jadi
  upload 1 GB memakan disk ±1 GB sementara dan RAM hanya beberapa buffer 8 MB — aman untuk VPS 1 GB. Bandingkan soul:
  Swoole `package_max_length` 150 MB menahan seluruh body di memori.
- **`LimitUploads` dicek dua kali:** `Content-Length` di atas batas langsung 413 saat request di-route (sebelum
  middleware route seperti `Throttle` dan sebelum body dibaca); body tanpa panjang dihentikan saat terbaca melewati
  batas. Batas jumlah file per form = `SERVER_MAX_FILE_UPLOADS` (default 20) → 413; `max_items(10)` → 422.
- **`Timeout` bawaan 30 detik juga mencakup pembacaan body.** `EnforceService` membungkus seluruh future handler, dan
  extractor `Valid<T>` membaca multipart di dalamnya. Upload 150 MB lewat koneksi lambat akan 503 setelah 30 detik.
  Karena itu semua route upload (termasuk route Fase 3: `POST /api/notes`, `PUT|PATCH /api/notes/{note}`,
  `POST /api/files/upload`) sekarang memakai `Timeout::after(30.minutes())`.
- **`Throttle` untuk tamu dikunci per IP** (sesuai `TRUSTED_PROXIES`); `.bucket("temp-upload")` memisahkan hitungannya
  dari throttle lain dengan angka sama. 429 di grup `api` selalu JSON `{"message":"Too Many Attempts."}` + `Retry-After`,
  dan header CORS tetap ada sehingga fariz.dev bisa membaca statusnya. Di test, `app.travel(1.minutes())` mengisi
  ulang token bucket.
- **Filter path JSON pada model:** `Metadata::data.path("shortlink_code").eq(code)` (padanan `where('data->x', ..)`).
- **`exists(.., filter = ..)` + `each(..)`** melaporkan error di `file_ids.N`, persis kunci Laravel. Tipe field harus
  sama dengan kolom (`Vec<Uuid>` untuk `File::id`), jadi string non-UUID ditolak 422 sebelum query.
- **`inertia::render(..).with_status(404)`** menggantikan `->toResponse($request)->setStatusCode(404)`.
- **jiff `strftime("%Y-%m-%dT%H:%M:%S.%6fZ")`** menghasilkan format JSON Carbon (`….000000Z`) persis.
- `laravel::url::to` menerima `&str`, bukan `String`; `Uuid::new_v4` tidak tersedia lewat `laravel::str::Uuid`
  di crate app — pakai `laravel::str::uuid()`.
- Suite penuh dijalankan di fase ini tanpa `database is locked`.

### Keputusan & alasan

1. **Batas body `/api/temp-upload/upload` = 1001 MB** (10 × 100 MB + boundary multipart), bukan 150 MB seperti soul.
   soul mengiklankan "10 file · 100 MB" (Vue admin dan fariz.dev `MAX_FILES`/`MAX_FILE_SIZE`) tetapi Octane/PHP
   memotong di 150 MB per request. Di sini body di-stream ke disk lalu ke S3 (lihat temuan), jadi RAM tidak terpengaruh.
   Biaya kalau salah: satu request anonim bisa memakai ±1 GB disk `/tmp` sementara (dibatasi 10 request/menit/IP).
   Catatan: kalau domain soul diproksi Cloudflare paket Free/Pro, Cloudflare sendiri menolak body > 100 MB (413)
   sebelum sampai ke origin — sama dengan perilaku soul sekarang. Ubah `TEMP_UPLOAD_MEGABYTES` di `src/routes/api.rs`
   kalau ingin lebih ketat.
2. **D7: `Throttle::per_minute(10).bucket("temp-upload")` hanya di route upload.** Shortlink create/get tidak dibatasi
   (murah, dan GET dipakai fariz.dev untuk menyegarkan presigned URL). Request yang gagal validasi juga dihitung.
3. **D4: `file_ids` = `Vec<Uuid>` + `bail` + `each(exists(File::id, filter = upload_source = 'temp-upload'))`**, maks 50.
   Id asing / bukan UUID / file lampiran note → 422 di `file_ids.N`. Saat dibaca, file juga disaring
   `upload_source = 'temp-upload'` (berjaga-jaga untuk baris lama), dan urutannya mengikuti `file_ids` (soul: urutan
   rowid).
4. **D5: shortlink dengan `expires_at` < sekarang dianggap tidak ada**: API 404 `NOT_FOUND`, halaman `/files/{code}`
   404 dengan `files: []` dan `expiresAt: null` (bentuk yang sama dengan kode tak dikenal). Baris tanpa `expires_at`
   tidak pernah kedaluwarsa (seperti `whereNotNull` soul).
5. **D6: cleanup memuat baris `temp-file`/`temp-shortlink` dan membandingkan `expires_at` sebagai `Timestamp`**
   (`parse_php_date`: RFC 3339 dengan/ tanpa pecahan detik, `Y-m-d H:i:s`). Barisnya sedikit karena dihapus sehari
   setelah ditulis, jadi tidak perlu SQL khusus SQLite.
6. **Cleanup tidak menghapus baris file (dan metadata upload-nya) kalau penghapusan objek S3 gagal**; error dicatat dan
   run berikutnya mencoba lagi. soul tetap menghapus barisnya sehingga objek yatim selamanya di bucket. Command keluar
   dengan kode 1 kalau ada error (soul: closure terjadwal tanpa status). Biaya kalau salah: baris dengan kredensial S3
   rusak akan muncul di log tiap jam sampai diperbaiki.
7. **Waktu di kolom JSON memakai format Carbon** (`expires_at`/`created_at` = `Y-m-d\TH:i:s.uuuuuuZ`, `uploaded_at` =
   `…+00:00`), sama dengan yang ditulis soul, sehingga baris tetap terbaca soul kalau rollback. Ini berbeda dengan
   ruling Fase 2 (kolom timestamp → `…Z`), karena nilai ini data tersimpan, bukan serialisasi kolom. `created_at` di
   props halaman admin = `toIso8601String()` (`+00:00`).
8. **Kode shortlink `lower(random(8))`** dengan `laravel::str::random` (CSPRNG) dan cek unik di baris `temp-shortlink`;
   `shortlink_url` = `url::to("/files/{code}")` (APP_URL; soul `url()` memakai host request, yang di produksi sama
   karena TrustHosts mewajibkan `APP_URL` domain publik).
9. **`files::upload` Fase 3 dipecah menjadi `files::store` + `slugged_stem`** supaya temp upload memakai jalur simpan
   yang sama (`temp/Y/m/d/{slug}-{time}-{rand6}.{ext}`, `related_type = 'metadata'`, `upload_source = 'temp-upload'`).
   Kegagalan satu file dicatat dan dilewati (respons tetap 201), persis soul. `INVALID_INPUT` 400 tidak bisa terjadi
   (validasi `required` lebih dulu), jadi tidak diport.
10. **`GET /api/temp-upload/shortlink/{code}` dengan `file_ids` kosong** (soul: `data` hanya `{expires_at: null}`)
    tidak direproduksi: pembuatan mewajibkan minimal satu id, jadi respons selalu berbentuk lengkap dengan `files: []`.
11. Helper TS `resources/js/routes/files` (`share` → `/files/{code}`) ditambahkan; helper `routes/temp-upload` dan
    `routes/api/temp-upload` sudah cocok dengan route Rust.

## Drawings / Excalidraw — Fase 6 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.10 / inventaris §8: halaman `/excalidraw`, `/excalidraw/new`, `/excalidraw/{drawing}` (auth) dan
`/excalidraw/s/{drawing}` (publik) sebagai **view MiniJinja** (`resources/views/excalidraw/*.html`, bukan Inertia) yang
me-mount pulau React `resources/js/excalidraw.ts`; API JSON `/api/drawings` (`GET`, `POST`, `GET|PUT|DELETE /{drawing}`,
`PATCH /{drawing}/toggle-public`) di grup **web** (sesi + CSRF). Kode: `src/actions/drawings/`, `DrawingPolicy` di
`src/models/drawing.rs`, handler `api_drawings`, `api_drawing_public_toggles`, `drawings`, `drawing_shares`, rule
`PhpArray` di `src/rules.rs`. Test: `tests/drawing_api.rs` (kontrak + kepemilikan + CSRF + kompatibilitas JSON PHP),
`tests/drawing_web.rs` (halaman + escaping), `tests/theme_bootstrap.rs` (padanan `ThemeBootstrapTest`).

Temuan framework:
- **Route web `/api/drawings*` tidak bentrok dengan grup api.** Grup api (prefix `/api`) punya `fallback` 404, tetapi
  fallback hanya dipakai kalau tidak ada route lain yang cocok; route spesifik dari `web.rs` tetap menang dan berjalan
  dengan middleware web (sesi, `PreventRequestForgery`, Inertia). Bearer token tidak dikenali di sini (guard sesi),
  jadi `401 {"message":"Unauthenticated."}` untuk JSON, redirect `/login` untuk browser — sama dengan `auth` soul.
- **`X-XSRF-TOKEN` didukung bawaan** (`session/forgery.rs`): nilainya cookie `XSRF-TOKEN` terenkripsi apa adanya,
  persis yang dikirim `resources/js/excalidraw/api.ts`. Permintaan dengan `Sec-Fetch-Site: same-origin` lolos tanpa
  token; `cross-site` tanpa token → 419 (dites).
- **`tojson` MiniJinja meng-escape `<`, `>`, `&` dan `'` sebagai `<…'`, tetapi tidak `"`.** Karena itu
  atribut `data-drawing`/`data-drawings` tetap memakai kutip tunggal (sesuai peringatan `docs/templates.md`). Hasilnya
  JSON valid tanpa entitas HTML, jadi `JSON.parse(dataset.drawing)` di pulau React tidak berubah. Dites dengan judul dan
  teks elemen berisi `"><script>alert('x')</script>&`.
- **`Access::deny("Forbidden")` dari `#[policy]`** menghasilkan `403 {"message":"Forbidden"}` untuk klien JSON, dan
  halaman 403 untuk browser (editor milik orang lain), jadi tidak perlu respons manual di handler.
- **`#[validate(authorize(DrawingPolicy::update, route("drawing")))]`** menjalankan cek kepemilikan sebelum aturan
  validasi, sehingga PUT dari bukan pemilik dengan body tidak valid tetap 403 (urutan soul), bukan 422.
- **Tidak ada rule `array` untuk field `serde_json::Value`.** Rule kustom `PhpArray` menerima objek atau list JSON dan
  menolak skalar dengan pesan Laravel `The :attribute field must be an array.`. `InputValue` diekspor dari
  `laravel::validation`, bukan `laravel::http`.
- **Body JSON default dibatasi 2 MB** (`LimitBody`). Scene Excalidraw + thumbnail PNG base64 bisa melewatinya, jadi
  `POST`/`PUT /api/drawings` memakai `LimitBody::megabytes(16)`.
- **Kolom `data` (`Option<serde_json::Value>`) ditulis sebagai teks JSON** dan teks JSON buatan PHP (termasuk escape
  `é` dan `"appState":[]`) terbaca apa adanya (dites lewat insert mentah + baca ulang `value("data")`).
- **Test HTML view memakai `public/hot` kalau ada** (dev server di container `soul-rust-app-1`), jadi test tidak
  mengasersi URL aset. Verifikasi produksi dilakukan manual: setelah `npm run build`, manifest punya entry
  `resources/js/excalidraw.ts` (`isEntry`, 3 CSS), dan server dengan `APP_BASE_PATH` tanpa `hot` merender
  `<script type="module" src="/build/assets/excalidraw-….js">` + `<link rel="stylesheet">`/`modulepreload` dari manifest;
  `vite_react_refresh()` tidak mengeluarkan apa pun di mode build.
- Suite penuh dijalankan di fase ini tanpa `database is locked`.

> **Diubah setelah Fase 8 (2026-12-04, permintaan Fariz):** `/excalidraw`, `/excalidraw/new` dan `/excalidraw/{drawing}`
> sekarang halaman **Inertia** (`drawings/index`, `drawings/edit`), bukan view MiniJinja, supaya dock dan Ctrl+K bisa
> dipakai dari Excalidraw. Daftar ditulis ulang di Vue (`FluidAppLayout`, komponen ds, hapus lewat `useConfirm` + API
> JSON). Editor tetap komponen React (`ExcalidrawEditor.tsx`) yang di-mount oleh `pages/drawings/edit.vue` lewat
> `excalidraw/mountEditor.tsx` (di-import dinamis, jadi React + Excalidraw hanya dimuat di halaman itu). Dock tampil
> mulai `lg`; di layar kecil toolbar bawah Excalidraw butuh tempat, jadi navigasi lewat tombol "Drawings" dan tombol
> cari (palette) di topbar. Tema mengikuti `useTheme` (tombol tema editor memanggil `toggle`, dan Excalidraw
> mengamati class `dark` di `<html>`). Item "Toggle theme" di menu Excalidraw dihapus agar tidak ada dua sumber tema.
> Drawing baru memakai `router.replace` (bukan `history.replaceState`), sehingga back/forward dan reload kembali ke
> drawing itu. Saat editor di-unmount (pindah halaman), simpanan yang masih menunggu debounce langsung dikirim.
> Ctrl+K kini ditangkap di fase capture dan dihentikan, sehingga tool link Excalidraw (juga Ctrl+K) tidak ikut
> terpicu. Halaman share publik `/excalidraw/s/{drawing}` tetap view MiniJinja + entry `resources/js/excalidraw.ts`.
> `DrawingList.tsx`, `theme.ts` dan view `index.html`/`editor.html` dihapus. Bagian di atas tentang view dan `tojson`
> kini hanya berlaku untuk halaman share.

### Keputusan & alasan

1. **Template Fase 1 dipakai apa adanya** (`layout.html` + `partials/theme.html` yang sama dengan root view Inertia),
   sehingga bootstrap tema sebelum first paint identik dengan `app.html`. `title` tidak pernah dikirim handler, jadi
   judul tetap `Excalidraw - {APP_NAME}` seperti Blade soul.
2. **Kepemilikan lewat `DrawingPolicy` (view/update/delete)** dengan pesan `Forbidden`, bukan `if` manual per handler.
   Biaya kalau salah: klien yang mengirim API tanpa `Accept: application/json` mendapat halaman HTML 403, bukan JSON
   (soul selalu JSON). Pulau React selalu mengirim `Accept: application/json`, jadi tidak berdampak.
3. **`PUT` dengan `title` atau `is_public` bernilai `null`/kosong mempertahankan nilai lama** (kolom `NOT NULL`; soul
   gagal 500). `data`/`thumbnail` `null` tetap mengosongkan, field yang tidak dikirim tidak diubah (`Sometimes`).
   Sejalan dengan ruling Fase 4 (deskripsi kosong dipertahankan).
4. **Respons `POST` berisi semua kolom** (termasuk `is_public: false`), superset dari PHP yang hanya mengirim atribut
   yang di-set — sama dengan ruling Fase 2.
5. **`is_public` di `POST` diabaikan** (soul tidak memvalidasi/menyimpannya); hanya `PUT` dan `toggle-public` yang
   mengubahnya.
6. **Daftar diurutkan `updated_at desc, id desc`** (tie-breaker, seperti fase lain) dan hanya memilih enam kolom soul
   (`id, title, thumbnail, is_public, updated_at, created_at`) lewat `db::table(..).select(..)` supaya scene besar tidak
   ikut dimuat. Halaman `/excalidraw` dan `GET /api/drawings` memakai fungsi yang sama.
7. **Batas body 16 MB untuk simpan drawing.** soul (Octane) menerima sampai 150 MB, tetapi body JSON di sini diparse di
   memori (beberapa kali ukuran body). 16 MB cukup untuk scene besar tanpa gambar tertanam (pulau React tidak menyimpan
   `files`). Biaya kalau salah: drawing yang sangat besar gagal disimpan dengan 413 dan UI menampilkan status error;
   naikkan `DRAWING_MEGABYTES` di `src/routes/web.rs`.
8. **Empty object tetap `{}`.** PHP men-decode `{}` menjadi array kosong lalu menyimpannya sebagai `[]`
   (`"appState":[]`); Rust menyimpan JSON apa adanya. Data lama berbentuk `[]` tetap terbaca dan pulau React sudah
   menanganinya di soul.
9. **Trim + empty-string-to-null global ikut berlaku ke string bersarang di `data`** (dicek: `"  padded  "` →
   `"padded"`, `""` → `null`), sama dengan
   `TrimStrings`/`ConvertEmptyStringsToNull` soul, jadi isi scene yang tersimpan setara.
10. **Helper TS:** `resources/js/routes/excalidraw` (`index`, `new`, `edit`, `share`) sudah cocok dengan route Rust;
    pulau React memakai path literal (`/api/drawings…`, `/excalidraw/…`) yang juga cocok, jadi tidak ada helper
    `routes/api/drawings` baru (tidak akan dipakai).

## API keys, Settings, Spotify, Search, Dashboard, Summarizer, Home — Fase 7 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.3, §4.11, §4.12, §4.13 no. 5, §4.14, §4.16, §4.17 / inventaris §1 ("API keys"), §9, §10, §11, §12,
§14, §15. Kode:
- **API keys:** `src/actions/api_keys/`, handler `api_keys` (`/api-keys`, `POST /api-keys`, `DELETE /api-keys/{id}`).
- **Settings:** handler `profile` (`/settings/profile` GET/PATCH/DELETE), `passwords` (`/settings/password`,
  `Throttle::per_minute(6)`), `route.redirect("/settings", ..)`, `route.inertia("/settings/appearance", ..)`;
  `PRODUCTION_PASSWORD_RULE` di `src/app.rs`.
- **Spotify:** `src/actions/spotify/`, section `config::services::Spotify`, handler `spotify` (admin),
  `spotify_authorizations` (`POST /spotify/generate`), `spotify_callbacks` (`GET /spotify/callback`, publik),
  `api_spotify_tokens` (`GET /api/spotify/token`, publik).
- **Search:** `src/actions/search/`, handler `search` (`GET /search`), `src/support/html.rs` (`strip_tags`,
  `decode_entities`, dipindah dari summarizer).
- **Dashboard:** `src/actions/dashboard/` + `finance::summary()`.
- **Summarizer:** `src/actions/summarizer/runs.rs`, job `SummarizeUrlJob` (`summarizer.summarize-url`, antrean
  `summarize`), handler `summarizer` (`/summarizer?run=`), `summarizer_runs` (`POST /summarizer/summarize`,
  `GET /summarizer/runs/{id}`); `resources/js/pages/summarizer/index.vue` mem-polling.
- **Lain-lain:** command contoh `inspire` + jadwalnya dihapus; helper TS `buildUrl` membangun `/?q=..` (bukan `?q=..`)
  untuk route `/` dengan query (`resources/js/wayfinder/index.test.ts`).

Test: `tests/api_key_web.rs`, `tests/settings_profile.rs` + `tests/settings_password.rs` (padanan `ProfileUpdateTest`,
`PasswordUpdateTest`), `tests/spotify.rs` (kontrak `/api/spotify/token` + callback), `tests/palette_search.rs`
(`PaletteSearchTest`), `tests/dashboard.rs` (`DashboardTest`), `tests/summarizer_web.rs`. `ExampleTest` (home) sudah
ada di `tests/web_auth.rs` sejak Fase 1. soul tidak punya test Pest untuk API key, Spotify maupun controller summarizer.

Temuan framework:
- **`with_services` hanya memberi `&mut Registrar`, tapi `app.config()` tersedia di sana**, jadi `PasswordRule` bisa
  dipasang bersyarat `config.app.env.is_production()`.
- **Test tidak bisa berjalan dengan `APP_ENV=production`:** `refresh_database` menolak (`drops tables, so it only runs
  when APP_ENV is testing`). Aturan password produksi dites dengan memasang `PRODUCTION_PASSWORD_RULE` lewat
  `with_services` di app test.
- **`PasswordRule` 0.2.0 tidak punya `uncompromised()`** (cek kebocoran HIBP). Ditandai `LARAVEL-RUST-UPGRADE` di
  `src/app.rs` + baris register spec. Aturan lain (`min(12)`, `letters`, `mixed_case`, `numbers`, `symbols`) ada.
- **`auth.update_password` me-logout sesi lain** (fingerprint hash password di sesi/remember cookie). soul tidak
  melakukannya; ini perilaku bawaan framework yang lebih aman, jadi dipakai apa adanya.
- **`db::raw!` menolak `escape '\'`** ("unclosed SQL quote or comment"): parser SQL macro menganggap backslash di dalam
  kutip sebagai escape. Workaround: `escape char(92)` (SQLite menerima ekspresi). Untuk filter, `contains(..)`
  bawaan sudah meng-escape `% _ \`.
- **`Query<T>` itu lenient:** field yang gagal validasi dibuang diam-diam, jadi `max:200` pada `q` (soul 422) dicek
  manual dengan `invalid!` di handler.
- **`#[serde(skip_serializing)]` pada struct yang juga dibaca dari cache butuh `default`**, kalau tidak deserialisasi
  gagal 500 ("missing field").
- **`inertia::location(url)`** menghasilkan 409 + `X-Inertia-Location` untuk request Inertia, sama dengan respons
  manual soul di `SpotifyController::generate`.
- **`route.redirect(..)` terdaftar sebagai `ANY`** di `route:list`; cukup untuk `/settings` → `/settings/profile`.
- **Test API:** `assert_json_count(n)` hanya untuk root; path memakai `assert_json_count_at(path, n)`. Validasi JSON
  memakai `assert_invalid(&[..])`.
- Suite penuh dijalankan beberapa kali di fase ini tanpa `database is locked`.

### Keputusan & alasan

1. **API key: id bukan angka atau milik user lain → 404** (`findOrFail` soul). Revoke key yang sudah dicabut mengisi
   ulang `revoked_at` (soul sama). Daftar diurutkan `created_at desc, id desc`. `last_used_at` = `for_humans()`
   ("3 hours ago"), `created_at` = `d M Y`, `revoked_at` = timestamp RFC 3339 (halaman memformat sendiri).
2. **Email profil di-lowercase saat disimpan.** Login web/API me-lowercase input lalu mencocokkan persis; email
   bercampur huruf besar akan mengunci Fariz dari akunnya. Biaya kalau salah: email tersimpan berbeda kapitalisasi
   dari yang diketik (tidak berpengaruh ke pengiriman email).
3. **Ganti password memakai `auth.update_password`** (sesi lain ikut logout, sesi aktif tetap login), lalu
   `Redirect::back()` seperti soul. Throttle 6/menit per user (bucket `password-update`), 429 setelahnya.
4. **Aturan password di luar produksi = bawaan framework (min 8)**, padanan "tidak ada default rule" soul + `string`.
   Produksi: min 12, huruf besar-kecil, huruf, angka, simbol; `uncompromised` tidak ada (lihat temuan).
5. **Hapus akun:** `auth.logout()` (invalidate sesi + token CSRF baru) lalu hapus baris user; FK `ON DELETE CASCADE`
   ikut menghapus API key dan drawing bila foreign key SQLite aktif. Token Sanctum milik user tidak dihapus (soul juga
   tidak); guard menolak token yang user-nya hilang.
6. **Cookie `appearance` dibuang.** Tidak ada template atau kode frontend yang membacanya (tema dari
   `localStorage.theme`). `sidebarOpen` tetap dari cookie `sidebar_state` apa adanya (Fase 1).
7. **Spotify `/spotify` dan `POST /spotify/generate` memakai middleware `is_admin`** (403 "Admin access required."),
   bukan cek inline soul (pesan 403 berbeda, generate non-admin soul kembali dengan error `scopes`). Hanya Fariz yang
   memakainya.
8. **D8 `state`:** `str::random(40)` disimpan di sesi (`spotify_oauth_state`), di-`pull` di callback (sekali pakai).
   Urutan cek callback: `?error` → state cocok → `code` ada → tukar token. State tidak ada/tidak cocok → flash
   `error` "Invalid OAuth state" tanpa memanggil Spotify.
9. **`expires_at` disimpan format `toIso8601String` (`…+00:00`)** baik di callback maupun refresh (soul menulis format
   Carbon `.000000Z` di callback). Pembacaan memakai `parse_php_date`, jadi baris PHP lama (dua format) terbaca dan
   rollback ke soul tetap bisa membaca (Carbon mem-parse keduanya). `/api/spotify/token` tanpa refresh mengembalikan
   nilai tersimpan apa adanya; setelah refresh mengembalikan `expires_at` baru (D8).
10. **Refresh memakai `refresh_token` baru kalau Spotify mengirimnya**, kalau tidak yang lama (soul selalu yang lama).
    Spotify bisa merotasi refresh token; menyimpan yang lama akan memutus koneksi. Biaya kalau salah: nihil.
11. **`token_type` di respons diambil dari token terkini** (setelah refresh), fallback `Bearer` kalau null/hilang.
    Baris kosong (dummy) tetap dibuat oleh halaman admin maupun `GET /api/spotify/token`, seperti soul.
12. **Kegagalan koneksi ke Spotify diperlakukan sama dengan respons gagal** (flash "Failed to exchange code for token"
    / 500 `REFRESH_FAILED`), di soul exception HTTP menjadi 500 halaman error.
13. **Search:** urutan notes `case name like … then 0`, lalu `updated_at desc, id desc`; tags `notes_count desc, id`
    (notes_count hanya note hidup); transaksi `transaction_date desc, id desc`. Excerpt: `</p>` dan `<br>` → spasi,
    `strip_tags`, decode entitas, whitespace ASCII diringkas (seperti `\s` PCRE tanpa flag `u`), potong 220 karakter
    (`chars`, bukan `mb_strwidth`) + `...`. `updated` = `for_humans()`.
14. **Fitur palette lain yang memanggil backend sudah ada:** "Record an expense of …" → `POST /finance` (Fase 4),
    "Write a note called …" → `POST /notes` (Fase 3), "Search the ledger" → `/finance?search=..&all=1`.
15. **Dashboard:** bulan = bulan kalender UTC (ruling Fase 4) lewat `transaction_date.date()` dalam
    `[tanggal 1, tanggal 1 bulan berikut)`; chart = 7 query count per tanggal UTC `created_at` (note hidup);
    `*_change` dibulatkan half-away-from-zero seperti `round()` PHP dan dikirim sebagai integer (PHP `50.0`).
    `recentNotes` urut `updated_at desc, id desc` dengan tag `{id, name, color}` (tanpa `pivot`; Vue tidak memakainya);
    `recentTransactions` `transaction_date desc, created_at desc, id desc`. `storage` menghitung semua baris `files`
    (model `File` soul tanpa soft delete). `apiKeys` lintas user.
16. **Summarizer run:** `POST /summarizer/summarize` (validasi `required|url|max:2048`) membuat run (id
    `str::random(32)`), menyimpan `{status:"pending", summary, content_length, url, error}` di cache 1 jam, dispatch
    `SummarizeUrlJob`, lalu **redirect ke `/summarizer?run={id}`** (cocok dengan `form.post` Inertia; reload halaman
    tetap mengikuti run). `GET /summarizer?run=` mengirim prop `run` (atau `null`). Halaman mem-polling
    `GET /summarizer/runs/{id}` tiap 3 detik, berhenti di `done`/`failed`, 404 = kedaluwarsa, menyerah setelah 35 menit
    (job timeout 30 menit; kemungkinan worker mati). Hanya user login (soul: `auth`, bukan admin).
17. **`SummarizeUrlJob` `tries = 1`:** ringkasan gagal adalah jawaban run (pesan `SummarizeError` soul), bukan alasan
    retry; halaman sedang menunggu. `failed()` (timeout/worker menyerah) menulis "Failed to generate summary". Antrean
    `summarize` yang sama dengan `SummarizeLinkJob` (dikerjakan service `summarizer`).
18. **Home:** `GET /` tetap `Index` tanpa props (Fase 1); `/up` sudah ada dari `.health("/up")`; `/test` tidak pernah
    diport. Shared props sudah lengkap sejak Fase 1 (`name`, `auth.user`, `sidebarOpen`, `flash{result, success,
    error, newKey, summary}`, `errors`); `flash.summary` tidak lagi dipakai halaman summarizer tapi dibiarkan.
19. **Cek link:** semua helper `defineRoute` di `resources/js` dan path literal di halaman/pulau React dicocokkan
    dengan `route:list`; yang belum ada hanya `/backups*` (Fase 8).

## Backup, scheduler & command final — Fase 8 (2026-12-04, `laravel-rust` 0.2.0)

Port spec §4.15, §4.19 / inventaris §13, §18 (D9). Kode:
- **Backup:** `src/actions/backups/` (`mod.rs` daftar/buat/hapus/pangkas/auto, `settings.rs`, `restore.rs`), section
  `config::backups::Backups` (`BACKUP_DISK`, `BACKUP_NAME`, `BACKUP_TIMEZONE`), disk `backup` di
  `src/config/filesystems.rs`, handler `backups` (`/backups` GET/POST, `DELETE /backups/{backup}`), `backup_lists`
  (`GET /backups/list`), `backup_downloads`, `backup_restores`, `backup_settings` — semua di grup admin.
- **Command:** `db:list` (`src/console/list_backups.rs`), `db:restore` (`src/console/restore_database.rs`).
- **Jadwal** (`src/console/mod.rs`): `notes:summarize-pending` tiap 15 menit, `temp-upload:cleanup` tiap jam,
  `auto-backup` (callback `backups::run_auto_backup`) tiap menit, `queue:flush --hours=168` harian (padanan prune
  `failed_jobs` 7 hari soul, inventaris §18). Semua `without_overlapping`, `use_cache("database")`.
- Daftar command app akhir: `db:restore`, `db:list`, `notes:summarize-pending`, `temp-upload:cleanup`, `user:create`,
  `soul:adopt-database`.

Test: `tests/backup_web.rs` (akses admin, props halaman, daftar + format lama, unduh, hapus, pengaturan + validasi),
`tests/backup_restore.rs` (buat snapshot, restore lewat web dan `db:restore`, backup rusak, bukan DB soul, auto backup +
pangkas, nonaktif di `local`), `tests/backup_disk.rs` (fallback `AWS_BACKUP_*` → `AWS_*`), `tests/schedule.rs`
(jadwal terdaftar lewat `schedule:list --json`, kapan auto backup jatuh tempo). `RestoreDatabaseTest` dan
`SqliteTransformTest` soul menguji impor dump SQL/konversi MySQL yang tidak ada lagi; idenya (restore menimpa DB hidup,
DB tidak berubah saat restore gagal, tabel runtime dipertahankan) diport ke `tests/backup_restore.rs`.

Temuan framework:
- **`VACUUM INTO` dan `ATTACH` tidak bisa dites di transaksi test.** `refresh_database` membungkus tiap test dalam
  transaksi pada satu koneksi yang dipin; `VACUUM` menolak jalan di dalam transaksi ("cannot VACUUM from within a
  transaction"), dan `Connection::acquire()` sengaja gagal selama transaksi terbuka. Solusinya
  `app::testing::configure_on_database(url)` (app test tanpa `refresh_database`) + file SQLite sendiri per test, lalu
  `migrate --force` di awal test (`#[laravel::test(app = scratch_database)]`).
- **`db::default_connection_for::<Sqlite>()?.acquire()`** memberi `PoolConnection<Sqlite>` dari pool yang sama
  (pragma URL ikut berlaku); kueri `sqlx` di atasnya melewati listener kueri framework. Dipakai untuk `VACUUM INTO ?`
  dan `ATTACH DATABASE ? AS backup` (nama file bisa di-bind sebagai parameter).
- **`DETACH` gagal di dalam transaksi** ("database backup is locked") walaupun `ATTACH` boleh, jadi restore membuka
  transaksinya sendiri (`BEGIN IMMEDIATE` … `COMMIT`) di koneksi itu lalu `DETACH` setelahnya.
- **`storage::download(..)` / `Disk::download` sudah streaming** (juga `Range`/`HEAD`), baik disk lokal maupun S3:
  tidak perlu `streamDownload` manual seperti soul (yang membaca seluruh objek S3 ke memori).
- **`Disk::write_stream`** menerima stream `io::Result<Bytes>`; file lokal dibaca per 64 KiB dengan `try_stream!`,
  jadi upload backup tidak menahan file di RAM. Tidak ada helper publik "stream dari path" (`put_file_as` butuh
  `UploadedFile`).
- **`schedule:list --json`** memberi `expression`, `command`, `description` (nama), `on_one_server`; tidak ada kolom
  untuk `without_overlapping` (`has_mutex` = sedang terkunci), jadi test jadwal hanya bisa memeriksa ekspresi dan nama.
- **`schedule:work` memulai `schedule:run` pertama di awal menit berikutnya** dan menunggu proses anak saat dihentikan,
  sehingga restart di tengah menit tidak menjalankan menit itu dua kali.
- **Bool dari env kosong:** `AWS_BACKUP_USE_PATH_STYLE_ENDPOINT=` dibaca sebagai string lalu dicek `true`/`1`, supaya
  nilai kosong jatuh ke `AWS_USE_PATH_STYLE_ENDPOINT`.
- Crate baru: `flate2` (gzip, backend `miniz_oxide` yang sudah ada di lock) dan `tempfile` (sudah ada di lock).

### Keputusan & alasan

1. **Restore = salin isi tabel lewat `ATTACH` dalam satu transaksi**, bukan mengganti file DB. Backup diunduh (stream)
   ke file sementara, didekompres, lalu di satu koneksi: `ATTACH` → `PRAGMA backup.integrity_check` harus `ok` → tabel
   `users` dan `notes` wajib ada → `PRAGMA foreign_keys = OFF` → `BEGIN IMMEDIATE` → `DELETE` semua tabel app →
   `INSERT INTO main.t (kolom bersama) SELECT … FROM backup.t` → `COMMIT` → `foreign_keys = ON` → `DETACH`. Alasan:
   web, queue, summarizer dan scheduler tetap memegang file yang sama (mengganti file di bawah empat proses yang
   membuka WAL berisiko korup dan butuh restart semua service), kegagalan apa pun me-rollback sehingga DB hidup tidak
   berubah, dan restore bisa dari halaman web maupun command tanpa downtime. Hanya kolom yang ada di kedua skema yang
   disalin, jadi backup dari skema lama tetap bisa direstore selama kolom baru punya default; tabel yang hanya ada di DB
   hidup dibiarkan. Biaya kalau salah: restore DB besar menahan kunci tulis selama penyalinan (DB soul ±68 MB, detik).
2. **Tabel yang dilewati restore:** `migrations`, `sessions`, `cache`, `cache_locks`, `jobs`, `job_batches`,
   `job_batch_jobs`, `failed_jobs`, dan semua `php_*` (sisa tabel framework soul dari `soul:adopt-database`). Sesi
   admin yang me-restore tetap hidup; antrean yang sedang berjalan tidak hilang; skema tetap milik kode yang berjalan.
3. **Zona `schedule_time` = `BACKUP_TIMEZONE` (default `Asia/Jakarta`)**, bukan UTC seperti soul. Fariz mengisi jam
   dinding WIB; `server_time` di halaman ditampilkan di zona yang sama (`… WIB`). Biaya: pengaturan `00:00` warisan soul
   (yang di soul berarti 07:00 WIB) sekarang berjalan pukul 00:00 WIB — dicatat di `docs/deploy-vps.md` untuk dicek
   setelah cutover.
4. **Jatuh tempo = menit yang persis sama** (`weekly` = Minggu, `monthly` = tanggal 1, seperti `getCronExpression()`
   soul). Tugas `auto-backup` tiap menit dengan `without_overlapping` (backup lama tidak tumpang tindih) dan
   `on_one_runner` (kunci per menit di cache `database`, jadi dua proses scheduler atau restart dalam menit yang sama
   tidak membackup dua kali). Tidak ada backfill: kalau scheduler mati tepat di menit itu, backup hari itu terlewat
   (sama dengan cron soul). Nonaktif di `APP_ENV=local`.
5. **Pemangkasan:** setelah backup otomatis, simpan `max_backups` backup `auto-*.sqlite.gz` terbaru; backup manual dan
   zip spatie tidak pernah dipangkas. Nama file `{prefix}{BACKUP_NAME}-Y-m-d-H-i-s.sqlite.gz` memakai jam UTC (seperti
   nama zip spatie), dan tanggal di daftar diambil dari nama file (fallback `last_modified`).
6. **Pengaturan divalidasi** (D9): `enabled` boolean wajib, `schedule` `daily|weekly|monthly`, `schedule_time`
   `HH:MM` 00:00–23:59, `max_backups` 1–100 (batas input Vue). Disimpan dengan bentuk JSON soul
   `{enabled, schedule, schedule_time, max_backups}`; nilai tersimpan dibaca longgar per field (soul menyimpan apa pun
   yang dikirim).
7. **Daftar backup:** `{name, path, size, date, size_formatted, legacy}`; `date` RFC 3339 UTC (soul `Y-m-d H:i:s` yang
   oleh Vue dibaca sebagai jam lokal), `legacy: true` untuk zip spatie di folder yang sama → Vue menulis "old format"
   dan menyembunyikan tombol Restore; restore zip lewat route/command ditolak. Hanya nama yang muncul di daftar yang
   bisa diunduh/dihapus/direstore (nama rakitan seperti `../.env` → "Backup file not found.").
8. **Buat/restore sinkron di request** (seperti soul) dengan `Timeout::after(10 menit)`; DB soul kecil sehingga selesai
   jauh di bawah batas Cloudflare ±100 detik. Kalau DB tumbuh besar, pindahkan ke job.
9. **`db:restore {backup?} {--path=} {--force}`**: tanpa argumen menampilkan daftar, angka = nomor di `db:list`
   (1 = terbaru), `--path` file lokal `.sqlite.gz`/`.sqlite`. Tanpa `--force` command bertanya (default tidak), jadi
   `docker compose run` non-interaktif harus memakai `--force`. `--disk` dan `--skip-runtime-tables` soul dibuang (disk
   dari env, tabel runtime selalu dilewati).
10. **Disk `backup`:** `BACKUP_DISK=s3` → bucket `AWS_BACKUP_*` dengan fallback per field ke `AWS_*` (termasuk bucket,
    sesuai inventaris); selain itu disk lokal `BACKUP_ROOT` (default `storage/app/backup`, di dalam volume
    `soul-storage`). Folder `BACKUP_NAME`, fallback `APP_NAME` (tempat spatie menulis).
11. **`queue:flush --hours=168` harian** ditambahkan ke jadwal sebagai padanan prune `failed_jobs` 7 hari di soul
    (inventaris §18); spec §4.19 tidak menyebutnya, tapi tanpa itu `failed_jobs` tumbuh terus.
12. **`DATABASE_URL` produksi `mode=rw`** (bukan `rwc`) di `docker-compose.prod.yml`: volume yang salah pasang atau
    kosong membuat app gagal start, bukan diam-diam membuat DB kosong lalu menjalankan migration di atasnya.
    Instalasi baru membuat file sekali lewat `-e DATABASE_URL=...mode=rwc` pada `migrate` (`docs/deploy-vps.md`).
    Biaya: satu langkah ekstra di instalasi baru.
13. **Workflow Docker dipecah:** job `build` (pull request, `push: false`, hanya `contents: read`) dan job `push`
    (push ke `main`/tag, `packages: write`). PR dari fork atau branch tidak pernah memegang token yang bisa
    menerbitkan image. Biaya: tidak ada image untuk PR (tidak dibutuhkan).
14. **`stop_grace_period`:** `queue` 60 s (job finance pendek), `scheduler` 5 m (upload backup yang sedang jalan
    selesai dulu; `schedule:work` menunggu proses anak), `summarizer` tetap 65 m (Fase 3).

### Gladi cutover lokal (2026-12-04)

Dijalankan mengikuti `docs/deploy-vps.md` dengan stack produksi (`docker-compose.prod.yml`, image yang dibangun dari
`0c74b38`, `-p soul-rust-rehearsal`, port 8020, `APP_ENV=production`, `APP_KEY` soul, `BACKUP_DISK=local`). Salinan DB
soul dibuat dengan `sqlite3 -readonly … ".backup storage/prod-copy/rehearsal.sqlite"`. File asli hanya dibaca, dan
salinannya ada di `storage/prod-copy/` (gitignored).

| Langkah | Hasil |
|---|---|
| Build image | 4 m 19 s, 252 MB (≈ 60 MB terkompresi) |
| `sqlite3 .backup` lewat image + `integrity_check` | `ok`, 118 notes |
| `cp` ke volume (`--entrypoint cp`, mount `:ro`) | ok; file dimiliki `soul` |
| `soul:adopt-database --dry-run` lalu adopsi | 6 tabel → `php_*`, timestamp dinormalisasi, 0,42 s |
| `migrate --force` (2×) | 3 migration, lalu `No pending migrations` |
| `up -d` | `web` healthy, ketiga worker running |
| `/up`, `/api/health`, `/login` | 200 |
| `user:create --admin` (akun gladi), login web, semua halaman admin | 302 → dashboard; halaman 200 dalam 2–5 ms |
| Login API + `/api/me`, `/api/tags`, `/api/notes`, deleted, finance, links | 200 |
| Token format Sanctum yang disisipkan seperti PHP | `/api/me` 200 (token fariz.dev lama tetap berlaku) |
| `/s/{slug}` aktif / slug huruf besar / kedaluwarsa | 302 / 302 / 404; klik tercatat |
| Backup manual | DB 68 MB → 2,45 MB `.sqlite.gz` dalam ±0,7 s; unduhan `application/gzip`, `gzip -t` ok |
| Restore setelah DB diubah | 0,4 s; perubahan kembali, sesi admin tetap login, `integrity_check` ok, `foreign_key_check` kosong |
| Regenerate summarize (tanpa 9router) | 202 `pending` → `failed` + `summarize_error` setelah 3 percobaan |
| `schedule:list` | 4 jadwal |

Tidak diuji karena butuh kredensial asli: Spotify (otorisasi dan refresh token), upload S3 sungguhan, dan
summarize sampai `done` (9router). Ketiganya masuk smoke test di VPS.

**Diff JSON soul (PHP, `soul-app-1` :8000) vs soul-rust (:8020), hanya GET tamu.** Datanya sama karena soul-rust
memakai salinan DB soul. Skrip pembanding menormalisasi format tanggal dan membandingkan struktur serta nilai. Status
HTTP sama di semua path yang diuji: `/api/health`; `/api/notes` (halaman 2, `limit`/`sort_by`/`sort_order`, `search`,
`is_pinned`, `tag`); empat note publik; note privat (403); note ter-trash dan id bukan uuid (404); `/api/tags`,
`/api/me`, `/api/notes/deleted`, `/api/links`, `/api/finance/transactions` (401);
`/api/temp-upload/shortlink/{kode tidak ada}` (404); HTML `/`, `/login`, `/up`; share Excalidraw publik (200) dan
privat (404); `/files/{kode tidak ada}` (404). Perbedaan yang tersisa semuanya disengaja atau bergantung lingkungan:

- `files[].presigned_url`: `null` tanpa kredensial S3, dan signature berbeda dengan kredensial dummy (URL ditandatangani
  per waktu/kunci).
- `summarize_error` tambahan di `GET /api/notes/{note}` (Fase 3, D11).
- Body 404 `{"message":"Not Found"}`, bukan trace debug dan "No query results for model" milik soul dev
  (`APP_DEBUG=true` di sana; keputusan Fase 2).
- Tanggal `…Z` vs `….000000Z` (dinormalisasi; keputusan Fase 2).

Tidak ada bug yang ditemukan, jadi gladi tidak menghasilkan perbaikan kode. Endpoint terautentikasi tidak bisa
dibandingkan karena tidak ada token soul yang boleh dipakai.

**Jejak memori** (`docker stats --no-stream`, setelah gladi): `web` 58,9 MiB, `summarizer` 24,7 MiB, `queue`
17,5 MiB, `scheduler` 17,1 MiB, total ≈ 118 MiB. Bandingkan dengan soul dev ±445–590 MiB. Angka throughput dan
latensi ada di `docs/benchmarks/2026-12-04-soul-rust.md`.

Pelajaran gladi:
- **`sqlite3` tidak bisa membuka hasil `.backup` dari mount `:ro`** karena file membawa header WAL dan butuh `-shm`.
  `cp` dari mount `:ro` tidak masalah. Panduan deploy memakai mount biasa untuk `sqlite3` dan `:ro` hanya untuk `cp`.
- **`user:create` butuh TTY** (prompt password), jadi `docker compose run` tanpa `-T`.
- **`hey` mengikuti redirect secara default.** Benchmark `/s/{slug}` harus memakai `-disable-redirects`, kalau tidak
  yang terukur adalah situs tujuan (percobaan pertama sempat mengirim ±3000 request ke YouTube dan kena 429).

## Perbaikan review: HTML catatan & batas fetch summarizer (2026-12-04, `laravel-rust` 0.2.0)

- **`.stream()` HTTP client: `timeout` jadi batas tiap tunggu chunk, bukan seluruh body.** Di 0.2.0
  `PendingRequest::timeout` untuk request biasa membatasi seluruh respons, tapi setelah `.stream()` hanya membatasi jeda
  antar chunk, jadi server yang meneteskan byte pelan bisa menahan pembacaan tanpa batas. Workaround: pembacaan body
  dibungkus `tokio::time::timeout` dengan durasi yang sama.
- **`30.seconds()` adalah `jiff::Span`, bukan `std::time::Duration`.** `tokio::time::timeout` butuh `Duration`, jadi
  summarizer memakai `Duration::from_secs(..)`; `.timeout()` HTTP client menerima keduanya (`Into<ZonedDateTimeArithmetic>`).
- **Fake HTTP client mengirim body per baris saat `.stream()`** dan meneruskan header apa adanya (termasuk
  `Content-Length` palsu), jadi batas ukuran bisa diuji lewat `client::fake()` tanpa test unit terpisah.

### Keputusan & alasan

1. **`link_summarize` dirender sebagai teks** (`{{ }}` + `whitespace-pre-line`), bukan `v-html`. Isinya keluaran LLM atas
   halaman tak tepercaya setelah `clean_summary` (teks polos, baris baru, butir `- `); salinan DB produksi: 15 ringkasan,
   tidak satu pun berisi tag HTML. Dulu baris barunya justru hilang karena dirender sebagai HTML, sekarang tampil.
2. **`description` disanitasi DOMPurify** (`resources/js/lib/sanitize.ts`, konfigurasi bawaan + atribut `target`) sebelum
   `v-html`. Bawaan DOMPurify mempertahankan semua yang dihasilkan Tiptap StarterKit + Link (p, h1–h6, strong, em, s, u,
   code, pre, blockquote, ul/ol/li, a http/https, br, hr) dan membuang script, atribut `on*`, serta URL `javascript:`.
   Tanpa DOM (SSR) helper mengembalikan string kosong karena DOMPurify akan mengembalikan input mentah. `v-html` lain
   di `resources/js`: tidak ada (`innerHTML` hanya di setup/test).
3. **Batas `MAX_FETCH_BYTES` = 5 MiB untuk ketiga sumber** (9router web fetch, Jina, fetch langsung), dibaca lewat
   `.stream()`:
   - fetch langsung: tipe selain html/`text/plain` ditolak sebelum body dibaca (sama seperti dulu); `Content-Length`
     > batas ditolak tanpa membaca body (kemungkinan besar file, bukan artikel); body tanpa `Content-Length` (atau yang
     berbohong) **dipotong** di 5 MiB lalu tetap diringkas, karena awal halaman sudah cukup untuk ringkasan dan HTML
     terpotong tetap bisa di-parse;
   - Jina/9router: JSON terpotong tidak bisa di-parse, jadi balasan > batas dianggap sumber gagal dan summarizer lanjut
     ke sumber berikutnya.
   Dengan batas ini `chunk_content` (`Vec<char>`) paling banyak ±20 MB. Balasan chat completions 9router tetap di-buffer
   penuh: sumbernya layanan kita sendiri dan `max_tokens` 8192. Biaya kalau salah: halaman teks > 5 MiB hanya diringkas
   sebagian (belum pernah ada; ringkasan terbesar di produksi jauh di bawahnya).
4. **Rentang NAT64 `64:ff9b::/96` dan 6to4 `2002::/16` ditolak utuh** oleh fetch langsung (alamat IPv4 di dalamnya bisa
   privat); tidak ada situs publik yang wajar hanya bisa dicapai lewat alamat itu.

### Sengaja tidak diperbaiki (risiko diterima)

- **SSRF residual summarizer.** (a) DNS rebinding / TOCTOU: host di-resolve untuk dicek, lalu reqwest me-resolve ulang
  saat menyambung, jadi DNS yang berganti jawaban di antara keduanya bisa lolos; (b) URL diteruskan ke 9router web
  fetch dan Jina tanpa cek alamat (yang mengambil halaman layanan itu, bukan server kita, tapi 9router berjalan di
  jaringan kita). Risiko rendah: hanya Fariz (user login) yang bisa memasukkan URL. Perbaikan penuh butuh resolver
  kustom yang mengunci alamat hasil cek ke koneksi (`reqwest::ClientBuilder::resolve`/dns_resolver).
- **Relasi tag tidak memfilter `tags.deleted_at`.** Catatan bisa menampilkan tag yang sudah di-trash kalau pivotnya
  masih ada. Data produksi saat ini 0 pivot `taggable_relations` ke tag ter-trash (dan 0 tag ter-trash; dicek
  2026-12-04 di salinan DB), dan hapus tag di soul-rust melepas pivot, jadi tidak ada jalur baru yang membuatnya.
