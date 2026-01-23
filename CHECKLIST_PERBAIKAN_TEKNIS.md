# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs (runtime crashes), production blockers.

- [ ] [SECURITY] **Batasi FS Scope:** Ubah `tauri.conf.json` dari `["**"]` menjadi scope spesifik (misal: `$APP_DATA/*`, `$RESOURCE/*`).
- [ ] [SECURITY] **Implementasi CSP:** Set Content Security Policy di `tauri.conf.json` (allow only self, asset, thunderstore).
- [ ] [SECURITY] **Fix Path Traversal:** Validasi `repository_path` di `scan_mods` (backend) agar tidak keluar dari direktori yang diizinkan.
- [ ] [SECURITY] **Fix SSRF:** Validasi `url` di `install_mod` (backend) dan pastikan domain whitelist (Thunderstore).
- [ ] [BUG] **Fix API Mismatch:** Perbaiki parameter `scan_mods` dan `install_mod` di `src/lib/api/tauri.ts` agar sesuai dengan backend (Frontend kirim args yang diminta).
- [ ] [DEPS] **NPM Audit:** Update `solid-js` / `seroval` untuk fix High Severity vulnerabilities.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih (0 high).
- [ ] Security scan manual pada `fs` scope lulus.
- [ ] Command `scan_mods` dan `install_mod` berjalan tanpa error runtime.
- [ ] Frontend tidak bisa akses file di luar scope.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure setup.

- [ ] [PERF] **Async I/O:** Refactor `scan_mods` di Rust menggunakan `tokio::fs` atau `spawn_blocking` untuk mencegah UI freeze.
- [ ] [ARCH] **Refactor Stores:** Pecah `src/stores/stores.ts` menjadi modul terpisah (`mod.store.ts`, `profile.store.ts`, dll).
- [ ] [DX] **Fix Linting:** Migrasi `.eslintrc.json` ke `eslint.config.js` (Flat Config) agar `npm run lint` berjalan di ESLint v9.
- [ ] [TEST] **Setup Vitest:** Buat konfigurasi `vitest.config.ts` dan pastikan `npm run test` berjalan.
- [ ] [TEST] **Restore Tests Folder:** Buat ulang struktur folder `tests/` (unit, integration) yang hilang.

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` terpecah dan modular.
- [ ] `npm run lint` passed (0 errors).
- [ ] `npm run test` passed (basic test running).
- [ ] UI tetap responsif saat scan folder besar.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation.

- [ ] [TYPE] **Auto-generate Types:** Konfigurasi `ts-rs` export path agar otomatis update types di frontend (`src/lib/types/bindings/`).
- [ ] [DOCS] **Fix Documentation:** Buat `CONTRIBUTING.md` dan perbaiki `DEVELOPMENT.md` (hapus referensi salah).
- [ ] [FEAT] **Dependency Injection:** Implementasi service layer untuk API calls di frontend agar mudah di-mock.
- [ ] [STYLE] **Author Detection:** Tingkatkan logika deteksi author di backend (baca dari `manifest.json` lebih akurat).

**Definition of Done untuk Priority 3:**
- [ ] Types frontend otomatis sync dengan Rust.
- [ ] Dokumentasi lengkap dan akurat.
- [ ] Test coverage meningkat (dengan mocking mudah).

## Progress Tracking
- **Priority 1:** ⬜ 0/6 completed
- **Priority 2:** ⬜ 0/5 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
- **Blocker:** Perbaikan `scan_mods` (API mismatch) diperlukan sebelum fitur lain bisa diuji di frontend.
- **Resource:** Membutuhkan akses admin untuk test installasi path dependency.
