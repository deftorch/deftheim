# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [BUG] Fix API Signature Mismatch di `src/lib/api/tauri.ts` - `scanMods` harus mengirim `repository_path`.
- [ ] [SECURITY] Hardening `tauri.conf.json`: Set `fs.scope` ke `["$APP_DATA/*"]` dan set CSP string yang valid.
- [ ] [SECURITY] Update `solid-js` atau resolusi dependensi untuk memperbaiki kerentanan `seroval` (High Severity).
- [ ] [RUST] Fix Panic Risk di `mod_operations.rs`: Ganti `.unwrap()` pada `file_name()` dengan penanganan error yang aman.
- [ ] [SECURITY] Validasi URL pada `install_mod`: Pastikan URL berasal dari domain yang diizinkan (Whitelist).

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih dari kerentanan High/Critical.
- [ ] Fungsi `scan_mods` berjalan sukses dari frontend tanpa crash.
- [ ] Konfigurasi keamanan Tauri membatasi akses file sistem.
- [ ] Code review & manual testing completed.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Pecah God Object `src/stores/stores.ts` menjadi multiple files (`mod.store.ts`, `profile.store.ts`).
- [ ] [DX] Perbaiki `npm run test`: Install dan konfigurasi `vitest` agar unit test berjalan.
- [ ] [ARCH] Buat direktori `src/config` dan sentralisasi konfigurasi navigasi/app.
- [ ] [PERF] Refactor `scan_mods` di Rust untuk menggunakan `tokio::fs` atau `spawn_blocking` (hindari blocking main thread).
- [ ] [DX] Migrasi konfigurasi ESLint dari `.eslintrc.json` ke `eslint.config.js` (Flat Config) untuk dukungan ESLint v9.

**Definition of Done untuk Priority 2:**
- [ ] Semua store terpisah dan terorganisir di folder `src/stores/`.
- [ ] `npm run test` menghasilkan output pass (hijau).
- [ ] Linting berjalan tanpa error konfigurasi.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] Update `docs/DEVELOPMENT.md` agar sesuai dengan struktur folder aktual (hapus referensi folder `tests/` yang tidak ada atau buat foldernya).
- [ ] [TEST] Tambahkan Unit Test untuk komponen UI utama (Sidebar, ModCard).
- [ ] [RUST] Tambahkan Unit Test di modul Rust (`mod_operations`, `profile_operations`).
- [ ] [FEAT] Implementasi `install_mod_parallel` sebagai default untuk meningkatkan kecepatan download.

**Definition of Done untuk Priority 3:**
- [ ] Dokumentasi akurat 100%.
- [ ] Test coverage minimal 20% (sebagai awal).
- [ ] Fitur download parallel aktif.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: Next Sprint)
- **Priority 2:** ⬜ 0/5 completed (Target: Sprint +2)
- **Priority 3:** ⬜ 0/4 completed (Target: Sprint +4)

## Notes & Dependencies
- **Dependency:** Perbaikan `seroval` mungkin membutuhkan update major `solid-js` atau override di `package.json`.
- **Blocker:** API Mismatch saat ini memblokir pengembangan fitur Mod Browser.
- **Tools:** Membutuhkan `cargo audit` (opsional) untuk scan dependensi Rust lebih dalam.
