# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Fix Tauri Config:** Batasi `fs` scope di `tauri.conf.json` hanya ke folder aplikasi (`$APP_DATA/*`, `$RESOURCE/*`) dan set CSP yang ketat (default-src 'self').
- [ ] [SECURITY] **Fix NPM Vulnerabilities:** Update `solid-js` atau resolusi `seroval` vulnerability via overrides di `package.json`.
- [ ] [BUG] **Fix API Mismatch (Scan):** Update `src/lib/api/tauri.ts` agar `scanMods` mengirimkan `repository_path` sesuai ekspektasi Rust.
- [ ] [BUG] **Fix API Mismatch (Install):** Update `src/lib/api/tauri.ts` agar `installMod` mengirimkan parameter `url` dan `repository_path`.
- [ ] [CODE] **Fix Rust Panic:** Ganti `.unwrap()` di `mod_operations.rs` dengan proper error handling (`Result`/`Option`).

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih dari vulnerability High/Critical.
- [ ] `tauri.conf.json` memiliki scope `fs` terbatas dan CSP aktif.
- [ ] Fitur Scan dan Install Mod berjalan tanpa error di console.
- [ ] Tidak ada panic yang disebabkan oleh `unwrap` pada path handling.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Split God Object:** Pecah `src/stores/stores.ts` menjadi multiple stores (`mod.store.ts`, `profile.store.ts`, `settings.store.ts`).
- [ ] [INFRA] **Fix Test Runner:** Perbaiki konfigurasi `vitest` agar `npm run test` berjalan sukses.
- [ ] [INFRA] **Fix Linter:** Migrasi konfigurasi ESLint ke `eslint.config.js` (Flat Config) atau downgrade ESLint agar sesuai dengan config lama.
- [ ] [PERF] **Async File Scan:** Refactor `scan_mods` di Rust untuk menggunakan `tokio::fs` atau `tauri::async_runtime::spawn_blocking` untuk operasi I/O berat.
- [ ] [SECURITY] **Input Validation:** Implementasi validasi URL di backend untuk `install_mod` (whitelist domain).

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` terpecah dan aplikasi tetap berjalan normal.
- [ ] `npm run test` dan `npm run lint` pass (hijau).
- [ ] UI tidak freeze saat melakukan scan direktori besar.
- [ ] URL sembarangan ditolak oleh backend.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DX] **Create CONTRIBUTING.md:** Buat panduan kontribusi yang jelas.
- [ ] [ARCH] **Rust Library Crate:** Refactor `src-tauri/src` menjadi library crate agar logic bisa di-unit test dengan mudah.
- [ ] [FE] **Service Layer:** Abstraksi pemanggilan `tauriCommands` ke dalam service classes/functions untuk memudahkan mocking.
- [ ] [DOCS] **API Docs:** Tambahkan dokumentasi (komentar JSDoc/RustDoc) untuk setiap command tauri dan fungsi store.

**Definition of Done untuk Priority 3:**
- [ ] File `CONTRIBUTING.md` tersedia di root.
- [ ] Coverage unit test backend meningkat.
- [ ] Frontend components decoupled dari implementasi Tauri langsung.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: Next Sprint)
- **Priority 2:** ⬜ 0/5 completed (Target: Month 1)
- **Priority 3:** ⬜ 0/4 completed (Target: Month 2)

## Notes & Dependencies
- Perbaikan API Mismatch (Priority 1) mungkin memerlukan koordinasi ulang definisi parameter yang diinginkan (apakah frontend yang menyesuaikan atau backend yang disederhanakan).
- Update dependency `solid-js` perlu dicek kompatibilitasnya dengan `vite-plugin-solid`.
