# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Hardening `tauri.conf.json`: Set CSP `default-src 'self'`, batasi FS scope ke `$APP_DATA/*`, dan nonaktifkan shell open default.
- [ ] [SECURITY] Fix Vulnerabilities di `src-tauri/src/commands/mod_operations.rs`: Implementasi input validation untuk `repository_path` dan ganti `unwrap()` dengan proper error handling.
- [ ] [BUG] Fix API Mismatch: Perbarui `src/lib/api/tauri.ts` agar mengirim argumen yang benar ke backend (`scan_mods` butuh path, `install_mod` butuh path/url).
- [ ] [INFRA] Restore Testing Pipeline: Re-install `vitest` dan pastikan `npm run test` berjalan sukses.
- [ ] [INFRA] Fix Linting Config: Migrasi `.eslintrc.json` ke `eslint.config.js` (flat config) untuk kompatibilitas ESLint v9.

**Definition of Done untuk Priority 1:**
- [ ] Security scan (manual/automated) clean untuk critical issues.
- [ ] `npm run test` dan `npm run lint` pass (hijau).
- [ ] Fitur utama `scan_mods` dan `install_mod` berfungsi end-to-end.
- [ ] Tidak ada penggunaan `unwrap()` pada path `mod_operations.rs`.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Decompose God Object: Pecah `src/stores/stores.ts` menjadi `src/stores/{mod,profile,settings,ui}.store.ts`.
- [ ] [ARCH] Implement Config Module: Buat directory `src/config` dan pindahkan semua hardcoded constants/paths ke sana.
- [ ] [TEST] Establish Test Suite: Buat struktur folder `tests/` yang hilang dan tambahkan unit test untuk Refactored Stores.
- [ ] [PERF] Async File Scanning: Refactor `scan_mods` di Rust untuk menggunakan async IO (`tokio::fs` atau `async_walkdir`) demi mencegah blocking main thread.

**Definition of Done untuk Priority 2:**
- [ ] Struktur folder rapi dan modular (`src/stores/*`, `src/config`).
- [ ] Test coverage minimal 60% untuk logic store yang baru.
- [ ] Codebase bebas dari "God Object" smells.
- [ ] UI tetap responsif saat scanning direktori mod besar.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] Update Documentation: Revisi `DEVELOPMENT.md` agar akurat dengan struktur folder saat ini (hapus referensi `tests/` yang salah).
- [ ] [DX] Implement Husky: Pasang pre-commit hooks untuk menjalankan linting dan type checking otomatis.
- [ ] [STYLE] Rust Error Handling: Audit seluruh codebase Rust untuk mengganti `unwrap/expect` dengan `Result` propagation.
- [ ] [DOCS] API Documentation: Tambahkan JSDoc/TSDoc pada semua fungsi di `src/lib/api/tauri.ts`.

**Definition of Done untuk Priority 3:**
- [ ] `DEVELOPMENT.md` akurat dan terverifikasi oleh developer baru.
- [ ] Commit gagal jika linting error (proteksi Husky aktif).
- [ ] Zero `unwrap()` panic risks di production code backend.
- [ ] Intellisense IDE menampilkan dokumentasi API yang jelas.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: ASAP)
- **Priority 2:** ⬜ 0/4 completed (Target: +2 Weeks)
- **Priority 3:** ⬜ 0/4 completed (Target: +4 Weeks)

## Notes & Dependencies
- **Dependency:** Perbaikan `npm run test` memblokir task "Test Suite" di Priority 2.
- **Risk:** Refactoring `stores.ts` berisiko memecah import path di banyak komponen UI; perlu "Find & Replace" yang hati-hati.
- **Resource:** Memerlukan pemahaman mendalam tentang Tauri Security Scopes untuk task Priority 1.
