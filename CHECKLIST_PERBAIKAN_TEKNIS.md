# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [BUG] Fix API Signature Mismatch di `src/lib/api/tauri.ts` untuk `scanMods` dan `installMod` (tambahkan parameter `repository_path` dll).
- [ ] [SECURITY] Perbaiki `tauri.conf.json`: Batasi scope `fs` ke folder AppData/Game, dan set CSP yang ketat (`default-src 'self'`).
- [ ] [BUG] Ganti `path.file_name().unwrap()` dengan penanganan error aman (`ok_or(...)`) di `src-tauri/src/commands/mod_operations.rs`.
- [ ] [SECURITY] Update dependensi rentan (`seroval`) dan jalankan `npm audit fix`.
- [ ] [SECURITY] Validasi URL input pada `install_mod` (Whitelist domain Thunderstore).

**Definition of Done untuk Priority 1:**
- [ ] Fungsi `scan_mods` dan `install_mod` berjalan sukses dari frontend.
- [ ] Security scan tidak menunjukkan akses file system root.
- [ ] Aplikasi tidak crash saat menemui path invalid.
- [ ] `npm audit` bersih dari kerentanan High/Critical.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [ARCH] Refactor `src/stores/stores.ts` menjadi modul terpisah (`mod.store.ts`, `profile.store.ts`, `settings.store.ts`).
- [ ] [DX] Perbaiki konfigurasi `vitest` dan pastikan `npm run test` berjalan sukses.
- [ ] [STYLE] Migrasi `.eslintrc.json` ke `eslint.config.js` (Flat Config) untuk kompatibilitas ESLint 9.
- [ ] [PERF] Ganti `std::fs` (blocking) dengan `tokio::fs` atau bungkus dalam `task::spawn_blocking` pada command async Rust.
- [ ] [TEST] Tambahkan unit test dasar untuk `mod_operations.rs` (Rust) dan `stores` (Frontend).

**Definition of Done untuk Priority 2:**
- [ ] State management terorganisir per domain.
- [ ] `npm run lint` dan `npm run test` pass di CI pipeline lokal.
- [ ] UI tidak freeze saat scanning direktori besar.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DB] Tambahkan `ON DELETE CASCADE` pada schema database (`src-tauri/src/db/schema.rs`).
- [ ] [FEAT] Implementasikan Parallel Downloads menggunakan command `install_mod_with_deps_parallel` yang sudah ada.
- [ ] [DOCS] Buat dokumentasi API (`docs/API.md`) yang menjelaskan signature Rust vs Frontend.
- [ ] [DX] Setup `husky` untuk pre-commit hooks (lint & test).

**Definition of Done untuk Priority 3:**
- [ ] Hapus profile otomatis membersihkan data mod terkait di DB.
- [ ] Download mod lebih cepat (paralel).
- [ ] Dokumentasi tersedia untuk on-boarding developer baru.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [3 Hari])
- **Priority 2:** ⬜ 0/5 completed (Target: [2 Minggu])
- **Priority 3:** ⬜ 0/4 completed (Target: [4 Minggu])

## Notes & Dependencies
- Perbaikan `tauri.conf.json` mungkin memerlukan penyesuaian path logika di kode frontend/backend agar sesuai dengan scope baru.
- Refactoring Store memerlukan regresi test pada UI komponen yang menggunakannya.
