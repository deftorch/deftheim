# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities yang memungkinkan RCE, manipulasi file, atau XSS.

- [ ] [SECURITY] **Fix Tauri Config:** Perbarui `tauri.conf.json`:
    - Set `csp` string yang ketat (default-src 'self').
    - Batasi `fs` scope hanya ke folder aplikasi dan game yang relevan (whitelist).
    - Hapus atau batasi `shell` scope (jangan allow open true secara global).
- [ ] [SECURITY] **Fix Scan Mods Traversal:** Validasi input `repository_path` di `scan_mods` agar hanya menerima path di dalam whitelist yang diizinkan.
- [ ] [SECURITY] **Fix Launch RCE:** Ubah `launch_valheim` untuk tidak mengeksekusi path arbitrary. Validasi signature/hash executable atau gunakan protokol `steam://run/892970`.
- [ ] [SECURITY] **Fix Install SSRF:** Validasi URL pada `install_mod`. Pastikan domain hanya ke `thunderstore.io` atau CDN terpercaya lainnya.

**Definition of Done untuk Priority 1:**
- [ ] `tauri.conf.json` telah dikunci (hardened).
- [ ] Input validation applied di semua command backend sensitif.
- [ ] Tidak ada lagi kemungkinan eksekusi binary sembarang.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Refactoring arsitektur utama untuk maintainability dan testability.

- [ ] [ARCH] **Refactor Stores:** Pecah `src/stores/stores.ts` menjadi file terpisah (`modStore.ts`, `profileStore.ts`, dll) dalam folder `src/stores/`.
- [ ] [TEST] **Backend Tests:** Buat struktur tes di `src-tauri/tests/` dan tambahkan integration test untuk `mod_operations` dan `system_operations`.
- [ ] [DOCS] **Update Docs:** Koreksi `docs/DEVELOPMENT.md` agar sesuai dengan struktur proyek aktual dan tambahkan `CONTRIBUTING.md`.
- [ ] [CODE] **Dependency Injection:** Refactor frontend API calls agar di-inject ke store, memudahkan mocking saat testing.

**Definition of Done untuk Priority 2:**
- [ ] Frontend store terorganisir per domain.
- [ ] Minimal ada 1 integration test untuk flow instalasi mod.
- [ ] Dokumentasi akurat dan usable untuk developer baru.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Peningkatan kualitas kode, performa, dan pembersihan technical debt.

- [ ] [CODE] **Remove Unwraps:** Ganti semua penggunaan `.unwrap()` di kode Rust dengan `Result` handling atau `unwrap_or_default` yang aman.
- [ ] [PERF] **Async Scan:** Refactor `scan_mods` untuk menggunakan `tokio::fs` atau iterasi non-blocking agar UI tidak freeze saat scan folder besar.
- [ ] [PERF] **Parallel Install:** Implementasi penuh download parallel untuk dependensi mod.
- [ ] [DX] **Linter & Format:** Pastikan `cargo clippy` dan `eslint` berjalan bersih di CI/pre-commit. Perbaiki konfigurasi ESLint v9 yang incompatible.
- [ ] [DX] **Pre-commit Hooks:** Pastikan Husky terkonfigurasi untuk menjalankan linting sebelum commit.
- [ ] [TEST] **E2E Testing:** Implementasi basic Playwright test untuk memastikan aplikasi bisa launch tanpa error.
- [ ] [DOCS] **Architecture Diagram:** Buat diagram arsitektur high-level untuk visualisasi interaksi Frontend-Backend.

**Definition of Done untuk Priority 3:**
- [ ] Zero `unwrap()` pada logic flow utama.
- [ ] Scan mods berjalan 100% async.
- [ ] `npm run lint` dan `cargo clippy` pass tanpa warning.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed (Target: ASAP)
- **Priority 2:** ⬜ 0/4 completed (Target: 2 Weeks)
- **Priority 3:** ⬜ 0/4 completed (Target: 4 Weeks)

## Notes & Dependencies
- Perbaikan Priority 1 memerlukan koordinasi tim untuk memastikan path whitelist mencakup semua use case pengguna (misal: install game di drive eksternal).
