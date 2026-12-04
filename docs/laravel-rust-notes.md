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
