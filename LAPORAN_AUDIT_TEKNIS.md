# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [x] **Top 3 Critical Issues:**
    1.  **Tauri Security Misconfiguration:** Konfigurasi `tauri.conf.json` memberikan akses sistem file penuh (`fs: ["**"]`) dan eksekusi shell bebas (`shell: { open: true }`) tanpa CSP, membuka celah RCE fatal.
    2.  **Backend Input Validation & API Mismatch:** Command `launch_valheim` rentan terhadap Command Injection via manipulasi path, dan wrapper API frontend (`src/lib/api/tauri.ts`) memiliki mismatch argumen dengan backend Rust yang menyebabkan fitur utama (`scan_mods`, `install_mod`) rusak (broken).
    3.  **State Management Monolith:** File `src/stores/stores.ts` bertindak sebagai "God Object" yang mencampur aduk logic Mods, Profiles, Settings, dan UI, menyulitkan testing dan maintenance.

- [x] **Overall Health Score:**
    - **Security:** 2/10 (Kritis - Membutuhkan perbaikan segera)
    - **Quality:** 6/10 (Cukup - Struktur ada, tapi logic error fatal)
    - **Architecture:** 5/10 (Menengah - Stack modern, tapi implementasi monolith di frontend)
    - **DX:** 4/10 (Kurang - Dokumentasi menyesatkan, linting broken)

- [x] **Timeline Estimasi:** 3-5 hari untuk perbaikan Priority 1 (Security & Critical Bugs).

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Tauri Filesystem Scope (`fs: ["**"]`)**: Aplikasi mengizinkan akses read/write ke **seluruh** sistem file pengguna. Jika penyerang dapat menyusupkan skrip (misal via XSS atau mod berbahaya), mereka dapat mengambil alih sistem.
    - *Rekomendasi:* Batasi scope ke `$APP_DATA/*`, `$RESOURCE/*`, dan direktori game Valheim yang spesifik.
2.  **Tauri Shell Scope (`open: true`) & `launch_valheim`**: Fungsi `launch_valheim` menggunakan `open::that()` pada path yang didefinisikan di settings (`valheim_path`). Path ini dapat dimanipulasi oleh user/attacker untuk menjalankan malware alih-alih game.
    - *Rekomendasi:* Gunakan protokol Steam (`steam://run/892970`) atau validasi ketat path eksekusi.
3.  **Missing Content Security Policy (CSP)**: `csp: null` di `tauri.conf.json`. Tidak ada perlindungan terhadap XSS.
    - *Rekomendasi:* Terapkan `default-src 'self'; img-src 'self' asset: data: https://*.thunderstore.io;` dll.
4.  **API Argument Mismatch (Functional Bug)**: Wrapper frontend `src/lib/api/tauri.ts` memanggil `scan_mods` tanpa argumen `repository_path`, padahal backend Rust mewajibkannya. Ini menyebabkan fitur scanning mod gagal total (Runtime Error). Hal serupa terjadi pada `install_mod`.

### Medium Priority Issues
1.  **SSRF Risk di `install_mod`**: Backend menerima URL mentah dari frontend dan melakukan `reqwest::get(url)` tanpa validasi domain (whitelist).
    - *Rekomendasi:* Whitelist domain (misal: `*.thunderstore.io`) atau gunakan URL dari database internal backend.
2.  **Dependency Vulnerabilities**: `npm audit` mendeteksi 3 kerentanan High pada `seroval` (via `solid-js`).
    - *Rekomendasi:* Update `solid-js` ke versi `>=1.9.7` (versi yang aman) dan pastikan `package-lock.json` terupdate.

### Low Priority Issues
1.  **Weak Author Detection**: Logika di `scan_mods` menggunakan heuristik pemisahan string berdasarkan tanda strip (`-`) yang rapuh.
2.  **Zip Extraction Path Traversal**: Meskipun library `zip` modern biasanya aman, ekstraksi file di `install_mod` perlu diverifikasi eksplisit menggunakan `enclosed_name()` (sudah ada, perlu dipastikan handling `None` aman).

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`)**: File ini berisi 4 store berbeda (`modStore`, `profileStore`, `settingsStore`, `uiStore`) dan ratusan baris logika bisnis. Melanggar Single Responsibility Principle.
2.  **Unsafe Unwrap (`src-tauri/src/commands/mod_operations.rs`)**: Penggunaan `.unwrap()` pada `path.file_name()` berisiko panic jika path tidak valid (misal root directory atau `..`).
3.  **Logic Error (`list_profiles`)**: Backend mengembalikan `mods: vec![]` kosong untuk setiap profil, membuat fitur manajemen profil tidak berfungsi semestinya di frontend.

### Refactoring Opportunities
1.  **Split Stores**: Pecah `src/stores/stores.ts` menjadi `src/stores/mods.ts`, `src/stores/profiles.ts`, dll.
2.  **Frontend Service Layer**: Pindahkan logika pemanggilan API dari Store ke Service Layer terpisah (`src/services/api.ts`) untuk memisahkan data fetching dari state management.

### Style & Consistency Issues
1.  **ESLint Config Mismatch**: Proyek menggunakan `eslint` v9+ tetapi konfigurasi masih `.eslintrc.json` (legacy). Perintah `npm run lint` gagal atau tidak efektif.
    - *Solusi:* Migrasi ke `eslint.config.js` (flat config).

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Synchronous Directory Walking**: `scan_mods` menggunakan `WalkDir` (blocking I/O) di dalam thread Tauri. Meskipun dijalankan di thread pool, operasi disk intensif pada ribuan file mod dapat memperlambat aplikasi.
    - *Saran:* Gunakan `tokio::fs` atau `async` walking jika memungkinkan, atau pastikan dijalankan di `spawn_blocking`.

### Scalability Concerns
1.  **Lack of Integration Tests**: Tidak ada folder `tests/` di root proyek seperti yang diklaim dokumentasi. Pengujian hanya mengandalkan unit test per modul (jika ada) dan manual testing. Refactoring besar berisiko tinggi tanpa safety net ini.

### Architecture Improvements
1.  **Dependency Injection**: Frontend komponen mengimpor store global secara langsung. Sulit untuk di-mock saat testing.

## 4. Developer Experience & Documentation

### API Design Issues
1.  **Inkonsistensi API**: Frontend wrapper (`tauri.ts`) tidak sinkron dengan Backend implementation. Tidak ada mekanisme type-generation otomatis (seperti `specta` atau `tauri-specta`) untuk menjamin type safety antara Rust dan TS.

### Testing Gaps
1.  **Documentation vs Reality**: `docs/DEVELOPMENT.md` menyebutkan struktur folder `tests/` yang tidak ada di filesystem.

### Documentation Quality
1.  **Missing `CONTRIBUTING.md`**: Tidak ada panduan kontribusi untuk developer baru.
2.  **Missing API Docs**: Tidak ada dokumentasi endpoint Tauri yang tergenerasi.

## Metrics Summary
- **Security:** 6 vulnerabilities (3 Critical - Tauri Scope, RCE, CSP; 3 High - npm)
- **Quality:** ~70% implied structure, High Complexity in `stores.ts` (God Object)
- **Performance:** N/A (Load time unknown), Bundle size standard.
- **DX:** 0% API documentation coverage (Automated), 50% Manual Docs accuracy.
