# Desain Migrasi soul → Laravel for Rust (soul-rust)

- **Tanggal:** 2026-12-04
- **Status:** draft (semua pertanyaan terjawab), menunggu persetujuan akhir Fariz
- **Sumber:** `~/projects/fariz/soul` (Laravel 13 + Inertia/Vue, SQLite, Octane/Swoole), commit `f399394`
- **Target:** `~/projects/fariz/soul-rust`, repo `FarizInk/soul-rust` (Laravel for Rust `laravel-rust` 0.2.0, beta)
- **Docs framework:** bundel Markdown di crate `laravel-rust` (`docs/*.md`, sesuai versi di `Cargo.lock`). laravel.com/rust/docs memblokir fetch otomatis (403), jadi bacalah docs dari crate di `~/.cargo/registry/src/*/laravel-rust-*/docs/`.

> **Untuk agent yang meng-upgrade soul-rust di kemudian hari:** setiap fitur di bawah punya bagian
> **Keputusan & alasan**. Bagian itu menjelaskan *kenapa* sesuatu dibuat manual atau dibuang.
> Solusi sementara yang seharusnya diganti fitur framework saat Laravel Rust sudah stabil ditandai di kode dengan
> komentar `// LARAVEL-RUST-UPGRADE: <apa yang harus dicek>`. Cari dengan `grep -rn "LARAVEL-RUST-UPGRADE"`.
> Daftar lengkapnya ada di [Register LARAVEL-RUST-UPGRADE](#register-laravel-rust-upgrade).

---

## 1. Kenapa migrasi ini dilakukan

1. **Pengalaman pertama memakai Laravel for Rust.** soul adalah proyek pribadi. Yang login hanya Fariz sendiri, jadi aman untuk bereksperimen dengan framework yang masih beta.
2. **Performa untuk konsumen publik.** Pengunjung anonim mengakses API soul lewat fariz.dev (SPA Svelte 5 di GitHub Pages): notes publik, token Spotify, shortlink `/s/{slug}`, temp upload, dan drawing publik. Kalau trafik publik naik, server harus tetap tahan.
3. **Server kecil.** Spesifikasinya 2 vCPU dengan RAM ±1GB, dan sebagian RAM itu sudah dipakai OS. Benchmark soul sendiri (`soul/docs/benchmarks/2026-08-22-post-sqlite.md`) mencatat container app memakai **±980MB**, kebanyakan worker Octane yang menganggur. Target soul-rust adalah jejak memori jauh lebih kecil dengan throughput minimal setara.

### Ukuran sukses
- Semua fitur yang dipertahankan (lihat §4) berjalan setara dengan soul di depan pengguna dan klien API.
- fariz.dev tetap bisa login, logout dan memakai semua endpoint API tanpa perubahan di sisi klien. Bentuk JSON dan path dipertahankan.
- Data SQLite produksi yang ada terbaca tanpa konversi.
- Benchmark ulang dengan metodologi yang sama seperti `soul/docs/benchmarks/` menunjukkan memori dan latensi soul-rust. Hasilnya dicatat di `docs/benchmarks/`.
- `docs/laravel-rust-notes.md` berisi catatan pengalaman: apa yang enak, apa yang menyulitkan, dan bug framework yang ditemui.

### Non-goal
- Mendesain ulang UI. Halaman Vue dipindahkan apa adanya, kecuali penyesuaian Wayfinder → helper route.
- Mengubah kontrak API untuk fariz.dev.
- Merapikan skema database. Skema dipertahankan apa adanya (lihat §3.2).

### Anti-goal (gagal walau secara teknis jalan)
- fariz.dev rusak, user anonim kena 401, atau bentuk JSON berubah diam-diam.
- Celah keamanan baru di auth: token bocor dalam bentuk plaintext, login bisa di-brute-force, atau sesi yang bisa dibajak.
- Ketergantungan pada crate komunitas yang belum matang untuk urusan keamanan.
- Butuh compile di VPS (RAM tidak cukup).

---

## 2. Pendekatan

| | Pendekatan | Trade-off |
|---|---|---|
| **A (dipilih)** | Aplikasi Laravel Rust baru, **skema database sama persis**, fitur di-port satu per satu, diuji berdampingan dengan salinan DB, lalu cutover sekali jalan | Data tidak perlu dikonversi dan token lama tetap berlaku. Soul lama tetap jalan sampai semua fitur selesai di-port. |
| B | Strangler: PHP dan Rust jalan berdampingan, route dipindah bertahap lewat proxy | Dua aplikasi menulis ke satu file SQLite, auth/sesi ganda, proxy rumit. Berlebihan untuk aplikasi pribadi. |
| C | Skema baru yang dirapikan + skrip ETL | Kesempatan bersih-bersih, tapi beban ganda di atas framework beta dan risiko token/data rusak. |

**Keputusan & alasan:** Fariz memilih **A**. Aplikasi ini milik pribadi, jadi downtime singkat saat cutover bisa diterima. Mempertahankan skema mengurangi variabel saat belajar framework baru.

---

## 3. Arsitektur global

### 3.1 Stack

| Lapisan | soul (PHP) | soul-rust |
|---|---|---|
| Framework | Laravel 13 + Octane (Swoole) | `laravel-rust` 0.2.x (Axum + Tokio), Rust ≥ 1.99 |
| Database | SQLite (`database/database.sqlite`) | SQLite, feature `database-sqlite`, file yang sama |
| Frontend | Inertia v3 + Vue 3 + TS + Tailwind 4 + shadcn-vue/Reka UI; Excalidraw = pulau React | **Sama.** Inertia + Vue 3. Excalidraw tetap pulau React. |
| Route helper frontend | Wayfinder (generate TS) | Helper route TS yang ditulis manual (§3.5) |
| Auth web | Fortify (sesi) | Auth sesi bawaan Laravel Rust (`Auth::attempt`) |
| Auth API | Sanctum + API key `sk_live_` | `RequestGuard` sendiri (§4 Auth) |
| Queue | database | database (bawaan) |
| Scheduler | `schedule:run` loop di supervisord | `schedule:work` sebagai service compose |
| Storage | S3 (Flysystem), disk backup terpisah | Filesystem Laravel Rust, feature `s3` |
| Admin | Filament 5 | **Dibuang** |
| API docs | Scribe + Scalar | **Dibuang** |
| Backup | spatie/laravel-backup | Buatan sendiri, sederhana (§4 Backup) |
| SSR | config aktif, tapi produksi tidak menjalankan proses SSR | **Tidak ada SSR** |
| Test | Pest (198 test) | `cargo test` + `#[laravel::test]`, test di-port per fitur |

### 3.2 Database: skema dipertahankan apa adanya

- soul-rust membuka **file SQLite yang sama**. Isinya UUID teks untuk `notes`, `tags`, `files`, `drawings`, `transactions`, `metadata`, `short_links` dan `short_link_clicks`; id integer untuk `users`, `api_keys` dan `personal_access_tokens`; timestamp teks `YYYY-MM-DD HH:MM:SS` UTC; boolean `0/1`.
- **Migration Rust ditulis meniru skema akhir soul**, satu migration "baseline" per tabel. Gunanya agar DB baru (dev/test) punya skema yang identik. Untuk DB produksi yang sudah ada, baseline ditandai sudah berjalan di tabel migrations milik Laravel Rust, tanpa menjalankan DDL. Cara persisnya mengikuti `docs/migrations.md` dan ditentukan di plan.
- Tabel milik PHP yang tidak lagi dipakai dibiarkan ada dan tidak disentuh: `migrations` (versi PHP), `cache_locks`, `job_batches`, `password_reset_tokens`, `events` (tabel sisa tanpa migration), dan kolom `two_factor_*` di `users`. Isi `failed_jobs` (±9.000 baris) tidak dibawa ke logika baru. Format payload job PHP tidak kompatibel, jadi tabel `jobs`/`failed_jobs` milik Laravel Rust boleh berdiri sendiri. Kalau namanya bentrok, plan menentukan apakah tabel PHP di-rename atau dikosongkan saat cutover.
- **Format data produksi (dicek 2026-12-04 dari backup produksi):**
  - Semua `created_at` di semua tabel memakai format `YYYY-MM-DD HH:MM:SS` (19 karakter, tanpa `T`).
  - `metadata.spotify-token.expires_at` di dalam JSON memakai ISO dengan offset (`…T…+00:00`).
  - Id `notes` adalah UUID v4, sedangkan id `short_links` UUID v7. Jadi id campuran v4/v7 sudah terjadi sekarang.
  - Volume data kecil: 118 notes, 41 files, 33 klik shortlink, 32 token, 4 users.
- **Risiko yang harus dibuktikan dulu (spike pertama di plan):** apakah ORM Laravel Rust bisa membaca baris tulisan PHP, yaitu timestamp teks tanpa `T`/zona, UUID versi 4 dalam bentuk teks, boolean integer, dan kolom JSON teks (`metadata.data`, `files.metadata`, `drawings.data`). Kalau ada yang tidak terbaca, catat di `docs/laravel-rust-notes.md` dan putuskan adapter per kolom.

**Keputusan & alasan:** skema tetap supaya cutover hanya berarti "arahkan ke file yang sama" (pendekatan A). UUID lama berupa v4, sedangkan `Uuid` Laravel Rust membuat v7 untuk baris baru. Keduanya valid sebagai teks, jadi id campuran v4/v7 bisa diterima.

### 3.3 Soft delete

`notes`, `tags`, `transactions` dan `files` memakai `deleted_at`. Laravel Rust 0.2 punya kolom `soft_deletes()` di schema builder, tapi **tidak punya** scope model seperti `withTrashed()`, `onlyTrashed()` atau `restore()` (setidaknya tidak terdokumentasi).

**Keputusan & alasan:** Fariz setuju soft delete ditulis manual: filter `deleted_at IS NULL` sebagai default, query terpisah untuk "trash", restore mengosongkan `deleted_at`, dan force delete menghapus baris. Logikanya dipusatkan di satu tempat per model (misalnya trait/helper `SoftDeletes` buatan sendiri), bukan disebar di tiap query. Setiap tempat itu diberi `// LARAVEL-RUST-UPGRADE: ganti dengan soft delete bawaan (withTrashed/onlyTrashed/restore) bila sudah ada di laravel-rust`.

### 3.4 Frontend

- Skeleton `laravel new --rust` memakai React. Ganti ke **Vue 3**: `@inertiajs/vue3`, `@vitejs/plugin-vue`, dan entry `resources/js/app.ts`. Semua halaman, komponen, layout, composable dan CSS dari `soul/resources/js` dan `resources/css` dipindahkan.
- Excalidraw tetap **pulau React**: entry Vite terpisah `resources/js/excalidraw.ts` + `resources/js/excalidraw/*.tsx`, sama seperti di soul. JSX di-pin ke runtime React, dan `react`/`react-dom` di-dedupe. Root view memakai `vite()` untuk kedua entry, ditambah `vite_react_refresh()` untuk HMR React di dev.
- Konfigurasi `build.rollupOptions` dari soul ikut dibawa, yaitu penggabungan chunk lucide/Reka. Konfigurasi itu ada karena header modulepreload pernah membengkak sampai nginx mengembalikan 502.
- Kalau skeleton memakai Vite Plus, pertahankan Vite Plus selama ia mendukung `@vitejs/plugin-vue`. Kalau tidak, catat di notes dan pakai Vite biasa.

**Keputusan & alasan:** Fariz ingin frontend tetap Vue, kecuali Excalidraw yang memang komponen React. Docs Inertia Laravel Rust menyatakan Vue didukung, dan helper `vite()` menerima banyak entry.

### 3.5 Wayfinder → helper route manual

36 file Vue meng-import dari `@/routes`, `@/actions` atau `@/wayfinder` (hasil generate Wayfinder). Laravel Rust tidak punya padanan Wayfinder.

**Keputusan & alasan:** Fariz setuju menggantinya dengan helper route TS yang ditulis manual di `resources/js/routes/` dengan nama ekspor yang sama sejauh wajar. Tujuannya agar perubahan di file `.vue` minimal: cukup `url`/`method`, plus `form` variant untuk yang memakainya. `// LARAVEL-RUST-UPGRADE: cek apakah laravel-rust sudah punya generator route TS (padanan Wayfinder); kalau ada, ganti helper manual ini`. Sumber kebenaran tetap route Rust, dan test kontrak (§5) menjaga keduanya tetap sinkron.

### 3.6 Docker Compose (dev & produksi)

Docs Laravel Rust **tidak punya panduan Docker**. Docs hanya meminta binary dijalankan di bawah process manager. Semua berkas Docker ditulis sendiri.

- **Produksi:** `Dockerfile` multi-stage dibangun di **GitHub Actions** lalu di-push ke GHCR, meneruskan alur `soul/.github/workflows/docker-image.yml`.
  1. Node: `npm ci && npm run build`.
  2. Rust: `cargo build --release`, dengan cache dependensi.
  3. Runtime: `debian:*-slim` berisi binary, `public/` (termasuk `build/`) dan `resources/views/`.
  
  `docker-compose.prod.yml` menjalankan 3 service dari image yang sama: `web` (binary tanpa argumen), `queue` (`queue:work`) dan `scheduler` (`schedule:work`). Volume bersama menyimpan SQLite (`storage/app/database.sqlite` atau path setara) dan `storage/`. Health check memakai endpoint health bawaan framework (`docs/deployment.md#health-checks`). SQLite memakai `journal_mode=wal` dan `busy_timeout` karena tiga proses berbagi satu file.
- **Development:** `docker-compose.yml` dengan satu service `app` dari `Dockerfile.dev` berisi toolchain Rust, Node LTS dan Laravel CLI baru. Service ini menjalankan `laravel dev` (server, queue worker dan Vite dengan HMR). Source di-mount dari host. `target/` dan registry Cargo disimpan di named volume. Port app dan Vite diekspos, dengan Vite di host `0.0.0.0` dan HMR ke `localhost`.
- **Tidak pernah compile di VPS.** Compile Rust butuh beberapa GB RAM.

**Keputusan & alasan:** Fariz memakai Docker Compose untuk dev dan produksi di soul, dan ingin itu dipertahankan. Tiga service dari satu image mengikuti model proses resmi (server, `queue:work`, `schedule:run`/`schedule:work` sebagai proses terpisah).

---

## 4. Fitur

Detail perilaku (validasi verbatim, bentuk JSON, aturan query, edge case) ada di
**[`2026-12-04-soul-behavior-inventory.md`](2026-12-04-soul-behavior-inventory.md)**, disebut "Inventaris §N".
Inventaris itu adalah spesifikasi perilaku yang harus direproduksi. Bagian di bawah hanya mencatat hal yang
**berubah atau diputuskan**, beserta alasannya.

### 4.0 Aturan umum untuk semua fitur

- **Kontrak publik tidak berubah:** path, method, nama field JSON, wrapper (`{success, data}` atau paginator mentah Laravel), dan status code. Ini berlaku untuk semua `/api/*`, `/s/{slug}`, `/files/{code}` dan `/excalidraw/s/{id}`. Validation error JSON Laravel Rust (`{message, errors:{field:[...]}}`) dan paginator JSON-nya sudah sama dengan Laravel PHP (`docs/validation.md`, `docs/pagination.md`).
- **Rendering error JSON:** di soul, error dikembalikan sebagai JSON hanya kalau request mengirim `Accept: application/json` (Inventaris §0). Perilaku ini dipertahankan.
- **Single-tenant:** notes, tags, transactions, files dan shortlinks tidak punya `user_id`. Siapa pun yang login boleh mengelola semuanya. Hanya drawings dan API keys yang milik user tertentu (Inventaris §0). Ini dipertahankan.
- **Pola Actions:** soul memakai handler tipis yang memanggil `Actions/*`. Di Rust, logika bisnis ditaruh di modul `src/actions/<domain>/` (atau `services`), dan handler di `src/http/handlers/` tetap tipis. Ini usulan Claude supaya mudah dipetakan 1:1 dengan kode PHP.
- **Penyimpangan dari soul** (bug yang diperbaiki, fitur yang dibuang) dicatat di §4.20. Selain yang tercatat di sana, perilaku harus sama.

### 4.1 Auth web (login sesi)

- **Dipertahankan:** `GET/POST /login` (halaman Inertia `auth/Login`), `POST /logout`, remember-me, redirect ke `/dashboard`, dan throttle 5/menit dengan key `lower(email)|ip` (Inventaris §1). Login memakai `Auth::attempt` bawaan beserta throttle bawaan (`docs/authentication.md#throttling-login-attempts`).
- **Dibuang:** 2FA (halaman `settings/TwoFactor`, `/two-factor-challenge`, `/user/two-factor-*`), verifikasi email (`/email/verify*`), registrasi dan reset password (keduanya memang sudah nonaktif di soul), `/user/confirm-password`, dan `/sanctum/csrf-cookie`. Kolom `two_factor_*` dan `email_verified_at` dibiarkan di DB tanpa dipakai.
- **Hash password:** bcrypt cost 12. Hash `$2y$12$` dari PHP terbaca langsung oleh `hash::check`, karena `$2y$` dan `$2b$` identik secara algoritma. Rehash otomatis terjadi saat login kalau `BCRYPT_ROUNDS` dinaikkan. Kualitas hash tidak turun.
- **Aturan password produksi** (min 12, huruf besar-kecil, angka, simbol, uncompromised) hanya relevan untuk ganti password. Port dengan aturan `Password` bawaan sejauh tersedia. Yang tidak tersedia (misalnya `uncompromised`) dicatat di notes dan ditandai `LARAVEL-RUST-UPGRADE`.

**Keputusan & alasan:** Fariz: "fortify 2fa dan reset password sebenernya ga dipake di soul". Yang penting fariz.dev sebagai konsumen API bisa login dan logout tanpa gangguan dan tanpa celah. Membuang kode auth yang tidak dipakai memperkecil permukaan serangan.

### 4.2 Auth API (fariz.dev): `/api/login`, `/api/logout`, `/api/me`, guard token

- **Kontrak tetap** (Inventaris §1): `POST /api/login` mengembalikan `{token:"<id>|<plain>", token_type:"Bearer", expires_in:43200, user:{id,name,email,is_admin}}`, dengan 401 `{message:"Invalid credentials"}`. `POST /api/logout` menghapus token yang sedang dipakai. `GET /api/me` mengembalikan user tanpa field rahasia.
- **Guard ditulis sendiri** dengan `RequestGuard` (`docs/authentication.md#stateless-authentication`). Satu guard `ApiTokenGuard` mencoba dua jenis token secara berurutan:
  1. **Token login, format Sanctum** `<id>|<plain>`: cari baris `personal_access_tokens` berdasarkan `id`, bandingkan `sha256(plain)` dengan kolom `token` secara constant-time (crate `subtle` atau perbandingan bawaan), lalu update `last_used_at`. Token tanpa `|` juga dicoba sebagai hash utuh, sama seperti `PersonalAccessToken::findToken`.
  2. **API key** `sk_live_…`: `sha256(token)` dicocokkan dengan `api_keys.key` dengan syarat `revoked_at IS NULL`, lalu update `last_used_at`.
  
  Dua varian middleware dibuat:
  - `Authenticate::via::<ApiTokenGuard>()` untuk route wajib login. Responsnya 401 `{message:"Authentication required."}` atau `{message:"Invalid API key."}` sesuai soul.
  - Varian **opsional** untuk `GET /api/notes*`: token tidak valid diperlakukan sebagai tamu, bukan 401.
- **Pembuatan token baru** di `/api/login` memakai format yang sama: 40 karakter acak + checksum crc32 sesuai Sanctum, disimpan sebagai sha256, dengan `tokenable_type = 'App\Models\User'` supaya baris lama dan baru konsisten.
- **Throttle `/api/login`:** baru, sebelumnya tidak ada. 5 percobaan gagal per menit per `lower(email)|ip` (sama dengan web) memakai `rate_limit` bawaan. Kalau terlampaui, responsnya 429 JSON.
- **Kedaluwarsa token:** tetap **tidak kedaluwarsa** (`expires_at` null), sama dengan soul. Kalau `expires_at` terisi dan sudah lewat, token ditolak di kedua varian. Di soul hanya `OptionalAuth` yang mengeceknya; ini perbaikan kecil.
- **CORS:** pertahankan default yang dipakai soul: `api/*` boleh dari origin mana pun, tanpa credentials. fariz.dev memakai Bearer, bukan cookie. Dikonfigurasi di `src/config/cors.rs`.

**Keputusan & alasan:**
- Fariz tidak keberatan kalau token atau mekanisme auth berubah. Tapi format token tetap dibuat kompatibel karena biayanya hampir nol dengan pendekatan A (tabel sama), dan token yang sudah tersimpan di localStorage fariz.dev tetap berlaku setelah cutover. Ini usulan Claude.
- Crate komunitas `laravel-sanctum` (0.1.0) **tidak dipakai**. Crate itu tidak resmi, sangat muda, dan ini urusan keamanan; guard 60-an baris yang mengikuti pola docs resmi lebih mudah diaudit. `// LARAVEL-RUST-UPGRADE: cek apakah laravel-rust sudah punya API token bawaan (padanan Sanctum); kalau ada, migrasikan guard ini dan tabel personal_access_tokens`.
- Throttle ditambahkan karena endpoint login publik tanpa batas membuka peluang brute-force (anti-goal). Pemberlakuan kedaluwarsa 30 hari ditunda karena fariz.dev harus siap menangani 401 dan login ulang. Dicatat sebagai pekerjaan lanjutan, bukan bagian migrasi.

### 4.3 API keys (halaman web `/api-keys`)

Port apa adanya (Inventaris §1, "API keys"): format `sk_live_` + 40 karakter, disimpan sha256, `key_prefix` 12 karakter, kunci plain hanya muncul sekali lewat flash `newKey`, dan revoke berarti mengisi `revoked_at`.

**Keputusan & alasan:** tidak ada perubahan. API key adalah jalur auth kedua untuk klien non-browser.

### 4.4 Notes

Port perilaku Inventaris §2 seluruhnya: API + web, filter, urutan pinned-first, check-link, toggle-pin, salin ringkasan dari note dengan link yang sama, auto-summarize hanya untuk note publik, presigned URL file, dan `summarize_status`.

- **Soft delete manual** (§3.3).
- **`summarize_status` = pending:** di soul ini dicek dengan `LIKE` di payload tabel `jobs` PHP. Format payload Laravel Rust berbeda, jadi builder memilih cara yang setara: query payload tabel `jobs` milik Laravel Rust, atau penanda di cache yang diset saat dispatch dan dihapus saat job selesai atau gagal. Pilih yang paling sederhana dan beri test (`NoteSummarizeStatusTest`). Tandai `LARAVEL-RUST-UPGRADE` kalau framework punya cara resmi memeriksa job yang tertunda.
- **`SummarizeLinkJob`:** tries 3, backoff 60 s, timeout 1800 s. Command terjadwal `notes:summarize-pending` berjalan tiap 15 menit dengan `without_overlapping`.
- **Delete biasa vs permanen:** note punya dua jenis hapus.
  - **Delete biasa** = **soft delete saja**, baik dari web maupun API (`DELETE /api/notes/{note}`). File dan relasi tag **tidak** disentuh, jadi restore mengembalikan note utuh. Bentuk respons API tetap `{success, data:{id, deleted:true, message, deleted_files_count}}`, dengan `deleted_files_count = 0` dan pesan "Note deleted successfully."
  - **Delete permanen** (`DELETE /api/notes/{noteId}/permanent`) menghapus file dari S3 dan DB serta relasi tag, lalu menghapus baris note, sama dengan soul.
  
  Keputusan Fariz (D10).
- **Regenerate summarize menjadi background job** (§4.13, D11).
- **`delete_file_ids` dalam bentuk string JSON:** fariz.dev (`NoteForm.svelte:199`) mengirim `delete_file_ids` sebagai **string JSON** di multipart, sedangkan soul memvalidasinya sebagai `array`. Kemungkinan besar soul menolaknya dengan 422, dan builder perlu memverifikasi ini dengan test terhadap soul. soul-rust menerima kedua bentuk, yaitu array (`delete_file_ids[]`) dan string JSON, supaya hapus lampiran dari fariz.dev berfungsi. Ini usulan Claude.

**Keputusan & alasan:** soft delete manual sudah disetujui Fariz, dengan catatan akan dipindah ke `withTrashed` atau padanannya saat Laravel Rust stabil.

### 4.5 Tags

Port Inventaris §3. API `GET /api/tags` dan `/api/links` mengembalikan **paginator mentah Laravel**, dan paginator Laravel Rust memakai bentuk yang sama.

- Pivot `taggable_relations` (PK komposit, `related_type` `note`/`transaction`) dipetakan dengan relasi many-to-many polimorfik Laravel Rust kalau bisa membaca skema ini apa adanya (`docs/model-relationships.md#many-to-many-polymorphic-relationships`). Kalau tidak bisa, pakai query manual ke pivot, dicatat di notes dan ditandai `LARAVEL-RUST-UPGRADE`.
- Aturan `unique:tags,tag` tetap ikut menghitung tag yang sudah soft-deleted, sama dengan soul.

**Keputusan & alasan:** tidak ada keputusan khusus. Tags juga memakai soft delete manual (§3.3).

### 4.6 Finance

Port Inventaris §4: ringkasan disimpan di `metadata.finance_summary` dan dihitung ulang secara sinkron di setiap tulis, job recalculate hanya untuk `POST /api/finance/recalculate`, dan halaman web default ke bulan berjalan.

`amount` adalah integer (IDR), jadi tidak perlu `Decimal`.

**Keputusan & alasan:** tidak ada keputusan khusus. Soft delete manual (§3.3).

### 4.7 Files (generik, S3)

- Disk `s3` memakai feature `s3` Laravel Rust. Variabel `AWS_*` termasuk `AWS_ENDPOINT` dan `AWS_USE_PATH_STYLE_ENDPOINT`, karena bucket mungkin S3-compatible.
- Presigned URL berlaku 3600 s lewat `storage::temporary_url`.
- **Perbaikan:** `POST /api/files/upload`, `GET /api/files/{file}` dan `GET /api/notes/{note}/files` di soul **rusak terhadap S3 sungguhan** karena memanggil `getAdapter()->getClient()` yang tidak ada (Inventaris §5, sudah diverifikasi di `FileController.php:62,146`). Di soul-rust, ketiganya memakai pola yang benar (`temporary_url`) dengan bentuk JSON sesuai Inventaris §5.
- ETag/location: pakai metadata yang dikembalikan saat upload kalau API filesystem menyediakannya. Kalau tidak, `s3_etag=''` dan `s3_location=bucket`, sama dengan fallback soul.

**Keputusan & alasan:** memperbaiki endpoint yang sekarang selalu 500 tidak mengubah kontrak yang dipakai siapa pun. Ini usulan Claude.

### 4.8 Temp upload & file share publik

Port Inventaris §6: `POST /api/temp-upload/upload` (maksimal 100MB per file, 10 file), shortlink `/api/temp-upload/shortlink`, halaman `/files/{code}`, halaman admin `/temp-upload`, dan cleanup tiap jam.

- **Perbaikan keamanan:** usulan Claude, menunggu persetujuan (lihat §4.20).
  - `file_ids` di pembuatan shortlink dibatasi ke file dengan `upload_source='temp-upload'`. Saat ini UUID file apa pun bisa dibagikan, termasuk lampiran note privat.
  - Shortlink yang sudah kedaluwarsa ditolak saat dibaca (404).
  - Cleanup membandingkan waktu sebagai waktu, bukan string, sehingga tidak telat sampai sehari.
- **Rate limit** untuk upload publik (usulan Claude): misalnya 10 request per menit per IP. Server kecil dan endpoint ini menerima 100MB dari anonim.

**Keputusan & alasan:** lihat §4.20.

### 4.9 Shortlinks

Port Inventaris §7 **sangat persis**, karena semua test-nya diport:
- `/s/{slug}` didaftarkan lewat `routing.routes(...)`, grup tanpa middleware sama sekali: tanpa sesi, tanpa cookie, tanpa CSRF.
- 302 dengan `Cache-Control: no-store, max-age=0`, dan HEAD tidak dihitung.
- `BuildDestinationUrl` memakai string mentah tanpa re-encode.
- `VisitorContext`: regex bot, device, browser dan OS dengan urutan pengecekan yang sama.
- `visitor_hash = substr(sha256(ip|ua|APP_KEY),0,32)`, dengan `CF-Connecting-IP` didahulukan.
- Statistik memakai zona `SHORTLINK_TIMEZONE`.

**`APP_KEY` soul dipakai ulang** di soul-rust supaya `visitor_hash` pengunjung lama tetap cocok, sehingga hitungan unique visitor tidak terbelah. Pastikan format `APP_KEY` diterima Laravel Rust (`base64:…`). Kalau tidak diterima, simpan kunci lama di env terpisah (`SHORTLINK_HASH_KEY`) khusus untuk hash.

**Keputusan & alasan:** shortlink adalah jalur trafik publik terbesar lewat fariz.dev (Cloudflare redirect rule `fariz.dev/s/*`, lihat `soul/docs/shortlinks-cloudflare.md`), jadi perilakunya harus identik. Grup tanpa middleware membuat redirect seringan mungkin.

### 4.10 Drawings (Excalidraw)

- Halaman `/excalidraw`, `/excalidraw/new`, `/excalidraw/{id}` dan `/excalidraw/s/{id}` di soul adalah **Blade view, bukan Inertia**, yang me-mount `resources/js/excalidraw.ts` (React). Di soul-rust, halaman ini menjadi **view/template Laravel Rust** (`docs/views.md`, `docs/templates.md`) yang memanggil `vite("resources/js/excalidraw.ts")` dan `vite_react_refresh()`. Data drawing disematkan di atribut `data-drawing` seperti sekarang, dan escaping otomatis template dijaga. Theme bootstrap sebelum first paint dipertahankan (`ThemeBootstrapTest`).
- API `/api/drawings/*` tetap di grup **web** (sesi + CSRF lewat cookie `XSRF-TOKEN` dan header `X-XSRF-TOKEN`, yang didukung bawaan, `docs/csrf.md`). Bearer tidak berlaku, sama dengan soul. Pemeriksaan kepemilikan menghasilkan 403 `{message:"Forbidden"}`.
- Path `/api/drawings` didaftarkan di `web.rs`, bukan `api.rs`. Builder memastikan tidak bentrok dengan prefix `/api` grup api.

**Keputusan & alasan:** Fariz: frontend Vue, kecuali Excalidraw yang memakai React. Excalidraw memang komponen React, dan soul sudah memisahkannya sebagai entry sendiri.

### 4.11 Search (command palette)

Port Inventaris §9: `GET /search` mengembalikan JSON, dengan LIKE yang meng-escape `% _ \`.

**Keputusan & alasan:** tidak memakai fitur `search` (Scout-like) Laravel Rust. Perilaku LIKE yang ada sudah cukup untuk data sekecil ini, dan memakai mesin search akan menambah proses atau memori. Ini usulan Claude.

### 4.12 Dashboard

Port Inventaris §10.

### 4.13 Summarizer (9router)

Port Inventaris §11 dengan HTTP client bawaan: fetch `POST {NINEROUTER_URL}/v1/web/fetch`, LLM `POST /v1/chat/completions`, timeout 300 s, chunking 100.000 karakter dengan overlap 1.000, parsing respons yang toleran terhadap ekor `data: [DONE]`, dan `cleanSummary`. Env: `NINEROUTER_URL`, `NINEROUTER_KEY`, `NINEROUTER_LLM_MODEL`.

**Masalah:** summarize bisa makan beberapa menit (fetch 300 s, LLM 300 s, ditambah chunking). Dua hal memutusnya:
- Laravel Rust memutus request lebih dari 30 detik dengan 503 (`docs/middleware.md#timeouts`).
- Cloudflare, yang ada di depan soul, memutus request origin di ±100 detik (error 524).

Jadi di soul pun request sinkron yang lama sebenarnya sudah gagal di sisi klien.

**Solusi: semua summarize berjalan di background (queue), dan klien mengecek statusnya dengan polling.**

1. **Status per note.** Nilainya `null` (tidak ada link), `idle`, `pending`, `done`, atau **`failed` (baru)**.
   - `failed` muncul kalau job habis retry. Disimpan bersama pesan error singkat supaya polling tahu kapan berhenti.
   - Mekanisme penyimpanan status diserahkan ke builder (§4.4), misalnya penanda di cache atau kolom/metadata.
   - Status `failed` dihapus begitu job baru di-dispatch.
2. **`POST /api/notes/{note}/regenerate-summarize`** (API, dipakai fariz.dev):
   - mengosongkan `link_summarize`, men-dispatch `SummarizeLinkJob` (tanpa memandang `is_public`, sama dengan soul), lalu langsung mengembalikan **202** `{success:true, data:{id, summarize_status:"pending"}}`;
   - kalau sudah pending, tidak dispatch dua kali dan tetap 202;
   - error `NO_LINK` 400 tidak berubah.
3. **Tidak ada endpoint status baru.** `GET /api/notes/{note}` sudah mengembalikan `summarize_status` dan `link_summarize`. **fariz.dev sudah mem-polling endpoint ini**: `createSummarizePoller` di `farizink.github.io/src/lib/summarize.svelte.ts` mengecek tiap 7 detik dengan batas 4 menit untuk auto-summarize note. Kalau summarize gagal, `GET /api/notes/{note}` menambahkan `summarize_error` (string atau null).
4. **Perubahan kecil di fariz.dev** (di luar repo soul-rust, dikerjakan Fariz atau agent terpisah):
   - `regenerateSummarize()` tidak lagi menunggu ringkasan dengan timeout 600 detik. Setelah 202, `retry()` menjalankan poller yang sudah ada, tidak menampilkan toast error seperti sekarang.
   - Tipe `SummarizeStatus` ditambah `'failed'`, dan poller berhenti saat `failed`.
   
   Polling yang dibungkus `Promise` (resolve saat `done`, reject saat `failed` atau timeout) adalah wujud "cek promise" yang dimaksud Fariz.
5. **Halaman web `/summarizer`** (summarize URL bebas, tidak terkait note):
   - `POST /summarizer/summarize` membuat *run* (id acak), men-dispatch `SummarizeUrlJob`, lalu redirect atau membalas dengan `run_id`;
   - halaman Vue mem-polling `GET /summarizer/runs/{id}` (JSON `{status, summary, content_length, url, error}`);
   - hasil run disimpan di cache selama 1 jam.
   
   Halaman `summarizer/index.vue` diubah supaya bisa polling.
6. **`SummarizeLinkJob`** membaca link **terkini** dari note saat dijalankan. Kalau note sudah terhapus atau link-nya kosong, job berhenti tanpa error. Ini memperbaiki ringkasan basi (Inventaris §17 no. 13).
7. **Queue:** job summarize bisa berjalan beberapa menit. Supaya tidak memblok job lain (misalnya recalculate finance), builder memakai queue terpisah (`summarize`) atau worker concurrency ≥ 2 (`docs/queues.md#worker-concurrency`). Timeout worker harus ≥ timeout job.

Perilaku SummarizerService sendiri (prompt, chunking, `cleanSummary`) tidak berubah.

**Keputusan & alasan:** Fariz memilih summarize di background dengan status yang bisa dicek fariz.dev. Ini **mengubah kontrak** `regenerate-summarize` (sebelumnya 200 dengan ringkasan, sekarang 202 lalu polling), jadi **fariz.dev perlu diperbarui**: pakai endpoint status. Perubahan ini disengaja dan dikecualikan dari uji perbandingan JSON (§5). Polling dipilih daripada SSE/WebSocket karena paling sederhana, aman terhadap batas 100 detik Cloudflare, dan tidak menahan koneksi di server kecil.

### 4.14 Spotify

Port Inventaris §12: halaman admin `/spotify`, generate URL OAuth, callback publik, dan `GET /api/spotify/token` publik dengan refresh otomatis. Token disimpan di `metadata.spotify-token`.

- **Perbaikan** (usulan Claude, lihat §4.20):
  - `state` OAuth disimpan di sesi dan diverifikasi di callback.
  - `/api/spotify/token` mengembalikan `expires_at` yang **baru** setelah refresh.
  - Callback membuat baris metadata kalau belum ada.
- **Dibuang:** method yang tidak punya route (`stream()` SSE, `scopes()`, `refresh()`, `profile()`, dan lain-lain; Inventaris §17 no. 2). Desain SSE untuk masa depan ada di `soul/SPOTIFY-SSE-FUTURE.md`. Laravel Rust punya `EventStream` (`docs/responses.md`) kalau nanti dibutuhkan.

**Keputusan & alasan:** `/api/spotify/token` dipakai publik oleh fariz.dev, jadi kontraknya tetap. Kode mati tidak diport.

### 4.15 Backup: buatan sendiri, sederhana

spatie/laravel-backup tidak punya padanan Rust. Fariz: "buat sendiri yang simple asal bisa auto backup".

- **Isi backup:** hanya database, sama dengan soul (`--only-db`). Snapshot konsisten diambil dengan `VACUUM INTO '<tmp>.sqlite'`, yang aman selagi aplikasi berjalan. Hasilnya dikompres jadi `.sqlite.gz`. Nama file: `{prefix}{BACKUP_NAME}-YYYY-MM-DD-HH-MM-SS.sqlite.gz`, dengan prefix `auto-` untuk backup otomatis.
- **Tujuan:** disk `backup` yang dikonfigurasi dari `BACKUP_DISK` (`s3` → kredensial `AWS_BACKUP_*` dengan fallback `AWS_*`; selain itu → disk lokal `BACKUP_ROOT`), di folder `{BACKUP_NAME}/`.
- **Otomatis:** tugas scheduler yang berjalan tiap menit, tapi hanya mengeksekusi kalau sesuai `metadata.auto-backup-setting` (`enabled`, `schedule` daily/weekly/monthly, `schedule_time`, dibaca di zona `SHORTLINK_TIMEZONE` atau zona aplikasi; builder memutuskan dan mendokumentasikan). Dibungkus `without_overlapping`. Setelah backup, simpan `max_backups` backup `auto-` terbaru dan hapus sisanya. Backup manual tidak dipangkas. Dinonaktifkan di `APP_ENV=local`.
- **Halaman web `/backups`:** daftar, buat, unduh (streaming, bukan baca seluruh file ke memori), hapus, pengaturan (**dengan validasi**), dan restore.
- **Restore:** unduh dan dekompres ke file sementara, cek integritas (`PRAGMA integrity_check`), lalu salin isi tabel dari file backup ke DB aktif dalam satu transaksi dengan `ATTACH`. Tabel runtime (`sessions`, `cache`, `jobs`, `failed_jobs`, dan sejenisnya) dilewati. Alternatifnya mengganti file DB lalu restart service; builder memilih yang paling aman dan mendokumentasikannya. Restore juga tersedia sebagai command `laravel db:restore`.
- **Backup lama dari spatie** (`.zip` berisi dump SQL): restore dari format ini **tidak** didukung di UI. Kalau suatu saat perlu, pakai soul lama atau ekstrak manual. Daftar backup boleh menampilkannya tapi menandainya "format lama".
- **Akses:** halaman backup dibatasi admin (usulan Claude, §4.20). Di soul, user login mana pun bisa me-restore DB.

**Keputusan & alasan:** Fariz menyetujui backup buatan sendiri yang sederhana dengan auto backup. `VACUUM INTO` dipilih karena SQLite punya cara bawaan yang aman untuk snapshot saat aplikasi hidup, tanpa perlu dump SQL atau konversi MySQL → SQLite seperti di soul. Jadwal yang benar-benar mengikuti `schedule` dan `schedule_time` adalah perbaikan: di soul pengaturan itu diabaikan dan backup selalu jam 00:00 UTC (Inventaris §13). `// LARAVEL-RUST-UPGRADE: cek apakah ada paket backup resmi/matang untuk laravel-rust`.

### 4.16 Settings

Port: `/settings` (redirect), `/settings/profile` (update, hapus akun dengan konfirmasi password), `/settings/password` (throttle 6/menit), `/settings/appearance`. Lihat Inventaris §14.

- **Dibuang:** `/settings/two-factor` (§4.1).
- **Cookie `appearance`/`sidebar_state`** dibaca server tapi tidak pernah ditulis frontend (Inventaris §17 no. 10). Port `sidebarOpen` di shared props apa adanya, karena murah dan aman. Builder boleh membuang `appearance` kalau memang tidak dipakai, dengan catatan di notes.

### 4.17 Home, health, lain-lain

- `GET /` → Inertia `Index`.
- `GET /api/health` → `{status:'ok', service:'api', timestamp, version:'1.0.0'}` (kontrak tetap).
- Health bawaan framework untuk Docker healthcheck menggantikan `/up`. Kalau path bawaan berbeda, `/up` dibuat sebagai alias supaya monitoring lama tetap jalan.
- **Dibuang:** `/test` (route debug publik).
- Shared props Inertia (`name`, `auth.user`, `sidebarOpen`, `flash{result,success,error,newKey,summary}`, `errors`) di `HandleInertiaRequests` sama dengan soul (Inventaris §1).

### 4.18 Fitur yang dibuang

| Fitur | Alasan |
|---|---|
| Filament admin (`/filament`, 31 file) | Fariz: "filament admin dihapus gapapa". Tidak ada padanan Rust, dan semua data sudah bisa dikelola dari halaman Inertia. Konsekuensinya, user baru hanya bisa dibuat lewat seeder atau command (§4.19). |
| Scribe + Scalar (`/docs`, `/scalar`) | Fariz: "scribe/scalar dihapus gapapa". Tidak ada padanan. `// LARAVEL-RUST-UPGRADE: kalau laravel-rust punya generator OpenAPI, pertimbangkan dokumentasi API lagi` |
| Laravel Octane | Tidak relevan, karena Laravel Rust sudah async (Tokio). |
| Fortify 2FA, verifikasi email, confirm password | Tidak dipakai (§4.1). |
| Wayfinder | Diganti helper manual (§3.5). |
| Kode Spotify tanpa route, `/test`, `HomeController`, model `Role`, relasi `File::event()` | Kode mati (Inventaris §17). |
| Inertia SSR | Produksi soul tidak menjalankannya, dan proses Node memakan RAM di server kecil. |

### 4.19 Queue, scheduler, command

- **Queue** `database`, worker `queue:work`: `SummarizeLinkJob` dan `RecalculateFinanceSummaryJob`.
- **Jadwal:** `notes:summarize-pending` tiap 15 menit, `temp-upload:cleanup` tiap jam, dan backup otomatis (§4.15). Semuanya `without_overlapping`, dan cache store `database` dipakai supaya lock berlaku lintas proses (`docs/scheduling.md#preventing-overlap`).
- **Command:** `db:restore`, `db:list` (backup), `notes:summarize-pending`, dan **`user:create`** (baru, menggantikan pembuatan user lewat Filament: nama, email, password, `--admin`).
- **Dibuang:** `app:test-auto-backup` (command debug).

### 4.20 Penyimpangan dari soul (perlu persetujuan Fariz)

Prinsipnya: kontrak publik tetap, celah keamanan dan bug yang jelas diperbaiki. Setiap baris di tabel ini adalah usulan Claude kecuali ditandai lain.

| # | Perilaku soul | Usulan soul-rust | Status |
|---|---|---|---|
| D1 | `/api/login` tanpa throttle | throttle 5/menit/email+ip | usulan |
| D2 | Token `expires_at` diabaikan oleh guard wajib | ditolak kalau sudah lewat (semua token sekarang null, jadi tidak ada efek nyata) | usulan |
| D3 | Endpoint file API rusak terhadap S3 (500) | diperbaiki | usulan |
| D4 | Temp shortlink menerima UUID file apa pun | hanya file `temp-upload`. **Sudah dicek aman:** fariz.dev (`TempUpload.svelte:360`) hanya mengirim id hasil `/api/temp-upload/upload`, di data produksi tidak ada temp shortlink aktif, dan 41 file yang ada semuanya lampiran note (`upload_source=api`) | usulan |
| D5 | Temp shortlink kedaluwarsa masih bisa dibaca sampai cleanup | 404 kalau sudah lewat `expires_at` | usulan |
| D6 | Cleanup telat sampai ±1 hari (perbandingan string) | perbandingan waktu | usulan |
| D7 | Upload temp publik tanpa rate limit | rate limit per IP | usulan |
| D8 | OAuth Spotify `state` tidak diverifikasi; `expires_at` basi setelah refresh | diverifikasi; `expires_at` baru | usulan |
| D9 | Backup: jadwal diabaikan (selalu 00:00 UTC), pengaturan tanpa validasi, bisa diakses user non-admin | jadwal diikuti, ada validasi, khusus admin | usulan |
| D10 | API delete note menghapus file dan tag, web delete hanya soft delete | delete biasa = soft delete saja (API dan web); hapus file dan tag hanya di delete permanen | **diputuskan Fariz** |
| D11 | `regenerate-summarize` API dan `/summarizer/summarize` sinkron (bisa beberapa menit, sudah terpotong Cloudflare di ±100 detik) | background job + polling status: 202, lalu polling `GET /api/notes/{note}` yang sudah dipakai fariz.dev; run summarizer + `GET /summarizer/runs/{id}`; status `failed` + `summarize_error` baru (§4.13). **fariz.dev perlu update kecil** di `retry()` dan tipe status. | **diputuskan Fariz** |
| D12 | 2FA, verifikasi email, Filament, Scribe/Scalar, `/test` | dibuang | **diputuskan Fariz** (kecuali `/test`, usulan) |

---

## 5. Pengujian

- **Port test Pest ke `cargo test`** per fitur, memakai `#[laravel::test]`, `acting_as` dan `refresh_database` (`docs/testing.md`). Nama test PHP yang wajib punya padanan tercantum per fitur di Inventaris. Prioritasnya shortlinks (§4.9), auth API (§4.2) dan notes (§4.4), karena ketiganya dipakai publik.
- **Test kontrak API:** untuk setiap endpoint `/api/*` dan route publik, ada test yang memeriksa status code dan **kunci JSON** sesuai Inventaris. Ini pagar utama agar fariz.dev tidak rusak.
- **Test kompatibilitas data:** test yang memuat fixture berisi baris hasil tulisan PHP, lalu memastikan model membacanya:
  - timestamp teks, UUID v4, boolean 0/1, JSON teks;
  - token Sanctum `<id>|<plain>` yang valid;
  - hash bcrypt `$2y$12$`.
- **Uji berdampingan sebelum cutover:** jalankan soul-rust (Docker) terhadap **salinan** `database.sqlite` produksi. Bandingkan respons endpoint publik soul dan soul-rust untuk sampel request yang sama (diff JSON). Perubahan yang disengaja di §4.20 dikecualikan dari perbandingan.
- **Data produksi:** Fariz menyediakan backup produksi lewat container dev soul lokal (`soul-app-1`, file `~/projects/fariz/soul/database/database.sqlite`).
  - Builder **hanya membaca atau menyalin** file itu, tidak pernah menulis ke file aslinya.
  - Salinan disimpan di direktori yang di-`.gitignore` (misalnya `storage/prod-copy/`).
  - Data produksi **tidak pernah di-commit** dan tidak dipakai sebagai fixture test. Fixture test dibuat sintetis dengan meniru format barisnya.
- **S3:** test yang butuh S3 memakai storage fake bawaan (`docs/filesystem.md`). Satu uji manual terhadap bucket sungguhan dilakukan sebelum cutover.
- **Frontend:** `npm run check` (lint dan types). Halaman Vue diuji manual per fitur. Vitest yang ada di soul ikut diport kalau relevan.
- **Benchmark:** ulangi skenario di `soul/docs/benchmarks/` setelah fitur lengkap, dan simpan hasilnya di `docs/benchmarks/`.

## 6. Repo, deploy, dan cutover

- **Repo:** repo GitHub baru **`FarizInk/soul-rust`**. Repo utama `FarizInk/soul` (PHP) tidak diganti dan tidak diubah. Image GHCR-nya `ghcr.io/farizink/soul-rust`, mengikuti nama repo di workflow CI. Image soul lama tetap ada untuk rollback. Repo lokal: `~/projects/fariz/soul-rust` (`git init`, remote `FarizInk/soul-rust`). Push dan pembuatan repo di GitHub dilakukan hanya kalau Fariz memintanya.
- **Builder tidak punya akses ke VPS.** Cutover dijalankan Fariz sendiri. Hasil akhir bagian ini adalah **`docs/deploy-vps.md`**, panduan Markdown langkah demi langkah yang mencakup:
  - prasyarat;
  - pull image dari GHCR;
  - `docker-compose.prod.yml`;
  - `.env` produksi beserta daftar variabelnya;
  - memindahkan file SQLite;
  - menandai migration baseline;
  - smoke test;
  - rollback.
- **Downtime beberapa jam bisa diterima.** Kata Fariz: "proses migrasi sangat santai dan jika aplikasi down dalam beberapa jam tidak masalah". Jadi tidak perlu zero-downtime atau dual-run di produksi.

Langkah yang harus tertulis di `docs/deploy-vps.md`:

1. soul-rust lengkap, semua test hijau, dan uji berdampingan (§5) lolos.
2. Backup manual terakhir di soul (spatie). Salin juga `database.sqlite` mentah.
3. Hentikan soul (`docker compose -f docker-compose.prod.yml down`).
4. Pindahkan atau mount file SQLite yang sama ke volume soul-rust. Tandai migration baseline sebagai sudah berjalan (§3.2) dan jalankan migration tambahan (tabel queue/cache milik Laravel Rust kalau berbeda).
5. Jalankan soul-rust dengan `.env` produksi: `APP_KEY` lama (§4.9), kredensial S3, 9router, Spotify, dan `SHORTLINK_*`.
6. Smoke test: login web, login API dengan token lama, `/api/notes` sebagai tamu, `/s/{slug}`, `/api/spotify/token`, upload temp, backup manual, dan regenerate summarize sampai statusnya `done`.
7. Perbarui fariz.dev untuk alur summarize baru (§4.13). Perubahan ini bisa di-deploy sebelum cutover kalau fariz.dev menangani respons 200 lama maupun 202 baru.
8. **Rollback:** kalau gagal, hentikan soul-rust dan nyalakan soul dengan salinan DB dari langkah 2. Tulisan yang terjadi selama soul-rust hidup akan hilang, dan itu bisa diterima untuk aplikasi pribadi.

## Register LARAVEL-RUST-UPGRADE

Setiap penanda di kode harus ada di daftar ini, dan sebaliknya. Builder memperbarui tabel ini setiap menambah penanda.

| Area | Solusi sementara | Ganti dengan (saat tersedia di laravel-rust) |
|---|---|---|
| Soft delete (§3.3) | filter `deleted_at` manual + `untrashed()` (404) di handler karena route binding ikut menemukan baris ter-trash (`src/support/soft_deletes.rs`) | `withTrashed` / `onlyTrashed` / `restore` bawaan |
| Helper route frontend (§3.5) | TS ditulis manual | generator route TS (padanan Wayfinder) |
| Token API (§4.2) | `RequestGuard` sendiri, kompatibel Sanctum | API token bawaan |
| Status job tertunda (§4.4) | `LIKE` pada payload tabel `jobs` (nama job `notes.summarize-link` + id note), `summarize::is_pending` di `src/actions/notes/summarize.rs` | API resmi untuk memeriksa job tertunda |
| Pivot polimorfik tag (§4.5) | tidak dipakai: `MorphToMany`/`MorphedByMany` bawaan cocok (Fase 3), tanpa penanda di kode | — |
| Aturan password (§4.1) | `PRODUCTION_PASSWORD_RULE` di `src/app.rs` (min 12, huruf besar-kecil, angka, simbol) tanpa `uncompromised()`, yang belum ada di `PasswordRule` 0.2.0 | aturan bawaan (cek kebocoran / `uncompromised`) |
| Backup (§4.15) | `VACUUM INTO` + gzip + restore via `ATTACH` buatan sendiri (`src/actions/backups/mod.rs`) | paket backup resmi |
| API docs (§4.18) | tidak ada | generator OpenAPI |
| Docker (§3.6) | Dockerfile/compose sendiri | panduan resmi kalau ada |
| Redirect shortlink (§4.9) | respons 302 dibangun manual (`short_link_redirects::redirect_away`) karena `Redirect::to` menolak `Location` dengan byte non-ASCII | `Redirect::to(..)` kalau sudah menerima obs-text |

## 7. Catatan pengalaman

`docs/laravel-rust-notes.md` diisi selama migrasi dengan hal-hal berikut:
- fitur Laravel PHP yang tidak ada padanannya;
- bug atau keanehan framework, beserta versinya;
- waktu compile;
- kesan developer experience;
- hal yang ternyata lebih enak dibanding PHP.

Ini menjawab tujuan utama migrasi: mencoba Laravel Rust untuk pertama kalinya.

## Yang diserahkan ke builder

- Urutan port fitur dan pembagian task (plan). Usulannya: fondasi (scaffold, Docker, Vue, kompatibilitas DB, auth), lalu shortlinks, notes + tags + files, finance, temp upload, drawings, sisanya, dan terakhir backup.
- Pemetaan detail model/relasi ke API ORM Laravel Rust, sesuai docs crate di versi yang terkunci.
- Mekanisme menandai migration baseline pada DB produksi (§3.2).
- Pilihan mekanisme `summarize_status` pending (§4.4), restore backup (§4.15), dan zona waktu jadwal backup (§4.15). Masing-masing didokumentasikan di kode dan notes.
- `laravel new` tidak bisa ditimpakan ke direktori yang sudah berisi `docs/`. Scaffold dibuat di direktori sementara lalu dipindahkan.
