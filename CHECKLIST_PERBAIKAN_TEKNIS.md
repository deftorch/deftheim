# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [BUG] Fix API Signature Mismatch di `src/lib/api/tauri.ts` untuk `scan_mods` (tambahkan argumen `repositoryPath`)
- [ ] [BUG] Fix API Signature Mismatch di `src/lib/api/tauri.ts` untuk `install_mod` (tambahkan `repositoryPath`, `url`, dll)
- [ ] [SECURITY] Hardening `tauri.conf.json`: Batasi scope `fs` hanya ke `$APP_DATA/*`, hapus `shell.open: true` atau batasi scope, set CSP yang ketat.
- [ ] [SECURITY] Resolve `npm audit` high severity issues (update `seroval`/`solid-js`)
- [ ] [QUALITY] Remove `unwrap()` panic risk di `src-tauri/src/commands/mod_operations.rs` (line `file_name().unwrap()`)

**Definition of Done untuk Priority 1:**
- [ ] Fitur Scan & Install Mod berfungsi normal (End-to-End verified)
- [ ] `npm audit` bersih dari High/Critical vulnerabilities
- [ ] Security scan pada Tauri config menunjukkan scope yang aman
- [ ] Tidak ada penggunaan `unwrap()` pada path handling di backend

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Pecah God Object `src/stores/stores.ts` menjadi modul terpisah (`stores/mod.ts`, `stores/profile.ts`, `types/index.ts`)
- [ ] [DX] Perbaiki konfigurasi Test Runner (`vitest`) agar `npm run test` berjalan sukses
- [ ] [ARCH] Buat direktori `src/config` dan file `navigation.ts`, refactor `Sidebar.tsx` untuk menggunakan config ini
- [ ] [ARCH] Implementasi integrasi `install_mod_with_deps_parallel` pada frontend untuk performa install yang lebih baik
- [ ] [SECURITY] Tambahkan validasi URL whitelist pada backend `install_mod` untuk mencegah SSRF

**Definition of Done untuk Priority 2:**
- [ ] Codebase frontend terorganisir per domain (store/types terpisah)
- [ ] Unit test frontend bisa dijalankan (Green pipeline)
- [ ] Navigasi dinamis via config file
- [ ] Install mod mendukung dependensi paralel

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [PERF] Refactor `scan_mods` di backend untuk menggunakan `tokio::fs` atau async iteration (hindari blocking `WalkDir`)
- [ ] [TEST] Tambahkan Unit Test untuk backend Rust (folder `src-tauri/tests` atau module tests)
- [ ] [STYLE] Modernisasi konfigurasi ESLint (migrasi `.eslintrc.json` ke `eslint.config.js` flat config jika perlu)
- [ ] [DOCS] Lengkapi dokumentasi internal untuk mapping fungsi Tauri Command vs Frontend API
- [ ] [DX] Tambahkan script `npm run audit:backend` (cargo audit)

**Definition of Done untuk Priority 3:**
- [ ] Backend non-blocking pada operasi I/O berat
- [ ] Coverage test backend > 0%
- [ ] Linting berjalan tanpa warning deprecated config
- [ ] Dokumentasi sinkron dengan implementasi kode

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [Date + 3 Days])
- **Priority 2:** ⬜ 0/5 completed (Target: [Date + 2 Weeks])
- **Priority 3:** ⬜ 0/5 completed (Target: [Date + 4 Weeks])

## Notes & Dependencies
- [ ] `seroval` fix mungkin membutuhkan update major `solid-js` atau `npm audit fix --force`, perlu regression test UI.
- [ ] Perbaikan API Signature memerlukan koordinasi ketat antara Backend (Rust) dan Frontend (TS).
