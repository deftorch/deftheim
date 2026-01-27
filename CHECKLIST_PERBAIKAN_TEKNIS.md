# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] **[SECURITY] Hardening Tauri Config (`tauri.conf.json`)**
  - Ubah `fs` scope dari `["**"]` menjadi path spesifik yang dibutuhkan (e.g., `["$APP_DATA/*", "$RESOURCE/*"]`).
  - Ubah `shell` scope dari `open: true` menjadi regex spesifik atau disable jika tidak perlu.
  - Tambahkan Content Security Policy (CSP) yang ketat (e.g., `default-src 'self'; ...`).
- [ ] **[SECURITY] Fix Frontend Dependencies**
  - Jalankan `npm audit fix` untuk memperbaiki vulnerability pada `seroval` / `solid-js`.
- [ ] **[BUG] Remove Unsafe Unwrap**
  - Refactor `src-tauri/src/commands/mod_operations.rs` untuk menangani error `file_name()` dengan `match` atau `ok_or`, hindari panic.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih dari High/Critical issues.
- [ ] Tauri config tervalidasi aman.
- [ ] Tidak ada penggunaan `.unwrap()` pada path handling kritis.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] **[REFACTOR] Split God Object `stores.ts`**
  - Pecah menjadi `stores/mod.ts`, `stores/profile.ts`, `stores/settings.ts`, `stores/ui.ts`.
  - Pindahkan interface types ke folder `src/types`.
- [ ] **[DX] Fix Linting Configuration**
  - Migrasi `.eslintrc.json` ke format ESLint 9 (`eslint.config.js`) atau update script `lint` untuk kompatibilitas.
- [ ] **[TEST] Initialize Testing Framework**
  - Buat folder `tests/` yang hilang.
  - Tambahkan unit test sederhana untuk `mod_operations` (Rust) dan satu component test (SolidJS).

**Definition of Done untuk Priority 2:**
- [ ] Codebase terorganisir per domain.
- [ ] `npm run lint` berjalan sukses tanpa error.
- [ ] Minimal 1 test case berjalan pass.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] **[DOCS] Update Documentation**
  - Perbarui `DEVELOPMENT.md` untuk mencerminkan struktur folder yang benar.
  - Dokumentasikan command Tauri yang tersedia.
- [ ] **[FEAT] Secure Launch Mechanism**
  - Refactor `launch_valheim` untuk menggunakan protokol `steam://run/892970` sebagai opsi utama daripada memanggil executable langsung, untuk keamanan dan integrasi Steam yang lebih baik.

**Definition of Done untuk Priority 3:**
- [ ] Dokumentasi akurat dan up-to-date.
- [ ] Launch mechanism lebih aman dan robust.

## Progress Tracking
- **Priority 1:** ⬜ 0/3 completed (Target: ASAP)
- **Priority 2:** ⬜ 0/3 completed (Target: +1 Week)
- **Priority 3:** ⬜ 0/2 completed (Target: +2 Weeks)

## Notes & Dependencies
- Perlu cek apakah `steam://` protocol handler tersedia di semua target OS (Windows/Linux/Mac).
- Refactoring `stores.ts` akan membutuhkan update import di banyak komponen UI.
