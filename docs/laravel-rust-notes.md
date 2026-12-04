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
