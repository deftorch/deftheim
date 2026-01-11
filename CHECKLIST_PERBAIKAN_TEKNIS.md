# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Celah keamanan (Security Vulnerabilities) yang mengekspos sistem pengguna atau data.

- [ ] **[SECURITY] Perketat Konfigurasi Tauri (`tauri.conf.json`)**
  - Ubah `csp: null` menjadi string CSP yang ketat (e.g., `default-src 'self'; img-src 'self' asset: https://*.thunderstore.io;`).
  - Ubah `fs: { scope: ["**"] }` menjadi scope spesifik (e.g., `$APP/*`, `$APPDATA/*`).
- [ ] **[SECURITY] Validasi Input Path di Backend**
  - Pada `scan_mods` dan `install_mod`, validasi `repository_path` agar tidak bisa keluar dari direktori yang diizinkan (cegah path traversal `..`).
  - Pastikan path yang diterima sudah di-canonicalize sebelum digunakan.
- [ ] **[SECURITY] Perbaiki Logika Peluncuran Game**
  - Ubah `launch_valheim` untuk menggunakan protokol Steam (`steam://run/892970`) daripada mengeksekusi binary `.exe` langsung, untuk mencegah eksekusi program berbahaya jika path dimanipulasi.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan `cargo audit` clean.
- [ ] Penetrasi test manual pada input path gagal menembus direktori sistem.
- [ ] CSP header terverifikasi aktif di console browser.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Masalah arsitektur yang menghambat performa atau stabilitas jangka panjang.

- [ ] **[PERF] Non-blocking I/O di Rust**
  - Refactor `scan_mods`, `install_mod`, dan operasi ZIP untuk berjalan di dalam `tokio::task::spawn_blocking`.
- [ ] **[REFACTOR] Pecah God Object `stores.ts`**
  - Migrasi ke `src/stores/mod.store.ts`, `src/stores/profile.store.ts`, dll.
  - Pindahkan interface TypeScript ke `src/types/`.
- [ ] **[DX] Implementasi Tipe Strict untuk IPC**
  - Hapus penggunaan `any` di `src/lib/api/tauri.ts`.
  - Sinkronkan tipe Rust dan TS (gunakan `ts-rs` export).

**Definition of Done untuk Priority 2:**
- [ ] UI tetap responsif saat scanning/installing mod berat.
- [ ] Tidak ada dependensi melingkar antar store file baru.
- [ ] Compiler TypeScript tidak memuntahkan error pada file API.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Peningkatan kualitas kode (Code Quality), DX, dan kelengkapan dokumentasi.

- [ ] **[TEST] Tambahkan Unit Test Backend**
  - Buat test untuk `mod_operations.rs` (terutama parsing manifest dan logika versi).
  - Gunakan `tempfile` crate untuk menguji operasi file system secara aman.
- [ ] **[DOCS] Buat `CONTRIBUTING.md`**
  - Jelaskan standar kode, commit convention, dan alur Pull Request.
- [ ] **[UX] Optimalkan Startup App**
  - Ubah `Promise.all` di `App.tsx` menjadi loading bertahap (lazy load tab content).

**Definition of Done untuk Priority 3:**
- [ ] Coverage test backend > 50%.
- [ ] Dokumen `CONTRIBUTING.md` tersedia di root.
- [ ] Startup time aplikasi (First Contentful Paint) < 1 detik.

## Progress Tracking
- **Priority 1:** ⬜ 0/3 completed
- **Priority 2:** ⬜ 0/3 completed
- **Priority 3:** ⬜ 0/3 completed

## Notes & Dependencies
- **Dependency:** Perbaikan konfigurasi `fs` scope mungkin memerlukan perubahan pada logic UI dalam memilih folder instalasi Valheim (user mungkin perlu memilih ulang folder jika di luar scope default).
- **Risk:** Refactoring store harus dilakukan hati-hati agar tidak memutus reaktivitas SolidJS.
