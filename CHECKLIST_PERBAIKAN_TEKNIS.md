# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Harden Tauri Config** (`tauri.conf.json`):
    - Set `csp` to strict value (e.g., `default-src 'self'; img-src https://*.thunderstore.io`).
    - Restrict `fs` scope to `$APP_DATA/*` only.
    - Remove `shell: { open: true }` or restrict to specific URL schemes.
- [ ] [SECURITY] **Fix Path Traversal** in `scan_mods` (`mod_operations.rs`):
    - Validate that `repository_path` is within allowed directories.
    - Canonicalize paths before usage.
- [ ] [SECURITY] **Implement SSRF Protection & Checksums** (`mod_operations.rs`):
    - Validate `url` domain against whitelist (Thunderstore).
    - **Enforce** checksum verification in `install_mod_recursive`.
- [ ] [BUG] **Fix Panic Risks**: Replace `unwrap()` calls in backend with proper `match` or `?` error propagation.

**Definition of Done untuk Priority 1:**
- [ ] Security configuration verified (check `tauri.conf.json`).
- [ ] Path traversal vectors tested and failed.
- [ ] Checksums enforced on all downloads.
- [ ] No `unwrap()` on runtime-variable data.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Dismantle God Object** (`src/stores/stores.ts`):
    - Split into `stores/modStore.ts`, `stores/profileStore.ts`, `stores/settingsStore.ts`.
- [ ] [TEST] **Add Backend Tests**:
    - Create `src-tauri/src/tests/` (or modular tests).
    - Unit tests for `scan_mods` (mock fs) and `install_mod`.
- [ ] [PERF] **Async File I/O**:
    - Replace blocking `std::fs` and `WalkDir` in `scan_mods` with `tokio::fs` (where applicable) or run in blocking task (`task::spawn_blocking`).
- [ ] [ARCH] **Service Layer Extraction**:
    - Move logic from `commands/mod_operations.rs` to `services/mod_service.rs`.

**Definition of Done untuk Priority 2:**
- [ ] `stores.ts` is deleted or acts as a barrel file only.
- [ ] Backend test coverage > 50%.
- [ ] No blocking I/O in async runtime.
- [ ] CI pipeline runs backend tests.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] **Create `CONTRIBUTING.md`**:
    - Add setup guide, coding standards, and PR process.
- [ ] [DX] **Standardize Error Codes**:
    - Refactor `AppError` to return structured JSON errors (code + message) instead of plain strings.
- [ ] [TEST] **Frontend Component Testing**:
    - Add tests for UI components using `solid-testing-library`.
- [ ] [STYLE] **Enforce Strict Linting**:
    - Add `cargo clippy` to pre-commit or CI.

**Definition of Done untuk Priority 3:**
- [ ] `CONTRIBUTING.md` exists and is comprehensive.
- [ ] Error handling is consistent across Frontend/Backend.
- [ ] Frontend critical paths covered by tests.
- [ ] Zero Clippy warnings.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed (Target: ASAP)
- **Priority 2:** ⬜ 0/4 completed (Target: +2 Weeks)
- **Priority 3:** ⬜ 0/4 completed (Target: +4 Weeks)

## Notes & Dependencies
- **Blockers:** None currently.
- **Resources:** Need review on specific CSP requirements for Thunderstore images/CDNs.
- **Tools:** Use `cargo audit` and `npm audit` regularly.
