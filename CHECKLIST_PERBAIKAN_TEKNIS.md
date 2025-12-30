# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, Data Integrity, Production Safety

- [ ] **[SECURITY]** Fix CSP in `src-tauri/tauri.conf.json`: Set strict Content Security Policy (e.g., allow `self`, `tauri-src`, and specific trusted domains).
- [ ] **[SECURITY]** Restrict FS Scope: Change `plugins.fs.scope` from `["**"]` to specific application directories (e.g., `app_data`, specific game paths configured by user).
- [ ] **[SECURITY]** Fix Path Traversal in Backend: Validate `repository_path` and `mod_id` in `mod_operations.rs` to ensure they are within allowed directories and contain no traversal characters (`..`).
- [ ] **[SECURITY]** Sanitize `launch_game`: Replace generic `open::that` with a strictly validated launcher or use Steam protocol `steam://run/<appid>` to prevent arbitrary command execution.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` & manual security review passed.
- [ ] CSP header verified in built app.
- [ ] Path traversal vectors tested and blocked.
- [ ] Changes committed to `main` branch.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture Refactoring, Type Safety, Stability

- [ ] **[REFACTOR]** Split `src/stores/stores.ts`: Extract `modStore`, `profileStore`, `settingsStore`, and `uiStore` into separate files under `src/stores/`.
- [ ] **[DX]** Improve API Type Safety: Define strict TypeScript interfaces for all Tauri command arguments and responses in `src/lib/api/tauri.ts`. Remove `any`.
- [ ] **[PERF]** Fix Blocking I/O: Refactor `scan_mods` and file operations in `mod_operations.rs` to use `tokio::fs` or wrap `std::fs` calls in `task::spawn_blocking`.
- [ ] **[TEST]** Add Backend Unit Tests: Create tests in `src-tauri/tests` covering `scan_mods` logic and dependency resolution.

**Definition of Done untuk Priority 2:**
- [ ] Codebase compiles without warnings.
- [ ] Frontend tests (`npm run test`) pass with refactored stores.
- [ ] No UI freezes during mod scanning (verified manually).

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** DX, Documentation, Feature Polish

- [ ] **[DOCS]** Create `CONTRIBUTING.md`: Add guidelines for code style, PR process, and development setup.
- [ ] **[DOCS]** Document Backend API: Add Rustdoc comments (`///`) to all public commands in `src-tauri/src/commands/`.
- [ ] **[FEAT]** Implement Virtual Scrolling: Verify implementation of `@tanstack/solid-virtual` for the mod list to handle large repositories efficiently.
- [ ] **[UX]** Add Loading Skeletons: Improve UI feedback during async data fetching instead of generic loading spinners.

**Definition of Done untuk Priority 3:**
- [ ] Documentation accessible to new contributors.
- [ ] API code has >80% doc coverage.
- [ ] Mod list renders <16ms per frame with 1000+ items.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
- **Blockers**: None currently identified.
- **Resources**: Needs access to Windows environment for full path testing (Windows-specific paths in `mod_operations.rs`).
