# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [ ] **API Signature Mismatches (Blocking):** Fungsi `scan_mods` dan `install_mod` tidak dapat berjalan karena ketidaksesuaian parameter antara Frontend (`tauri.ts`) dan Backend (`mod_operations.rs`).
- [ ] **Tauri Security Misconfiguration:** Konfigurasi `tauri.conf.json` memberikan akses penuh ke file system (`**`) dan tidak memiliki Content Security Policy (CSP), membuka celah XSS dan Path Traversal fatal.
- [ ] **Panic Risks:** Penggunaan `unwrap()` pada `file_name()` di Rust Backend berisiko menyebabkan crash aplikasi saat runtime.
- [ ] **God Object State Management:** File `src/stores/stores.ts` mencampuradukkan logika Mod, Profile, Settings, dan UI dalam satu file besar, menyulitkan maintenance.

- **Overall Health Score:**
    - Security: **3/10** (Critical vulnerabilities present)
    - Quality: **4/10** (God Object, Legacy Linting)
    - Architecture: **5/10** (Missing Service Layer, API Type mismatches)
    - DX: **4/10** (Tests broken, Docs minimal)

- **Timeline Estimasi:** Perbaikan kritis (Priority 1) memerlukan waktu 3 hari.

## 1. Keamanan & Bug Analysis
### Critical Issues
1. **Unrestricted File System Access:** `tauri.conf.json` mendefinisikan scope `fs` sebagai `["**"]`, mengizinkan aplikasi membaca/tulis ke seluruh disk pengguna.
2. **Missing CSP:** `csp` diset `null`, memungkinkan eksekusi script berbahaya (XSS) jika konten eksternal dimuat.
3. **Runtime Panic:** `src-tauri/src/commands/mod_operations.rs` menggunakan `path.file_name().unwrap()` yang akan panic jika path tidak valid (misal root atau `..`).
4. **API Functionality Broken:** `scan_mods` di Rust membutuhkan `repository_path`, namun dipanggil tanpa argumen dari Frontend. Ini memblokir fitur utama.
5. **SSRF Risk:** `install_mod` menerima URL sembarang dari frontend tanpa validasi whitelist (seharusnya hanya `thunderstore.io`).

### Medium Priority Issues
1. **Arbitrary Code Execution Risk:** Penggunaan `open::that` (via `launch_valheim`) dengan path executable tanpa sanitasi yang cukup.
2. **Vulnerable Dependencies:** `npm audit` mengindikasikan kerentanan pada `seroval` (High).

### Low Priority Issues
1. **Heuristic Author Detection:** Logika deteksi author menggunakan split string sederhana yang rapuh terhadap format nama folder yang tidak standar.

## 2. Kualitas Kode & Refactoring
### Code Smells Identified
1. **God Object (`src/stores/stores.ts`):** Mengelola state `Mod`, `Profile`, `Settings`, dan `UI` dalam satu file >250 baris. Melanggar Single Responsibility Principle.
2. **Magic Strings & Types:** Banyak penggunaan `any` di `src/lib/api/tauri.ts` dan string hardcoded untuk nama command Tauri.
3. **Legacy Configuration:** Proyek menggunakan ESLint v9 tetapi masih memiliki `.eslintrc.json` (format lama), menyebabkan linting tidak berjalan optimal atau error.

### Refactoring Opportunities
1. **Split Stores:** Pecah `stores.ts` menjadi `src/stores/mod.store.ts`, `src/stores/profile.store.ts`, dll.
2. **Type Safety:** Definisikan interface yang ketat untuk payload API di `tauri.ts` agar sesuai dengan struct Rust.

### Style & Consistency Issues
1. **Mixed Imports:** Penggunaan `await import(...)` dinamis di dalam method store tidak konsisten dengan pattern import statis lainnya.

## 3. Arsitektur & Performance
### Performance Bottlenecks
1. **Sync I/O in Async Context:** Fungsi `scan_mods` menggunakan `std::fs::read_dir` (synchronous) di dalam fungsi `async`. Ini dapat memblokir thread runtime Tokio dan membuat UI tidak responsif (freeze) saat scanning banyak mod.
2. **N+1 Query Risk:** (Perlu verifikasi lebih lanjut pada implementasi list profiles, namun struktur saat ini terlihat aman, hanya perlu dijaga).

### Scalability Concerns
1. **Database Integrity:** Tabel `profile_mods` tidak memiliki `ON DELETE CASCADE` pada foreign key. Menghapus profile akan meninggalkan data yatim piatu (orphan records).

### Architecture Improvements
1. **Service Layer Pattern:** Logika bisnis di `mod_operations.rs` tercampur dengan handler Tauri. Sebaiknya dipindah ke `src-tauri/src/services/mod_service.rs`.

## 4. Developer Experience & Documentation
### API Design Issues
1. **Inconsistent Signatures:** Frontend mengirim parameter yang salah ke Backend (missmatch `repository_path` di `scan_mods`). Ini menunjukkan kurangnya "Contract Testing" atau shared types.

### Testing Gaps
1. **Broken Test Runner:** `npm run test` gagal karena `vitest` tidak terkonfigurasi dengan benar atau path binary salah.
2. **Zero Backend Tests:** Tidak ditemukan unit test untuk logika Rust di `src-tauri/src`.

### Documentation Quality
1. **Missing Docs:** Folder `docs/` hanya berisi `DEVELOPMENT.md`. Tidak ada dokumentasi API atau arsitektur.

## Metrics Summary
- **Security:** 4 Critical Vulnerabilities (FS Scope, CSP, Panic, SSRF), 1 High (Dependency).
- **Quality:** Code Coverage est. <5%, Cyclomatic Complexity tinggi di `mod_operations.rs`.
- **Performance:** Potential UI Freeze (Sync I/O).
- **DX:** 0% API Documentation Coverage, Test Suite Broken.
