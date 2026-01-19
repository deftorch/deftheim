# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Fix Tauri Security Scopes in `tauri.conf.json` - restrict `fs` to `$APP_DATA` and define specific `shell` scopes.
- [ ] [SECURITY] Implement Content Security Policy (CSP) in `tauri.conf.json`.
- [ ] [SECURITY] Audit `open` usage in `system_operations.rs` - ensure valid executable paths only.
- [ ] [BUG] Fix `.unwrap()` usage in `src-tauri/src/commands/mod_operations.rs` to prevent potential backend crashes.
- [ ] [BUILD] Fix Broken Linting - Migrate `.eslintrc.json` to flat config (`eslint.config.js`) or downgrade/adjust dependencies.

**Definition of Done untuk Priority 1:**
- [ ] `npm run lint` passes without errors.
- [ ] `grep "unwrap()"` returns no results in critical paths.
- [ ] `tauri.conf.json` has restrictive scopes.
- [ ] Security audit passes (manual verification of scopes).

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Split `src/stores/stores.ts` into modular stores (`modStore`, `profileStore`, `settingsStore`).
- [ ] [FEAT] Implement missing Backend Commands: `update_profile`, `delete_profile`, `switch_profile` in `profile_operations.rs`.
- [ ] [TEST] Create `src-tauri/tests` directory and add unit tests for `mod_operations` logic.
- [ ] [DOCS] Update `docs/DEVELOPMENT.md` to reflect actual project structure (remove false references to root `tests/`).
- [ ] [DOCS] Create `CONTRIBUTING.md` in root directory.
- [ ] [CI] Configure CI pipeline (GitHub Actions) for automated testing and linting.

**Definition of Done untuk Priority 2:**
- [ ] Store modules are separated and typed.
- [ ] Profile CRUD operations are fully functional.
- [ ] At least 1 unit test exists for backend logic.
- [ ] Documentation is accurate and complete.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [ARCH] Refactor Backend Input Validation - `scan_mods` should use server-side configured paths, not frontend input.
- [ ] [PERF] Optimize `scan_mods` - implementation of async iteration or caching.
- [ ] [PERF] Add caching layer to `scan_mods` to avoid re-scanning unchanged directories.
- [ ] [FEAT] Complete Parallel Mod Installation logic in `mod_operations.rs`.
- [ ] [TEST] Setup Playwright for Frontend E2E testing.
- [ ] [UI] Implement Error Boundary in SolidJS root component to handle crashes gracefully.

**Definition of Done untuk Priority 3:**
- [ ] Inputs validated on backend.
- [ ] Large mod folders scanned < 2s.
- [ ] E2E tests running in CI.
- [ ] App recovers gracefully from UI errors.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [Date + 3 Days])
- **Priority 2:** ⬜ 0/6 completed (Target: [Date + 2 Weeks])
- **Priority 3:** ⬜ 0/6 completed (Target: [Date + 4 Weeks])

## Notes & Dependencies
- **Blocker:** ESLint fix is required before any major refactoring to ensure code style consistency.
- **Risk:** Changing `stores.ts` will require updating imports across almost all frontend components.
