# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] **[SECURITY] Fix Tauri Security Scope**
  - Ubah `src-tauri/tauri.conf.json`:
    - Batasi `fs` scope hanya ke folder aplikasi (`$APP_DATA/*`, `$RESOURCE/*`) dan path game spesifik.
    - Set `shell` scope ke `open: false` atau whitelist URL spesifik (bukan `true`).
    - Implementasikan Content Security Policy (CSP) yang ketat (bukan `null`).
- [ ] **[SECURITY] Sanitasi Input Backend**
  - Refactor `scan_mods` di `mod_operations.rs`: Validasi `repository_path` agar tidak keluar dari direktori yang diizinkan (cegah Path Traversal).
  - Refactor `install_mod`: Validasi `url` (allowlist domain Thunderstore) untuk mencegah SSRF.
- [ ] **[CONFIG] Fix ESLint Configuration**
  - Migrasi `.eslintrc.json` ke `eslint.config.js` untuk kompatibilitas dengan ESLint v9.
  - Pastikan `npm run lint` berjalan sukses tanpa error.

**Definition of Done untuk Priority 1:**
- [ ] `tauri.conf.json` telah dikunci (least privilege principle).
- [ ] Input validation unit tests ditambahkan di Rust.
- [ ] `npm run lint` pass (clean).
- [ ] Tidak ada warning security saat build.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] **[REFACTOR] Split God Object `stores.ts`**
  - Pecah `src/stores/stores.ts` menjadi:
    - `src/stores/modStore.ts`
    - `src/stores/profileStore.ts`
    - `src/stores/settingsStore.ts`
    - `src/stores/uiStore.ts`
    - `src/types/models.ts` (pindahkan interface)
- [ ] **[DOCS] Create Contributing Guidelines**
  - Buat file `CONTRIBUTING.md` di root dengan instruksi setup, coding standard, dan PR process.
- [ ] **[TEST] Setup Backend Integration Tests**
  - Buat struktur tes Rust di `src-tauri/tests/` untuk menguji command Tauri secara integrasi (dengan mock DB/Runtime jika perlu).

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` hilang atau hanya menjadi re-export file.
- [ ] Aplikasi berjalan normal setelah refactoring state.
- [ ] `CONTRIBUTING.md` tersedia.
- [ ] Minimal 1 skenario integrasi backend tercover.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] **[QUALITY] Remove Rust `.unwrap()` Usage**
  - Refactor `src-tauri/src/commands/*.rs`: Ganti semua `.unwrap()` yang berisiko dengan `match` atau `?` dan `AppError`.
- [ ] **[DX] Update Development Docs**
  - Perbarui `docs/DEVELOPMENT.md` untuk menghapus referensi ke folder tes yang tidak ada dan perbaiki instruksi testing.
- [ ] **[PERF] Optimize Mod Scanning**
  - Evaluasi ulang `scan_mods` untuk menggunakan teknik async stream atau caching agar tidak memblokir UI saat direktori besar.

**Definition of Done untuk Priority 3:**
- [ ] Pencarian string `.unwrap()` pada kode produksi (bukan tes) mengembalikan 0 hasil (atau sangat minimal dengan justifikasi).
- [ ] Dokumentasi akurat dan up-to-date.

## Progress Tracking
- **Priority 1:** ⬜ 0/3 completed (Target: T+3 Hari)
- **Priority 2:** ⬜ 0/3 completed (Target: T+2 Minggu)
- **Priority 3:** ⬜ 0/3 completed (Target: T+4 Minggu)

## Notes & Dependencies
- **Dependencies:** Refactoring `stores.ts` akan berdampak pada banyak file komponen UI (`src/components/*`). Pastikan backup atau branch terpisah.
- **Tools:** Gunakan `cargo clippy` untuk membantu identifikasi unwrap dan issue Rust lainnya.
