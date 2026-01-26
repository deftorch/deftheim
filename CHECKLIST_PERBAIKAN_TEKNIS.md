# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Restrict `fs` scope in `tauri.conf.json`. Change `["**"]` to `["$APP_DATA/*", "$RESOURCE/*", "path/to/valheim/*"]`.
- [ ] [SECURITY] Implement Content Security Policy (CSP) in `tauri.conf.json`. Set to `default-src 'self'; img-src 'self' asset: data: https://*.thunderstore.io; style-src 'self' 'unsafe-inline'; script-src 'self'`.
- [ ] [SECURITY] Restrict `shell` scope. Remove `open: true` or replace with explicit whitelist in `tauri.conf.json`.
- [ ] [SECURITY] Validate URL in `install_mod` command (Backend). Ensure it starts with `https://valheim.thunderstore.io` or trusted domains to prevent SSRF.
- [ ] [SECURITY] Sanitize `mod_id` input in `install_mod` to prevent Path Traversal (ensure no `../`).

**Definition of Done untuk Priority 1:**
- [ ] `tauri.conf.json` validated securely.
- [ ] Pen testing mandiri (mencoba path traversal/SSRF) gagal.
- [ ] Aplikasi tetap berjalan normal dengan scope terbatas.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Split `src/stores/stores.ts` into modular stores (`modStore.ts`, `profileStore.ts`, `settingsStore.ts`).
- [ ] [QUALITY] Replace `.unwrap()` usages in `src-tauri/src/commands/mod_operations.rs` with proper `match` or `if let` error handling.
- [ ] [TEST] Fix `npm run test` configuration. Ensure `vitest` runs correctly.
- [ ] [LINT] Migrate `.eslintrc.json` to `eslint.config.js` (Flat Config) or downgrade ESLint to v8 to match config. Ensure `npm run lint` passes.
- [ ] [ARCH] Refactor Backend: Move DB logic from commands to `src-tauri/src/db/` or `repositories/`.

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` is deleted/empty, logic moved to modules.
- [ ] `grep "unwrap()"` in `src-tauri/src` returns 0 results on logic paths.
- [ ] `npm run test` passes (green).
- [ ] `npm run lint` passes without errors.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] Create `API.md` documenting all Tauri Commands (inputs/outputs).
- [ ] [DX] Add `src-tauri/tests` integration tests for backend commands.
- [ ] [PERF] Optimize `scan_mods`: Implement async stream or pagination for large mod directories.
- [ ] [SECURITY] Change `launch_valheim` to use `steam://run/892970` protocol instead of direct executable launch.
- [ ] [UI] Implement Error Boundary in SolidJS components.

**Definition of Done untuk Priority 3:**
- [ ] Documentation available in `docs/`.
- [ ] Backend test coverage > 50%.
- [ ] Mod scan feels responsive even with 100+ mods.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: TBD)
- **Priority 2:** ⬜ 0/5 completed (Target: TBD)
- **Priority 3:** ⬜ 0/5 completed (Target: TBD)

## Notes & Dependencies
- **Dependency:** ESLint migration might require updating other plugins (`eslint-plugin-solid`).
- **Risk:** Changing FS scope might break existing profile/mod loading if paths are not correctly whitelisted. Test thoroughly on Windows/Linux.
