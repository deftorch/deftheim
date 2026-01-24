# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [ ] **3 Temuan Paling Kritis:**
  1.  **Keamanan Konfigurasi Tauri (Critical):** Scope filesystem (`fs`) diset ke `["**"]` yang memberikan akses penuh ke seluruh disk pengguna, dan `csp` diset ke `null`.
  2.  **API Frontend-Backend Mismatch (Critical):** Terdapat ketidakcocokan parameter antara wrapper TypeScript (`tauri.ts`) dan command Rust (misal: `install_mod`, `scan_mods`), menyebabkan fitur utama tidak berfungsi.
  3.  **Vulnerabilitas Dependensi (High):** `npm audit` mendeteksi 2 vulnerabilitas high severity pada library `seroval` (via `solid-js`).
- [ ] **Overall Health Score:**
  - Security: 3/10 (Konfigurasi sangat berisiko)
  - Quality: 5/10 (God Object pattern, linting/testing rusak)
  - Architecture: 7/10 (Stack modern, namun implementasi backend memblokir async runtime)
  - DX: 4/10 (Tests tidak jalan, dokumentasi kurang)
- [ ] **Timeline Estimasi Critical Fixes:** 3-5 hari kerja.

## 1. Keamanan & Bug Analysis
### Critical Issues
- **Tauri Security Config:** `tauri.conf.json` mengizinkan akses `fs` global (`"scope": ["**"]`) dan `shell` open tanpa batasan ketat. CSP tidak diaktifkan (`null`), membuka celah XSS yang fatal jika dikombinasikan dengan akses file penuh.
- **Dependency Vulnerabilities:** `seroval` (High) terkait Denial of Service dan RCE. Perlu update `solid-js` atau resolusi dependensi manual.
- **Unsafe Rust Code:** Penggunaan `.unwrap()` pada `path.file_name()` di `mod_operations.rs` berisiko panic crash jika path diakhiri `..` atau root.

### Medium Priority Issues
- **SSRF Risk:** Command `install_mod` menerima URL langsung dari frontend tanpa validasi whitelist domain (misal: hanya izinkan `thunderstore.io`).
- **Path Traversal Risk:** `scan_mods` menerima `repository_path` mentah dari input pengguna tanpa sanitasi memadai (meski dibatasi oleh scope `fs`, scope saat ini terlalu luas).

### Low Priority Issues
- **Missing Error Context:** Error handling di Rust seringkali hanya meneruskan string error tanpa context yang jelas untuk debugging.

## 2. Kualitas Kode & Refactoring
### Code Smells Identified
- **God Object (`stores.ts`):** File `src/stores/stores.ts` menggabungkan state management untuk Mod, Profile, Settings, dan UI. Total ~300 baris yang mencampur *business logic* dan *state definitions*. Sulit di-maintain dan di-test.
- **API Wrapper Mismatch:**
  - `tauri.ts`: `scanMods()` (0 args) vs Rust: `scan_mods(repository_path: String)` (1 arg).
  - `tauri.ts`: `installMod(modId)` (1 arg) vs Rust: `install_mod(..., repository_path, mod_id, url)` (3 args).
  - Ini adalah bug fungsional yang pasti menyebabkan crash saat runtime.

### Refactoring Opportunities
- **Pemisahan Store:** Pecah `stores.ts` menjadi `stores/mod.store.ts`, `stores/profile.store.ts`, dll.
- **Shared Types:** Pindahkan definisi interface (`ModInfo`, `Profile`) ke `src/types/` atau gunakan `ts-rs` export yang sudah ada di backend.

### Style & Consistency Issues
- **Broken Linting:** `.eslintrc.json` ada tetapi `eslint` versi 9 terinstall (butuh `eslint.config.js`). `npm run lint` gagal total.

## 3. Arsitektur & Performance
### Performance Bottlenecks
- **Blocking Async Runtime:** Fungsi `scan_mods` di Rust menggunakan `std::fs` (blocking I/O) dan `WalkDir` (synchronous) di dalam `async fn`. Ini dapat memblokir thread pool Tokio dan membuat UI freeze saat scanning direktori besar. Seharusnya menggunakan `tokio::fs` atau menjalankannya di `spawn_blocking`.

### Scalability Concerns
- **State Management:** Menggunakan SolidJS Store tunggal yang besar (monolith) akan menyulitkan scaling fitur di masa depan.
- **Manual Dependency Injection:** Frontend logic sangat *coupled* dengan `tauri.ts` secara langsung, menyulitkan unit testing komponen.

### Architecture Improvements
- **Service Layer Pattern:** Implementasi service layer di frontend untuk abstraksi API call, memudahkan mocking saat test.
- **Backend Modularization:** `src-tauri` adalah binary crate. Sebaiknya logika inti dipisah ke library crate (`lib.rs`) agar bisa di-test secara independen dari Tauri context.

## 4. Developer Experience & Documentation
### API Design Issues
- Ketidakkonsistenan parameter API antara Frontend dan Backend adalah isu DX terbesar saat ini.
- Error messages dari backend belum terstandarisasi (mix antara string dan custom Error enum).

### Testing Gaps
- **Test Runner Broken:** `npm run test` gagal karena `vitest: not found`. Kemungkinan masalah instalasi atau path di `package.json`.
- **Zero Integration Tests:** Tidak ada tes integrasi yang memverifikasi alur dari Frontend ke Backend.
- **Backend Tests:** Unit test backend minim/tidak terekspos karena struktur binary crate.

### Documentation Quality
- **Missing Docs:** `CONTRIBUTING.md` direferensikan di README tapi file tidak ada.
- **Setup Guide:** `DEVELOPMENT.md` cukup membantu, tapi perlu update terkait setup linter dan test yang benar.

## Metrics Summary
- **Security:** 2 vulnerabilities (0 Critical, 2 High via npm audit), 3 Critical Configuration Risks.
- **Quality:** N/A code coverage (Test runner broken), High complexity in `stores.ts`.
- **Performance:** Potential UI freeze due to blocking I/O in backend.
- **DX:** 0% API documentation coverage (Swagger/OpenAPI tidak ada untuk Tauri commands), Testing suite non-functional.
