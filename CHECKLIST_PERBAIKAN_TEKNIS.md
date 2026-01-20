# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Fix Path Traversal in `scan_mods` (`src-tauri/src/commands/mod_operations.rs`) - Validate `repository_path` input.
- [ ] [SECURITY] Fix SSRF in `install_mod` - Whitelist download URLs to trusted domains (e.g., `thunderstore.io`).
- [ ] [SECURITY] Restrict `fs` scope in `src-tauri/tauri.conf.json` - Remove `["**"]` and whitelist specific data directories.
- [ ] [SECURITY] Disable arbitrary `shell` open in `src-tauri/tauri.conf.json` or strictly scope it.
- [ ] [SECURITY] Implement CSP in `tauri.conf.json` (`default-src 'self'; ...`).
- [ ] [BUG] Remove `.unwrap()` usage in `src-tauri/src/commands/mod_operations.rs` to prevent backend panics.

**Definition of Done untuk Priority 1:**
- [ ] Code telah diperbaiki dan tested (manual verification).
- [ ] `npm audit` dan manual code review tidak menemukan celah baru.
- [ ] Backend panic tidak terjadi pada malformed input.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Split `src/stores/stores.ts` into modular stores (`modStore`, `profileStore`, etc.).
- [ ] [PERF] Refactor `scan_mods` to use `tokio::fs` or `spawn_blocking` to avoid blocking async runtime.
- [ ] [ARCH] Decouple Frontend API calls using a Service Layer/Interface pattern for better testability.
- [ ] [TEST] Create integration tests for critical backend commands (`scan_mods`, `install_mod`).

**Definition of Done untuk Priority 2:**
- [ ] Store terpecah menjadi file-file kecil yang terisolasi.
- [ ] UI tetap responsif saat scanning mods.
- [ ] Unit tests frontend dapat berjalan tanpa dependensi Tauri backend riil.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] Create `CONTRIBUTING.md` with guidelines for new developers.
- [ ] [DX] Migrate ESLint config to new flat config format (`eslint.config.js`).
- [ ] [CI] Setup GitHub Actions for `lint`, `test`, and `build`.
- [ ] [DOCS] Add Rust doc comments (`///`) to all backend commands.

**Definition of Done untuk Priority 3:**
- [ ] Dokumentasi lengkap dan mudah diakses.
- [ ] CI pipeline berjalan hijau pada setiap commit.
- [ ] Linter berjalan tanpa error.

## Progress Tracking
- **Priority 1:** ⬜ 0/6 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
- [ ] Requires investigation into `tauri-plugin-http` whitelist capabilities for strict SSRF prevention.
- [ ] Refactoring `stores.ts` will require updating all components importing it.
