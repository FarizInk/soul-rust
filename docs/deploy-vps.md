# Deploy soul-rust ke VPS & cutover dari soul

Panduan ini untuk Fariz, dijalankan sendiri di VPS. Urutannya sudah digladi lokal pada salinan DB produksi
(2026-12-04, hasilnya ada di `docs/laravel-rust-notes.md`, bagian Fase 8). Downtime beberapa jam boleh, jadi tidak
ada langkah zero-downtime.

Ringkasan alurnya:

1. Siapkan soul-rust di direktori sendiri (`~/soul-rust`) tanpa mematikan soul.
2. Backup soul, lalu matikan soul.
3. Salin file SQLite soul ke volume soul-rust, lalu jalankan `soul:adopt-database` dan `migrate --force`.
4. Nyalakan soul-rust, lalu smoke test.
5. Kalau ada yang salah: matikan soul-rust dan nyalakan soul lagi. DB soul tidak pernah ditulis selama cutover.

Contoh di bawah memakai `~/soul` untuk direktori soul lama (berisi `docker-compose.prod.yml`, `.env`, `database/`,
`backup/` dan `storage/`), `~/soul-rust` untuk direktori baru, dan `soul.fariz.dev` untuk domainnya. Sesuaikan kalau
berbeda.

---

## 1. Prasyarat

- Docker Engine dengan plugin Compose v2 (`docker compose version`).
- Ruang disk kosong minimal 3 × ukuran `~/soul/database/database.sqlite`, ditambah sekitar 300 MB untuk image.
  DB produksi saat ini sekitar 68 MB.
- Repo `FarizInk/soul-rust` sudah di-push ke GitHub dan workflow **Docker image** di `main` sudah hijau. Workflow
  itu yang mendorong `ghcr.io/farizink/soul-rust:latest` dan `:sha-<7 karakter>`. Pull request hanya membangun
  image dan tidak pernah mendorongnya.
- Personal access token (classic) GitHub dengan scope **`read:packages`** saja, untuk menarik image privat dari
  VPS. Buat di GitHub → Settings → Developer settings → Personal access tokens.
- Akses ke dashboard Cloudflare (zona `fariz.dev`) dan ke bucket S3 yang dipakai soul.
- Nilai-nilai dari `~/soul/.env`: `APP_KEY`, `APP_NAME`, `BACKUP_NAME`, `AWS_*`, `AWS_BACKUP_*`,
  dan `SPOTIFY_*`. Ditambah API key Ollama Cloud (ollama.com/settings/keys) untuk summarizer.

## 2. Login GHCR & pull image

```bash
# token tidak masuk ke history shell
read -rs GHCR_TOKEN && echo "$GHCR_TOKEN" | docker login ghcr.io -u FarizInk --password-stdin && unset GHCR_TOKEN
docker pull ghcr.io/farizink/soul-rust:latest
```

Kalau GHCR belum siap, image bisa dikirim langsung dari laptop:
`docker save ghcr.io/farizink/soul-rust:latest | gzip | ssh vps 'gunzip | docker load'`. Image terkompresi sekitar
60 MB.

## 3. Siapkan `~/soul-rust`

```bash
mkdir -p ~/soul-rust ~/soul-cutover
# dari laptop, di repo soul-rust:
scp docker-compose.prod.yml .env.production.example vps:~/soul-rust/
# di VPS:
cd ~/soul-rust
cp .env.production.example .env
chmod 600 .env
```

`docker-compose.prod.yml` menjalankan empat service dari satu image. Keempatnya berbagi volume
`soul-rust_soul-storage` (nama proyek Compose diambil dari nama direktori), yang dipasang di `/app/storage`:

| Service | Perintah | Kegunaan | `stop_grace_period` |
|---|---|---|---|
| `web` | `serve` (default) | HTTP di port 8000 container | 25 s (shutdown server 20 s) |
| `queue` | `queue:work --queue=default` | job pendek (ringkasan finance) | 60 s |
| `summarizer` | `queue:work --queue=summarize --concurrency=2` | ringkasan link (job sampai 30 menit) | **65 m** |
| `scheduler` | `schedule:work` | `notes:summarize-pending` (15 mnt), `temp-upload:cleanup` (jam), auto backup (cek tiap menit), `queue:flush --hours=168` (harian) | 5 m |

Perhatikan grace 65 menit di `summarizer`. `docker compose up -d` setelah ganti image dan `docker compose down`
bisa menunggu selama itu kalau ada ringkasan yang sedang berjalan. Kalau tidak mau menunggu, jalankan
`docker compose -f docker-compose.prod.yml kill summarizer` dulu. Itu aman karena job yang terputus akan diulang.

DB ada di `storage/app/database.sqlite` di dalam volume. `DATABASE_URL` diset oleh file compose (bukan `.env`) dengan
`mode=rw`: kalau file DB tidak ada (volume salah atau kosong), aplikasi menolak start dan tidak diam-diam membuat DB
kosong.

Supaya perintah lebih pendek, contoh berikutnya memakai alias ini:

```bash
alias dc='docker compose -f docker-compose.prod.yml'
```

## 4. `.env` produksi

Isi `~/soul-rust/.env`. Variabel yang tidak disebut di sini biarkan seperti di contoh.

### Aplikasi

| Variabel | Isi | Kenapa |
|---|---|---|
| `APP_NAME` | sama dengan soul | judul halaman, dan fallback nama folder backup |
| `APP_ENV` | `production` | `local` mematikan auto backup |
| `APP_KEY` | **salin persis dari `~/soul/.env`**, termasuk prefix `base64:` | hash pengunjung unik shortlink adalah `sha256(ip\|ua\|APP_KEY)`; key baru memecah statistik unik |
| `APP_DEBUG` | `false` | |
| `APP_URL` | `https://soul.fariz.dev` | Di produksi aplikasi hanya menjawab host ini (TrustHosts). Skema `https` juga membuat cookie sesi `Secure`. `SESSION_SECURE_COOKIE` tidak perlu diisi; isi `true`/`false` hanya kalau ingin memaksa. |
| `TRUSTED_PROXIES` | `127.0.0.1,172.16.0.0/12` (lihat §5) | Tanpa ini semua klien terlihat sebagai IP Cloudflare: throttle login `email\|ip` jadi lockout bersama, dan redirect memakai `http://`. |
| `SHORTLINK_BASE_URL` | `https://fariz.dev/s` | alamat yang ditampilkan dan disalin di `/links` |
| `SHORTLINK_TIMEZONE` | `Asia/Jakarta` | batas hari di statistik klik |
| `LOG_CHANNEL` / `LOG_LEVEL` | `stderr` / `info` | log dibaca lewat `dc logs` |
| `DB_CONNECTION`, `DB_TIME_PRECISION` | `sqlite`, `0` | jangan diubah: timestamp ditulis tanpa pecahan detik, satu format dengan hasil adopsi |
| `SESSION_DRIVER`, `CACHE_STORE`, `QUEUE_CONNECTION` | `database` | semuanya di SQLite yang sama; lock scheduler (`without_overlapping`) memakai cache ini |
| `SESSION_LIFETIME` | `120` | menit |
| `BCRYPT_ROUNDS` | `12` | hash password soul tetap valid |
| `SERVER_MAX_CONNECTIONS` | `1024` | batas koneksi terbuka di VPS 1 GB |
| `MAIL_MAILER`, `BROADCAST_CONNECTION` | `log` | tidak dipakai |
| `FILESYSTEM_DISK` | `local` | lampiran note dan temp upload selalu memakai disk `s3`, jadi nilai ini tidak berpengaruh |
| `INERTIA_SSR` | `false` | |

### Interpolasi Compose (dibaca dari `.env` oleh `docker compose`, bukan oleh aplikasi)

| Variabel | Isi | Kenapa |
|---|---|---|
| `APP_PORT` | `127.0.0.1:8000` (lihat §5) | sisi host dari `ports: "${APP_PORT}:8000"`. Format `IP:port` mengikat ke satu alamat saja. |
| `TAG` | kosong (= `latest`) atau `sha-abc1234` | versi image; rollback image cukup dengan mengganti tag |

### S3 lampiran & temp upload

| Variabel | Isi |
|---|---|
| `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` | dari soul |
| `AWS_DEFAULT_REGION` | dari soul (`auto` untuk R2) |
| `AWS_BUCKET`, `AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT` | dari soul |

### Backup

| Variabel | Isi | Kenapa |
|---|---|---|
| `BACKUP_DISK` | `s3` | Nilai lain menulis backup ke `BACKUP_ROOT` di volume yang sama dengan DB-nya, jadi kalau volume hilang backup ikut hilang. |
| `BACKUP_NAME` | sama dengan soul (kalau di soul kosong, biarkan kosong dan samakan `APP_NAME`) | Folder di bucket. Zip spatie lama ada di folder yang sama dan tampil sebagai "old format". |
| `BACKUP_ROOT` | `storage/app/backup` | hanya dipakai kalau `BACKUP_DISK` bukan `s3` |
| `BACKUP_TIMEZONE` | `Asia/Jakarta` | **`schedule_time` auto backup sekarang dibaca dalam WIB** (soul membacanya sebagai UTC); lihat §8 |
| `AWS_BACKUP_ACCESS_KEY_ID`, `AWS_BACKUP_SECRET_ACCESS_KEY`, `AWS_BACKUP_REGION`, `AWS_BACKUP_BUCKET`, `AWS_BACKUP_ENDPOINT`, `AWS_BACKUP_USE_PATH_STYLE_ENDPOINT` | dari soul | Masing-masing jatuh ke kembarannya `AWS_*` kalau kosong, termasuk bucket. `AWS_BACKUP_PATH` milik soul tidak dipakai, dan di soul pun diabaikan. |

### Summarizer (Ollama)

| Variabel | Isi |
|---|---|
| `AI_BASE_URL` | `https://ollama.com/v1` (default). Endpoint chat apa pun yang kompatibel OpenAI. |
| `AI_API_KEY` | API key Ollama Cloud dari ollama.com/settings/keys |
| `AI_MODEL` | `glm-5.3-flash` (default). Nama model persis seperti di `https://ollama.com/api/tags`, tanpa akhiran `-cloud`. |
| `OLLAMA_API_URL` | `https://ollama.com` (default) |
| `OLLAMA_API_KEY` | key yang sama dengan `AI_API_KEY`. Dipakai web fetch Ollama untuk mengambil isi link. Kosong = aplikasi mengunduh halamannya sendiri (hanya host publik, tanpa redirect). |

`NINEROUTER_*` dan `JINA_*` dari soul tidak dipakai lagi; hapus saja dari `.env`.

Ganti provider chat cukup lewat tiga variabel `AI_*`, tanpa ubah kode. Contoh: 9router
`AI_BASE_URL=http://<host>:20128/v1` dan `AI_MODEL=ollama/glm-5.3-flash`, atau OpenRouter
`AI_BASE_URL=https://openrouter.ai/api/v1`. Web fetch tetap ke Ollama selama `OLLAMA_API_KEY` diisi. Jangan isi
`OLLAMA_API_KEY` dengan key provider lain, karena key itu dikirim ke ollama.com.

### Spotify

| Variabel | Isi |
|---|---|
| `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET` | dari soul |
| `SPOTIFY_REDIRECT_URI` | `https://soul.fariz.dev/spotify/callback`, harus terdaftar di dashboard app Spotify |
| `SPOTIFY_SCOPES` | biarkan default |

Token Spotify yang tersimpan di DB soul ikut pindah, jadi `/api/spotify/token` langsung jalan tanpa otorisasi ulang.

## 5. nginx, port & IP pengunjung

Setup VPS sekarang (dicek 2026-12-04 dengan `nginx -T`):

```
Pengunjung → Cloudflare (https) → nginx di host, port 80 → 127.0.0.1:8000 → container soul
```

- nginx (systemd, bukan Docker) punya site `/etc/nginx/sites-enabled/soul`: `listen 80`, `server_name soul.fariz.dev`,
  `proxy_pass http://127.0.0.1:8000`.
- `/etc/nginx/conf.d/cloudflare-realip.conf` sudah mengubah `$remote_addr` menjadi IP asli pengunjung
  (`real_ip_header CF-Connecting-IP`), dan site soul mengirimnya lewat `X-Forwarded-For`.
- soul lama mempublikasikan `0.0.0.0:8000`. Port itu terbuka ke internet dan melewati Cloudflare serta nginx (port
  Docker melewati ufw).

### Isi `.env` soul-rust

```dotenv
APP_PORT=127.0.0.1:8000
TRUSTED_PROXIES=127.0.0.1,172.16.0.0/12
```

- `APP_PORT=127.0.0.1:8000` memakai port yang sama dengan soul (nginx tidak perlu diubah), tapi hanya bisa diakses
  dari dalam VPS. Ini aman karena `proxy_pass` menuju `127.0.0.1:8000`, bukan `localhost:8000` (yang bisa dicoba
  lewat IPv6 `::1` lebih dulu).
- `TRUSTED_PROXIES`: dari dalam container, nginx terlihat sebagai gateway jaringan Docker (`172.x.0.1`, lewat
  `docker-proxy`), bukan `127.0.0.1`. Daftar CIDR Cloudflare tidak perlu, karena nginx sudah menaruh IP asli di
  ujung kanan `X-Forwarded-For`. Aplikasi melewati alamat yang dipercaya dari kanan, jadi `X-Forwarded-For` palsu
  dari pengunjung diabaikan.

### Ubah satu baris nginx (wajib, boleh sebelum cutover)

Site soul hanya `listen 80`: Cloudflare menghubungi nginx lewat http, jadi `$scheme` bernilai `http`. Dengan
`proxy_set_header X-Forwarded-Proto $scheme;` aplikasi mengira pengunjung memakai http, lalu redirect setelah login
menjadi `http://soul.fariz.dev/...`. Cookie sesi bertanda `Secure` tidak dikirim lewat http, sehingga bisa terjadi
loop login. Pengunjung selalu datang lewat https Cloudflare, jadi tulis `https` langsung, seperti di site 9router:

```bash
sudo sed -i 's/proxy_set_header X-Forwarded-Proto \$scheme;/proxy_set_header X-Forwarded-Proto https;/' \
    /etc/nginx/sites-enabled/soul
sudo grep -n "X-Forwarded-Proto" /etc/nginx/sites-enabled/soul   # harus: ... X-Forwarded-Proto https;
sudo nginx -t && sudo systemctl reload nginx
```

`sites-enabled/soul` biasanya symlink ke `sites-available/soul`. `sed -i` pada symlink menggantinya dengan file
biasa (isi sama), dan itu tidak masalah untuk nginx. Perubahan ini aman untuk soul lama: Laravel juga membuat URL
`https` setelahnya.

Batas body: Cloudflare Free/Pro menolak request di atas **100 MB** (413) sebelum sampai ke origin. soul-rust menerima
temp upload sampai 10 × 100 MB per request, tapi lewat Cloudflare batas efektifnya 100 MB per request. Itu sama dengan
soul. Kalau nginx punya `client_max_body_size` lebih kecil, nilai itu yang berlaku (sama seperti untuk soul).

## 6. Cutover

Jalankan berurutan. Setiap blok aman diulang kecuali yang ditandai.

### 6.1 Backup terakhir di soul (soul masih hidup)

1. Buka `https://soul.fariz.dev/backups` di soul, lalu klik **Back up now**. Pastikan zip baru muncul. Ini backup
   spatie terakhir.
2. Salin mentah DB yang sedang hidup sebagai cadangan rollback. Pakai `sqlite3` dari image soul-rust, karena
   `.backup` aman dijalankan selagi soul menulis (WAL):

   ```bash
   docker run --rm --user "$(id -u):$(id -g)" \
       -v ~/soul/database:/soul -v ~/soul-cutover:/out \
       --entrypoint sqlite3 ghcr.io/farizink/soul-rust:latest \
       /soul/database.sqlite ".backup /out/soul-before.sqlite"
   ```

   Mount **direktorinya** (bukan file DB saja) dan jangan pakai `:ro`. Membaca DB WAL butuh file `-wal`/`-shm` di
   sebelahnya. File hasil `.backup` membawa header WAL, jadi tidak bisa dibuka dari mount read-only. Perintah ini
   tetap hanya membaca DB soul. Kalau muncul `unable to open database file`, ulangi dengan `--user 0` (pemilik file
   DB soul mungkin user lain).

### 6.2 Matikan soul

```bash
cd ~/soul && docker compose -f docker-compose.prod.yml down
```

Mulai dari sini situs down.

### 6.3 Salinan final DB soul

```bash
docker run --rm --user "$(id -u):$(id -g)" \
    -v ~/soul/database:/soul -v ~/soul-cutover:/out \
    --entrypoint sqlite3 ghcr.io/farizink/soul-rust:latest \
    /soul/database.sqlite ".backup /out/soul-final.sqlite"

docker run --rm --user "$(id -u):$(id -g)" -v ~/soul-cutover:/out \
    --entrypoint sqlite3 ghcr.io/farizink/soul-rust:latest \
    /out/soul-final.sqlite "PRAGMA integrity_check; SELECT COUNT(*) FROM notes;"
# harus: ok, lalu jumlah notes
```

Jangan sentuh `~/soul/database/` setelah ini. File itu adalah jalur rollback (§9).

### 6.4 Salin ke volume soul-rust

```bash
cd ~/soul-rust
dc run --rm --no-deps -v ~/soul-cutover:/cutover:ro --entrypoint sh web -c '
    rm -f /app/storage/app/database.sqlite-wal /app/storage/app/database.sqlite-shm &&
    cp /cutover/soul-final.sqlite /app/storage/app/database.sqlite'
```

`cp` dari mount `:ro` tidak masalah. File di volume dimiliki user `soul` (uid 1000) di dalam image. Langkah ini
membuat volume `soul-rust_soul-storage` kalau belum ada. Mengulangnya akan menimpa DB di volume dengan salinan
final, dan itu yang diinginkan kalau langkah berikutnya gagal di tengah jalan.

`rm -f` sebelum `cp` wajib, terutama saat mengulang langkah ini. Kalau percobaan sebelumnya sempat membuka DB di
volume (adopsi, migrate, aplikasi), `database.sqlite-wal` dan `-shm` miliknya masih ada. SQLite akan me-replay WAL
lama itu di atas file baru hasil `cp`, dan halamannya tidak cocok, jadi DB korup. Isi `soul-final.sqlite` (hasil
`.backup`) sudah lengkap di file utama, jadi tidak ada WAL yang perlu ikut disalin. Pastikan juga tidak ada container
soul-rust yang sedang jalan saat langkah ini.

### 6.5 Adopsi DB

```bash
dc run --rm web soul:adopt-database --dry-run   # tampilkan rencana, tidak mengubah apa-apa
dc run --rm web soul:adopt-database
```

Adopsi juga menambahkan kolom dari migration soul terakhir yang mungkin belum dijalankan di produksi
(`notes.link_summarize_failures`, soul `37a6f4a`). Saat cutover 2026-12-04 kolom ini tidak ada dan `/dashboard` serta
semua endpoint notes error. Kalau DB sudah telanjur diadopsi tanpa kolom itu, menjalankan `soul:adopt-database`
lagi akan menambahkannya.

Selain itu, adopsi melakukan tiga hal. Pertama, me-rename enam tabel framework PHP (`cache`, `cache_locks`, `jobs`,
`failed_jobs`, `job_batches`, `sessions`) menjadi `php_*`. Kedua, menormalisasi timestamp PHP `Y-m-d H:i:s` ke format
soul-rust. Ketiga, mencatat migration `create_soul_tables` sebagai sudah berjalan. Di gladi, langkah ini makan waktu
0,4 detik. Menjalankannya lagi hanya mencetak `Database already adopted, nothing to do.`

### 6.6 Migration

```bash
dc run --rm web migrate --force
dc run --rm web migrate --force   # harus: No pending migrations
dc run --rm web migrate:status
```

Yang pertama menjalankan tiga migration (tabel sesi, cache dan antrean versi Rust).

### 6.7 Nyalakan

```bash
dc up -d
dc ps            # web: healthy; queue/summarizer/scheduler: running
dc logs --tail 50
```

DNS, Cloudflare dan nginx tidak perlu diubah: soul-rust memakai port 8000 yang sama dengan soul (§5).

## 7. Smoke test

Ganti `<slug>` dengan shortlink aktif dan `<uuid>` dengan note publik.

```bash
curl -fsS https://soul.fariz.dev/up                         # 200
curl -fsS https://soul.fariz.dev/api/health                 # {"status":"ok",...}
curl -s https://soul.fariz.dev/api/notes | head -c 300      # notes publik sebagai tamu
curl -s https://soul.fariz.dev/api/notes/<uuid> | head -c 300
curl -sI https://fariz.dev/s/<slug>                         # 302 → soul.fariz.dev/s/<slug>
curl -sI https://soul.fariz.dev/s/<slug>                    # 302 → tujuan, cache-control: no-store
curl -s https://soul.fariz.dev/api/spotify/token            # token akses Spotify
```

Lalu dari browser:

- [ ] **Login web** di `/login`. Semua sesi web lama hilang karena tabel `sessions` diganti, jadi semua orang login
      ulang sekali. Itu memang diharapkan.
- [ ] **Token API lama** masih berlaku. Buka fariz.dev, lalu DevTools → Application → Local Storage → `authToken`:
      ```bash
      read -rs T; curl -s -H "Authorization: Bearer $T" -H 'Accept: application/json' https://soul.fariz.dev/api/me; unset T
      ```
- [ ] fariz.dev: daftar notes, buka note, tambah/hapus lampiran, dashboard finance.
- [ ] **Temp upload** dari `/temp-upload`. File harus muncul di bucket S3 dan link share harus bisa dibuka.
- [ ] **Backup manual** di `/backups` → **Back up now**. File `{BACKUP_NAME}-YYYY-MM-DD-HH-MM-SS.sqlite.gz` muncul
      (jam di nama file dalam UTC), unduhannya bisa dibuka (`gzip -t`), dan zip spatie lama tampil sebagai "old format".
- [ ] **Regenerate summarize** untuk note dengan link. Hasilnya 202 `pending` lalu, setelah polling, `done`. Kalau
      `failed`, cek `summarize_error` di `GET /api/notes/<uuid>` dan `dc logs summarizer`.
- [ ] `/excalidraw` dan link share Excalidraw publik.
- [ ] `dc run --rm web schedule:list` menampilkan empat jadwal.
- [ ] `docker stats --no-stream`: total keempat container sekitar 100–150 MiB (lihat
      `docs/benchmarks/2026-12-04-soul-rust.md`).

## 8. Setelah cutover

- **Jam auto backup.** Di soul, `schedule_time` dibaca dalam UTC. Di soul-rust dibaca dalam `BACKUP_TIMEZONE` (WIB).
  Pengaturan lama `00:00` dulu berarti 07:00 WIB dan sekarang berjalan pukul 00:00 WIB. Buka `/backups` dan cek
  "Server time" di bawah judul serta jam yang diinginkan. Auto backup hanya menghapus file `auto-*` yang lebih dari `max_backups`.
  Backup manual dan zip spatie tidak pernah dihapus otomatis.
- **Zip spatie lama tidak bisa direstore dari soul-rust.** Simpan beberapa zip terakhir di bucket sampai yakin, dan
  pakai soul (PHP) kalau perlu membukanya.
- **`php_failed_jobs`** (±9.000 baris job gagal PHP) hanya disimpan untuk referensi dan dilewati oleh restore. Kalau
  sudah tidak perlu, hapus lalu kecilkan file DB:
  `dc run --rm --entrypoint sqlite3 web storage/app/database.sqlite "DROP TABLE php_failed_jobs; VACUUM;"` (jalankan
  saat `dc stop`).
- Simpan `~/soul-cutover/` dan direktori `~/soul` beberapa minggu sebelum dihapus.

### Perubahan fariz.dev (alur summarize baru)

`POST /api/notes/{note}/regenerate-summarize` tidak lagi menunggu ringkasan. Endpoint ini langsung membalas **202**
`{"success":true,"data":{"id":"…","summarize_status":"pending"}}`, lalu ringkasan dibuat di background.

- `regenerateSummarize()` di `src/lib/notes.ts` tidak perlu lagi timeout 600 detik. Setelah 202, jalankan poller yang
  sudah ada (`createSummarizePoller`, `GET /api/notes/{id}` tiap 7 detik).
- Tambahkan `'failed'` ke `type SummarizeStatus = 'pending' | 'idle' | 'done'`. Poller berhenti saat `failed`, dan
  pesannya ada di `summarize_error` (string, atau `null` di status lain).
- Kalau fariz.dev di-deploy sebelum cutover, perubahan ini harus tetap menerima respons 200 lama dari soul. Paling
  mudah: anggap 200 berarti `done`, dan 202 berarti mulai polling.

## 9. Rollback

DB soul (`~/soul/database/database.sqlite`) tidak pernah ditulis selama cutover, jadi rollback cukup:

```bash
cd ~/soul-rust && dc down          # tanpa -v: volume soul-rust tetap ada untuk investigasi
cd ~/soul && docker compose -f docker-compose.prod.yml up -d
```

Tulisan yang terjadi selama soul-rust hidup (notes, klik shortlink, transaksi) tidak ikut kembali, dan itu bisa
diterima. Kalau file soul ternyata rusak, salin `~/soul-cutover/soul-final.sqlite` (kondisi saat soul dimatikan)
atau `soul-before.sqlite` ke `~/soul/database/database.sqlite`, dan hapus `database.sqlite-wal`/`-shm` di sebelahnya
lebih dulu.

Untuk rollback **versi image** soul-rust tanpa kembali ke PHP, set `TAG=sha-<commit lama>` di `.env`, lalu jalankan
`dc pull && dc up -d`. Migration hanya bergerak maju. Kalau versi baru menambah migration, image lama tetap jalan
selama perubahannya tambahan (kolom/tabel baru).

## 10. Operasional sehari-hari

```bash
cd ~/soul-rust
dc logs -f web                              # juga: queue, summarizer, scheduler
dc pull && dc run --rm web migrate --force && dc up -d     # update ke latest
dc run --rm web db:list                     # daftar backup (1 = terbaru)
dc run --rm web db:restore 1 --force        # restore backup terbaru ke DB hidup
dc run --rm web db:restore --path=storage/app/x.sqlite.gz --force   # dari file di volume
dc run --rm web schedule:list
dc run --rm web queue:failed                # job gagal (dihapus otomatis setelah 7 hari)
dc run --rm web queue:retry all
dc run --rm web user:create "Nama" email@contoh.id --admin   # minta password interaktif
dc kill summarizer && dc up -d summarizer   # hentikan ringkasan yang macet tanpa menunggu 65 menit
```

Restore dijalankan di dalam satu transaksi pada DB yang sedang hidup. Tidak perlu menghentikan service. Sesi, antrean
dan tabel migration dibiarkan, dan kalau gagal tidak ada yang berubah. Tanpa `--force`, `db:restore` minta
konfirmasi, dan itu tidak bisa dijawab di `docker compose run` non-interaktif (`-T`).

## Lampiran: instalasi baru (tanpa DB soul)

Karena `DATABASE_URL` memakai `mode=rw`, file DB harus dibuat sekali dengan `mode=rwc`:

```bash
dc run --rm -e 'DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000' \
    web migrate --force
dc run --rm web key:generate --show         # isi APP_KEY di .env dengan hasilnya
dc run --rm web user:create "Fariz" fariz@contoh.id --admin
dc up -d
```
