# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] **[BUG] Fix API Signature Mismatch**
  - Update `src/lib/api/tauri.ts` untuk mengirim parameter yang benar ke `scan_mods` dan `install_mod`.
  - Atau update Backend `src-tauri/src/commands/mod_operations.rs` untuk menangani parameter opsional jika memungkinkan (tapi perbaikan frontend lebih disarankan).
- [ ] **[SECURITY] Harden Tauri Configuration**
  - Update `src-tauri/tauri.conf.json`:
    - Set `csp` string yang ketat (e.g., `default-src 'self'; ...`).
    - Batasi `fs` scope hanya ke folder yang diperlukan (e.g., `$APP_DATA/*`, `$RESOURCE/*`).
    - Batasi `shell` scope, jangan gunakan `open: true` wildcard.
- [ ] **[SECURITY] Resolve NPM Audit Issues**
  - Update `solid-js` atau override `seroval` version untuk memperbaiki 5 high severity vulnerabilities.
- [ ] **[QUALITY] Fix Backend Panic Risk**
  - Refactor `src-tauri/src/commands/mod_operations.rs` line 48: Ganti `.unwrap()` dengan error handling yang aman saat memparsing nama file.

**Definition of Done untuk Priority 1:**
- [ ] Aplikasi berjalan tanpa crash saat scan/install mod.
- [ ] `npm audit` menunjukkan 0 high vulnerabilities.
- [ ] Konfigurasi `tauri.conf.json` tervalidasi aman.
- [ ] Code review completed.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] **[REFACTOR] Split "God Object" Stores**
  - Pecah `src/stores/stores.ts` menjadi modul terpisah: `stores/mod.ts`, `stores/profile.ts`, `stores/settings.ts`, `stores/ui.ts`.
- [ ] **[ARCH] Fix Blocking I/O in Backend**
  - Refactor `scan_mods` untuk menggunakan `tokio::fs` dan hindari blocking main thread.
- [ ] **[TEST] Establish Backend Testing**
  - Buat folder `src-tauri/tests` (atau gunakan inline tests).
  - Tambahkan unit test untuk `mod_operations` (terutama logic parsing dan checksum).
- [ ] **[TEST] Fix Frontend Test Environment**
  - Pastikan `npm run test` berjalan sukses (setup Vitest/JSDOM).

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` terpecah dan modular.
- [ ] Backend command berjalan full async.
- [ ] Test coverage backend > 40% untuk modul core.
- [ ] CI pipeline dasar berjalan (lint & test).

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] **[DX] End-to-End Type Safety**
  - Implementasi `ts-rs` atau tool sejenis untuk generate TypeScript types langsung dari Struct Rust.
  - Hapus penggunaan `any` di `src/lib/api/tauri.ts`.
- [ ] **[DOCS] Align Documentation**
  - Update `docs/DEVELOPMENT.md` agar sesuai dengan struktur folder aktual.
  - Tambahkan diagram arsitektur sederhana.
- [ ] **[FEAT] Improve Author Detection**
  - Ganti logika heuristik `split('-')` dengan parsing `manifest.json` yang lebih robust atau data dari Thunderstore API.

**Definition of Done untuk Priority 3:**
- [ ] Tidak ada penggunaan `any` untuk API response.
- [ ] Dokumentasi akurat dan up-to-date.
- [ ] Fitur deteksi author bekerja dengan akurasi > 90%.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed (Target: ASAP)
- **Priority 2:** ⬜ 0/4 completed (Target: +2 weeks)
- **Priority 3:** ⬜ 0/3 completed (Target: +4 weeks)

## Notes & Dependencies
- **Dependency:** Perbaikan `solid-js` mungkin membutuhkan update major version yang bisa memicu breaking changes pada UI components.
- **Risk:** Pengetatan `fs` scope mungkin memblokir akses ke lokasi instalasi Valheim kustom user. Perlu strategi allowlist dinamis atau dialog picker.
