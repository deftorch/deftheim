# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

1.  [ ] **[SECURITY] Fix Tauri Security Config**
    -   Update `src-tauri/tauri.conf.json`:
        -   Set `csp` string (strict).
        -   Ubah `fs.scope` dari `["**"]` ke `["$APP_DATA/*", "$RESOURCE/*"]`.
        -   Disable `shell.open` atau batasi dengan regex whitelist.
2.  [ ] **[BUG] Fix Panic Risk in Backend**
    -   Refactor `src-tauri/src/commands/mod_operations.rs`: Ganti `.unwrap()` di baris 49 dengan `ok_or(AppError::InvalidPath)?`.
3.  [ ] **[DX] Fix Broken Tools (Lint & Test)**
    -   Rename/Migrate `.eslintrc.json` ke `eslint.config.js` (Flat Config).
    -   Install `vitest` dengan benar (`npm install --save-dev vitest`) dan pastikan `npm run test` pass.
4.  [ ] **[BUG] Fix Frontend API Mismatch**
    -   Update `src/lib/api/tauri.ts`: Fungsi `scanMods` harus mengirim parameter `{ repositoryPath: path }` (sesuaikan nama argumen dengan backend).
5.  [ ] **[SECURITY] Implement Input Validation**
    -   Tambahkan validasi regex untuk semua input path dan URL di backend sebelum diproses.

**Definition of Done untuk Priority 1:**
- [ ] `npm run lint` berjalan tanpa error.
- [ ] `npm run test` berjalan dan passing (minimal test dummy).
- [ ] Manual verification: Path `..` tidak membuat aplikasi crash.
- [ ] `tauri.conf.json` telah divalidasi aman.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

6.  [ ] **[REFACTOR] Split "God Object" Stores**
    -   Extract `ModState` -> `src/stores/mods.ts`.
    -   Extract `ProfileState` -> `src/stores/profiles.ts`.
    -   Extract `SettingsState` -> `src/stores/settings.ts`.
    -   Update semua import di component.
7.  [ ] **[PERF] Async I/O in Backend**
    -   Ganti `std::fs` dengan `tokio::fs` di `mod_operations.rs` dan `system_operations.rs`.
    -   Gunakan `tokio::task::spawn_blocking` untuk operasi CPU-bound (seperti hashing/zip extraction).
8.  [ ] **[ARCH] Implement Frontend Service Layer**
    -   Buat folder `src/services`.
    -   Pindahkan logic pemanggilan API dari Store ke Service.
    -   Implement Dependency Injection sederhana untuk testing.
9.  [ ] **[DEVOPS] Setup CI/CD Pipeline**
    -   Buat `.github/workflows/test.yml` untuk menjalankan lint dan test otomatis pada setiap Pull Request.
10. [ ] **[SECURITY] Secure Dependencies**
    -   Update `solid-js` atau package lain untuk memitigasi vulnerability `seroval`.

**Definition of Done untuk Priority 2:**
- [ ] `src/stores/stores.ts` dihapus.
- [ ] UI tetap responsif (tidak freeze) saat melakukan heavy scanning.
- [ ] CI pipeline hijau di GitHub.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

11. [ ] **[TEST] Unit Tests for Stores**
    -   Tulis unit test untuk `modStore` menggunakan mock service layer.
    -   Target coverage: 60%.
12. [ ] **[DOCS] Update Development Docs**
    -   Perbaiki `docs/DEVELOPMENT.md` agar mencerminkan struktur folder `tests` yang sebenarnya (setelah dibuat).
    -   Tambahkan panduan kontribusi yang jelas.
13. [ ] **[FEAT] Improve Mod Author Detection**
    -   Implementasi parsing `manifest.json` yang lebih robust.
    -   Fallback ke "Unknown" yang lebih graceful daripada crash/error string.
14. [ ] **[STYLE] Enforce Strict Types**
    -   Set `strict: true` di `tsconfig.json`.
    -   Resolve semua `any` types yang eksplisit maupun implisit.
15. [ ] **[DX] Implement Husky Pre-commit**
    -   Setup `husky` dan `lint-staged`.
    -   Cegah commit jika linting gagal.
16. [ ] **[UX] Add Error Boundary**
    -   Implementasi `ErrorBoundary` component di root SolidJS untuk menangkap runtime error frontend dengan elegan (Show "Something went wrong" UI instead of blank screen).

**Definition of Done untuk Priority 3:**
- [ ] Project fully strict TypeScript.
- [ ] Dokumentasi sinkron dengan kode.
- [ ] Developer tidak bisa commit kode kotor (lint failed).

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed
- **Priority 2:** ⬜ 0/5 completed
- **Priority 3:** ⬜ 0/6 completed

## Notes & Dependencies
-   **Dependency**: Refactoring store akan sangat berdampak pada file-file di `src/components`. Disarankan dilakukan saat tidak ada fitur baru yang sedang dikerjakan.
-   **Risk**: Perubahan security scope Tauri (`fs`) mungkin memblokir fitur scanning jika user menaruh game di lokasi non-standar. Perlu mekanisme "Open Directory Dialog" yang valid untuk mendapatkan permission dinamis.
