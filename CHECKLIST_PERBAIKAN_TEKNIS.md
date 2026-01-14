# Checklist Perbaikan Teknis - Deftheim v2.0.0

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Fix Tauri Scope Configuration (`tauri.conf.json`) - batasi `fs` scope ke `$APP_DATA` dan Valheim path saja.
- [ ] [SECURITY] Implement Content Security Policy (CSP) - set `default-src 'self'`.
- [ ] [SECURITY] Fix Path Traversal in `scan_mods` (`mod_operations.rs`) - validasi `repository_path` terhadap whitelist.
- [ ] [SECURITY] Fix SSRF & Path Traversal in `install_mod` - validasi URL domain dan sanitize `mod_id`.
- [ ] [SECURITY] Mitigate Arbitrary Code Execution in `launch_valheim` - verifikasi executable atau gunakan protocol handler.

**Definition of Done untuk Priority 1:**
- [ ] Security holes ditutup dan diverifikasi dengan payload test.
- [ ] `tauri.conf.json` divalidasi aman.
- [ ] Unit tests ditambahkan untuk validasi path/url.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Split "God Object" `stores.ts` menjadi modul terpisah (`mods.ts`, `profiles.ts`, `settings.ts`).
- [ ] [PERF] Refactor `scan_mods` to use non-blocking I/O (`tokio::fs` / `spawn_blocking`).
- [ ] [DX] Create `CONTRIBUTING.md` with setup and coding guidelines.
- [ ] [TEST] Add backend integration tests for mod installation flow.
- [ ] [CODE] Replace unsafe `.unwrap()` usage with proper error handling in `mod_operations.rs` and other backend files.

**Definition of Done untuk Priority 2:**
- [ ] State management ter-modularisasi dan aplikasi berjalan normal (regresion test passed).
- [ ] Developer onboarding document tersedia.
- [ ] Test coverage backend meningkat.
- [ ] `unwrap()` audit check passed.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DX] Document all Tauri Command APIs (Inputs/Outputs).
- [ ] [REFACTOR] Improve Mod Author detection heuristic in `scan_mods` (parse `manifest.json` deeper or fallback).
- [ ] [STYLE] Ensure consistent ESLint/Prettier usage across all frontend files.
- [ ] [FEAT] Implement parallel download progress in UI (hooking into new backend logic).
- [ ] [REFACTOR] Decouple frontend API imports in stores using dependency injection or service layer.
- [ ] [DOCS] Add JSDoc comments to all exported store functions for better IntelliSense.

**Definition of Done untuk Priority 3:**
- [ ] API Documentation lengkap (Markdown/JSDoc).
- [ ] Codebase bersih dari linting warnings.
- [ ] UI UX peningkatan feedback download.
- [ ] Dependency coupling berkurang (verified by imports analysis).

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed
- **Priority 2:** ⬜ 0/5 completed
- **Priority 3:** ⬜ 0/6 completed
- **Total:** 16 Items

## Notes & Dependencies
- Perlu akses ke environment Windows/Linux untuk testing path validation yang akurat.
- Refactoring `stores.ts` akan menyentuh banyak komponen UI, perlu hati-hati dengan regresi.
