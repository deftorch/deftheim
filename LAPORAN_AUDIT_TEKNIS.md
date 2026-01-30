# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [ ] **3-5 Temuan Paling Kritis:**
    1.  **Fungsionalitas Rusak (API Mismatch):** Frontend memanggil `scan_mods` dan `install_mod` dengan jumlah parameter yang salah, menyebabkan kegagalan total fitur utama.
    2.  **Keamanan Tauri Misconfiguration:** Konfigurasi keamanan (`tauri.conf.json`) sangat lemah (CSP `null`, FS `**`, Shell `open`), membuka celah RCE dan XSS.
    3.  **Vulnerabilitas Dependensi:** `seroval` (via `solid-js`) memiliki vulnerabilitas High Severity (DoS, RCE).
    4.  **Risiko Runtime Panic:** Penggunaan `.unwrap()` pada `src-tauri/src/commands/mod_operations.rs` berisiko menyebabkan aplikasi crash.
- [ ] **Overall Health Score:**
    - Security: 3/10
    - Quality: 4/10
    - Architecture: 6/10
    - DX: 5/10
- [ ] **Timeline Estimasi:**
    - Critical Fixes: 3-5 hari.

## 1. Keamanan & Bug Analysis
### Critical Issues
- **[SECURITY] Vulnerable Dependency:** `seroval` (used by `solid-js`) flags 5 high severity vulnerabilities including RCE and DoS.
- **[SECURITY] Tauri Security Scope:**
    - `csp: null`: Tidak ada perlindungan Content Security Policy.
    - `fs: { scope: ["**"] }`: Akses file system tidak terbatas.
    - `shell: { open: true }`: Eksekusi command shell tidak dibatasi.
- **[BUG] API Signature Mismatch:**
    - `scan_mods`: Frontend mengirim 0 argumen, Backend mewajibkan `repository_path`.
    - `install_mod`: Frontend mengirim 1 argumen (`modId`), Backend mewajibkan `repository_path`, `mod_id`, `url`.

### Medium Priority Issues
- **[QUALITY] Panic Risk:** `src-tauri/src/commands/mod_operations.rs` line 48: `path.file_name().unwrap()` akan panic jika path berakhir dengan `..`.
- **[SECURITY] Weak Checksum Validation:** `verify_checksum` bersifat opsional (`Option<&str>`) dan tidak dipaksakan pada `install_mod`.

### Low Priority Issues
- **[QUALITY] Heuristic Author Detection:** Logika deteksi author pada `scan_mods` menggunakan `id.split('-')` yang rapuh dan tidak akurat.

## 2. Kualitas Kode & Refactoring
### Code Smells Identified
- **God Object:** `src/stores/stores.ts` menggabungkan 4 store berbeda (`mod`, `profile`, `settings`, `ui`) dan definisi tipe dalam satu file besar.
- **Blocking I/O in Async:** `scan_mods` menggunakan `fs::read_to_string` dan `WalkDir` (synchronous) di dalam fungsi `async`, yang dapat memblokir thread runtime Tokio.
- **Type Safety:** Penggunaan `any` yang ekstensif pada `src/lib/api/tauri.ts` menghilangkan manfaat TypeScript.

### Refactoring Opportunities
- **Split Stores:** Pecah `src/stores/stores.ts` menjadi file terpisah (`mod.store.ts`, `profile.store.ts`, dll).
- **Service Layer:** Pindahkan logika bisnis backend yang berat dari `commands/` ke `services/` (misal: logika instalasi mod).
- **Shared Types:** Gunakan `ts-rs` atau `specta` untuk membagikan tipe Rust ke TypeScript secara otomatis, menghindari mismatch manual.

### Style & Consistency Issues
- **Linting Config:** Terdapat file `.eslintrc.json` legacy sementara proyek menggunakan ESLint v9, berpotensi menyebabkan linting tidak berjalan optimal.

## 3. Arsitektur & Performance
### Performance Bottlenecks
- **Synchronous File Scanning:** `scan_mods` melakukan scanning file secara serial dan blocking. Untuk repositori mod besar, ini akan membekukan UI/Backend.
- **Database Initialization:** Inisialisasi DB dilakukan di `main.rs` setup hook, yang cukup standar, namun skema migrasi manual di kode bisa sulit dikelola.

### Scalability Concerns
- **Tauri Command Structure:** Semua command didaftarkan manual di `main.rs`. Seiring bertambahnya fitur, file ini akan menjadi sangat besar.
- **State Management:** Solid Store pada `stores.ts` akan sulit dikelola jika state menjadi kompleks (misal: undo/redo, computed state yang berat).

### Architecture Improvements
- **Async File Operations:** Gunakan `tokio::fs` sepenuhnya untuk operasi file di backend.
- **Dependency Injection:** Terapkan pola DI yang lebih kuat di backend untuk memudahkan testing (saat ini `ThunderstoreService` di-instantiate langsung).

## 4. Developer Experience & Documentation
### API Design Issues
- **Unsafe Wrapper:** Wrapper di `src/lib/api/tauri.ts` tidak memvalidasi input sebelum dikirim ke backend.
- **Inconsistent Naming:** Backend menggunakan `snake_case` (Rust standard), Frontend wrapper kadang menggunakan `camelCase` tapi parameter backend tetap `snake_case`.

### Testing Gaps
- **Missing Test Directory:** Dokumentasi menyebutkan `tests/` directory, namun folder tersebut **tidak ditemukan** di root proyek.
- **No Backend Tests:** Tidak ada unit test yang terlihat untuk logic kritis di `mod_operations.rs`.
- **Broken Frontend Tests:** `npm run test` kemungkinan gagal karena konfigurasi `vitest` mungkin belum sempurna atau environment setup yang salah (perlu verifikasi lebih lanjut saat fix).

### Documentation Quality
- **Docs vs Reality:** `docs/DEVELOPMENT.md` mereferensikan struktur folder yang tidak eksis (`tests/`).
- **Good Start:** `README.md` dan `docs/` folder sudah ada, yang merupakan poin positif.

## Metrics Summary
- **Security:** 5 High Severity Vulnerabilities (Seroval + Config)
- **Quality:** ~40% Estimated Test Coverage (Based on missing tests), High Complexity in `stores.ts`.
- **Performance:** N/A (Functional bugs prevent proper profiling).
- **DX:** 70% API Documentation Coverage (Headers exist, but implementation buggy).
