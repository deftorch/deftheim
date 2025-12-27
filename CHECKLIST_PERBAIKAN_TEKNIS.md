# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Fix CSP in `tauri.conf.json`**: Set strict Content Security Policy (`default-src 'self'`).
- [ ] [SECURITY] **Restrict FS Scope**: Ubah `fs: { scope: ["**"] }` menjadi whitelist direktori spesifik (e.g., `$APP_DATA`, `$DOWNLOADS`, Steam Library).
- [ ] [SECURITY] **Fix Path Traversal in Rust**: Implementasi sanitasi regex `^[a-zA-Z0-9_-]+$` pada `mod_id` di `mod_operations.rs`.
- [ ] [SECURITY] **Secure `launch_valheim`**: Ubah mekanisme launch menjadi `open::that("steam://run/892970")` untuk mencegah eksekusi binary sembarang.
- [ ] [SECURITY] **Remove Client-Side Path Input**: Refactor semua command Rust (`scan_mods`, `install_mod`) untuk mengambil `repository_path` dari `AppState` internal, bukan parameter argument.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review pass.
- [ ] Pen test sederhana pada path traversal gagal (aman).
- [ ] CSP aktif dan tidak memblokir fungsionalitas utama (Thunderstore images load correctly).
- [ ] Deployed/Build tested di environment bersih.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Split `stores.ts`**: Pecah menjadi file terpisah: `stores/mod.store.ts`, `stores/profile.store.ts`, `stores/settings.store.ts`, `stores/ui.store.ts`, `types/index.ts`.
- [ ] [PERF] **Fix Blocking I/O**: Refactor `install_single_mod` menggunakan `tokio::fs` dan `tokio::task::spawn_blocking` untuk operasi ZIP.
- [ ] [DB] **Enable WAL Mode**: Tambahkan `PRAGMA journal_mode=WAL;` pada inisialisasi koneksi SQLite di `main.rs` untuk konkurensi lebih baik.
- [ ] [TEST] **Add Backend Tests**: Buat unit test dasar di `src-tauri/tests` untuk memverifikasi logika `verify_checksum` dan parsing manifest.
- [ ] [ARCH] **Standardize Error Handling**: Pastikan semua error Rust (`AppError`) ter-mapping ke kode error UI yang user-friendly dan konsisten.

**Definition of Done untuk Priority 2:**
- [ ] Codebase frontend terorganisir per domain.
- [ ] UI tetap responsif (tidak freeze) saat instalasi mod besar.
- [ ] Backend test coverage minimal 30%.
- [ ] Database support concurrent reads tanpa locking berlebih.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DX] **Strict Types for Tauri API**: Implementasikan `tauri-specta` atau generate TS bindings via `ts-rs` secara otomatis di build step.
- [ ] [FEAT] **Parallel Install Default**: Promosikan `install_mod_with_deps_parallel` sebagai metode default instalasi di `mod_operations.rs`.
- [ ] [DOCS] **Backend API Docs**: Buat file `docs/API.md` yang mendokumentasikan setiap Tauri Command, input, dan outputnya.
- [ ] [CI] **Setup CI Pipeline**: Buat `.github/workflows/check.yml` untuk menjalankan `cargo test`, `npm run lint`, dan `npm run test` otomatis.
- [ ] [LINT] **SolidJS Lint Rules**: Tambahkan `eslint-plugin-solid` rules untuk mendeteksi reaktivitas yang hilang.
- [ ] [UX] **Virtual Scrolling**: Pastikan implementasi `@tanstack/solid-virtual` digunakan dengan benar pada list mod untuk performa memori.

**Definition of Done untuk Priority 3:**
- [ ] Tidak ada `any` pada call API critical di frontend.
- [ ] Dokumentasi lengkap untuk kontributor baru (Setup < 15 menit).
- [ ] CI pipeline hijau pada setiap PR.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [Date +3 days])
- **Priority 2:** ⬜ 0/5 completed (Target: [Date +14 days])
- **Priority 3:** ⬜ 0/6 completed (Target: [Date +30 days])

## Notes & Dependencies
- **Dependencies:**
  - Perbaikan CSP mungkin memerlukan penyesuaian pada cara loading gambar dari Thunderstore (pastikan domain di-whitelist).
  - Refactoring `stores.ts` akan menyentuh hampir semua komponen UI, lakukan regresi test manual pada UI setelahnya.
- **Resources:**
  - Butuh akses ke environment Windows untuk memverifikasi path Steam dan registry fix.
  - Tim perlu membiasakan diri dengan `tokio::fs` dibanding `std::fs`.
- **Risks:**
  - Perubahan skema database (jika diperlukan) harus disertai script migrasi yang hati-hati agar data user tidak hilang.
