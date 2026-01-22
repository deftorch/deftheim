# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Fix Tauri FS Scope**: Ubah `fs: ["**"]` di `tauri.conf.json` menjadi whitelist ketat (`$APP_DATA/*`, `$RESOURCE/*`, direktori Valheim).
- [ ] [SECURITY] **Fix Tauri Shell Scope**: Hapus `open: true` dari `shell` scope. Izinkan hanya command spesifik atau URL tertentu jika mutlak diperlukan.
- [ ] [SECURITY] **Implement CSP**: Set `csp` di `tauri.conf.json` ke `default-src 'self'; ...` untuk mencegah XSS.
- [ ] [SECURITY] **Fix Command Injection**: Ubah `launch_valheim` di `system_operations.rs` untuk menggunakan protokol Steam (`steam://run/892970`) alih-alih mengeksekusi path exe user secara langsung.
- [ ] [BUG] **Fix API Mismatch**: Perbaiki `src/lib/api/tauri.ts` agar mengirimkan argumen yang sesuai (`repository_path`, `url`, dll) ke backend Rust untuk fungsi `scan_mods` dan `install_mod`.
- [ ] [CODE] **Fix Unsafe Unwrap**: Refactor `src-tauri/src/commands/mod_operations.rs` untuk menangani `Result` daripada menggunakan `.unwrap()` pada operasi path.
- [ ] [SECURITY] **Resolve Dependencies**: Update `solid-js` dan dependensi terkait untuk memperbaiki temuan `npm audit` (3 High Severity).

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih (0 High/Critical).
- [ ] `tauri.conf.json` tervalidasi aman (Least Privilege).
- [ ] Frontend dapat memanggil `scan_mods` dan `install_mod` tanpa error runtime.
- [ ] Launch game aman dari manipulasi path.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Split God Object Store**: Pecah `src/stores/stores.ts` menjadi modul terpisah (`stores/mods.ts`, `stores/profiles.ts`, `stores/settings.ts`).
- [ ] [DX] **Fix Linting**: Migrasi `.eslintrc.json` ke `eslint.config.js` (Flat Config) agar kompatibel dengan ESLint v9 dan jalankan `npm run lint:fix`.
- [ ] [BUG] **Fix Profile Logic**: Implementasikan populasi field `mods` pada fungsi backend `list_profiles` (saat ini me-return vector kosong).
- [ ] [TEST] **Setup Integration Tests**: Buat struktur folder `tests/` yang sebenarnya dan tambahkan 1 integration test flow sederhana (Create Profile -> List Profile).

**Definition of Done untuk Priority 2:**
- [ ] `src/stores/stores.ts` terhapus atau hanya menjadi index export.
- [ ] `npm run lint` berjalan sukses tanpa error.
- [ ] Fitur Profile management menampilkan data mod yang benar.
- [ ] Minimal 1 skenario tes integrasi berjalan di CI.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] **Create CONTRIBUTING.md**: Tambahkan panduan setup dev environment, coding standard, dan pull request process.
- [ ] [DOCS] **Update DEVELOPMENT.md**: Koreksi bagian "Test Structure" agar sesuai dengan realitas (atau realitas disesuaikan dengan docs).
- [ ] [FEATURE] **Improve Author Detection**: Ganti heuristik nama folder lemah di `scan_mods` dengan parsing `manifest.json` yang lebih robust.
- [ ] [DX] **Type Generation**: Evaluasi penggunaan `tauri-specta` untuk otomatisasi sinkronisasi tipe Rust-TS.

**Definition of Done untuk Priority 3:**
- [ ] Dokumen tersedia di root repository.
- [ ] Setup time developer baru < 15 menit.
- [ ] Deteksi author mod akurat > 95%.

## Progress Tracking
- **Priority 1:** ⬜ 0/7 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
- **Blocker:** Perbaikan API Mismatch (P1) memblokir pengujian fitur utama (Scanning/Installing).
- **Risk:** Refactoring Store (P2) berpotensi memecah fitur UI jika binding tidak diperbarui dengan benar. Lakukan regresi test UI manual setelah refactor.
