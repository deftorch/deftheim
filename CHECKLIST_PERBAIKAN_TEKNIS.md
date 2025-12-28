# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers.

- [ ] **[SECURITY] Fix Filesystem Scope (`tauri.conf.json`)**
  -   Ubah `fs: { scope: ["**"] }` menjadi whitelist ketat: `["$APPDATA/deftheim/*", "$GAMEDIR/*"]`.
- [ ] **[SECURITY] Implement Content Security Policy (`tauri.conf.json`)**
  -   Set `csp` string: `"default-src 'self'; img-src 'self' https://cdn.thunderstore.io asset:; connect-src 'self' https://thunderstore.io; style-src 'self' 'unsafe-inline'"` (unsafe-inline mungkin butuh untuk style dynamic, evaluasi lagi).
- [ ] **[SECURITY] Sanitize `mod_id` Input (`mod_operations.rs`)**
  -   Tambahkan validasi regex `^[a-zA-Z0-9_-]+$` pada `mod_id` sebelum digunakan di `Path::join`.
- [ ] **[SECURITY] Secure `launch_valheim` (`system_operations.rs`)**
  -   Ganti `open::that(exe_path)` dengan `open::that("steam://run/892970")` untuk mencegah eksekusi binary sembarang, atau verifikasi path adalah benar-benar Valheim (misal cek signature atau hash, tapi steam protocol lebih aman).
- [ ] **[BUG] Fix Race Condition in `App.tsx`**
  -   Ubah `Promise.all` menjadi sequential: `await settingsStore.loadSettings(); await Promise.all([modStore.loadMods(), ...])` untuk menjamin path repository sudah termuat sebelum scan mod.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review pass.
- [ ] Penyerang tidak bisa lagi melakukan path traversal.
- [ ] Aplikasi berjalan dengan CSP aktif tanpa error di console.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring.

- [ ] **[REFACTOR] Split `stores.ts` (God Object)**
  -   Pecah menjadi `src/stores/modStore.ts`, `src/stores/profileStore.ts`, dll.
  -   Export ulang dari `src/stores/index.ts`.
- [ ] **[PERF] Optimize Backend Async I/O**
  -   Bungkus operasi file blocking (`fs::read_dir`, `WalkDir`) dalam `scan_mods` menggunakan `tauri::async_runtime::spawn_blocking`.
- [ ] **[ARCH] Implement Validation Module (`validation.rs`)**
  -   Buat fungsi reusable `validate_path`, `validate_url`, `validate_mod_id` di Rust dan gunakan di semua command.
- [ ] **[TEST] Add Backend Unit Tests**
  -   Buat `src-tauri/src/tests/mod_tests.rs` (atau di folder `tests/`).
  -   Test case: `install_mod` dengan path invalid, `scan_mods` dengan struktur folder kosong.

**Definition of Done untuk Priority 2:**
- [ ] Tidak ada file source code > 300 baris.
- [ ] UI tetap responsif saat scanning 100+ mod.
- [ ] Unit test backend minimal ada untuk fungsi critical path.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, DX, docs.

- [ ] **[DX] Generate TypeScript Types from Rust**
  -   Pastikan `ts-rs` dikonfigurasi dan dijalankan otomatis untuk sinkronisasi model `ModInfo`, `Profile` antara Backend dan Frontend.
- [ ] **[DOCS] Add JSDoc & RustDoc**
  -   Dokumentasikan fungsi public di `mod_operations.rs` dan methods di stores.
- [ ] **[UI] Implement Virtual Scrolling**
  -   Gunakan `@tanstack/solid-virtual` di list mod untuk performa render yang lebih baik.
- [ ] **[FE] Error Boundary Implementation**
  -   Tambahkan Error Boundary di level root komponen SolidJS untuk menangkap crash UI.

**Definition of Done untuk Priority 3:**
- [ ] Type definition otomatis terupdate.
- [ ] Dokumentasi API lengkap.
- [ ] Scrolling list mod 60fps.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
-   Perbaikan security (Priority 1) mungkin akan mematikan fitur "Scan arbitrary path" jika user menaruh mod di luar scope yang diizinkan. Perlu UX untuk "Add Allowed Folder" jika Tauri mendukung dynamic scope (Tauri v2 mendukung via capabilities).
