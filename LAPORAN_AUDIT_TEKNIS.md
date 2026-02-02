# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis ini dilakukan terhadap proyek Deftheim v2.0.0 (SolidJS + Tauri + Rust) untuk mengevaluasi kesehatan kode, keamanan, arsitektur, dan pengalaman pengembang.

**Temuan Utama:**
1.  **Critical Blocker:** Ketidakcocokan signatur API pada `scan_mods` menyebabkan fitur utama pemindaian mod gagal total (Frontend mengirim 0 argumen, Backend menunggu 1).
2.  **Security Risk:** Konfigurasi keamanan Tauri (`tauri.conf.json`) sangat permisif (`fs: ["**"]`, `csp: null`, `shell: open`), membuka celah RCE dan akses sistem file tak terbatas.
3.  **Vulnerable Dependencies:** Ditemukan kerentanan tingkat Tinggi pada `seroval` (dependensi `solid-js`) yang memungkinkan DoS dan RCE.
4.  **Stability Risk:** Penggunaan `.unwrap()` pada backend (`mod_operations.rs`) berisiko menyebabkan aplikasi *panic* (crash) saat memproses path file tertentu.
5.  **Broken DX:** Perintah `npm run test` gagal dijalankan (`vitest: not found`), dan dokumentasi pengujian tidak sesuai dengan struktur proyek aktual.

**Overall Health Score:**
- **Security:** 3/10 (Kritis)
- **Quality:** 4/10 (Perlu Perhatian)
- **Architecture:** 6/10 (Cukup)
- **DX:** 5/10 (Perlu Perbaikan)

**Timeline Estimasi Perbaikan Critical:** 3-5 Hari Kerja.

---

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Tauri Security Misconfiguration** (`tauri.conf.json`):
    -   `fs.scope: ["**"]`: Mengizinkan akses baca/tulis ke **seluruh** file sistem pengguna. Seharusnya dibatasi ke `$APP_DATA` atau folder spesifik.
    -   `app.security.csp: null`: Tidak ada Content Security Policy, rentan terhadap XSS.
    -   `shell.open: true`: Mengizinkan eksekusi file/URL sembarang tanpa validasi.
2.  **Vulnerable Dependency (`seroval`)**:
    -   5 kerentanan terdeteksi (High Severity) termasuk RCE dan DoS. `solid-js` versi saat ini bergantung pada versi `seroval` yang rentan.
3.  **API Signature Mismatch & Logic Bug (`scan_mods`)**:
    -   **Bug:** Frontend `scanMods()` tidak mengirim argumen, sedangkan backend Rust `scan_mods(repository_path: String)` mewajibkan satu argumen. Ini akan selalu gagal.
    -   **Panic Risk:** Baris `path.file_name().unwrap()` di `src-tauri/src/commands/mod_operations.rs` akan menyebabkan *panic* jika path diakhiri dengan `..`.
4.  **Path Traversal Risk (`scan_mods`)**:
    -   Fungsi `scan_mods` menerima path mentah dari frontend tanpa validasi apakah path tersebut berada dalam direktori yang diizinkan (White-listing directory).

### Medium Priority Issues
1.  **SSRF Risk (`install_mod`)**:
    -   Fungsi `install_mod` mengambil URL langsung dari input pengguna dan melakukan `reqwest::get(url)` tanpa memvalidasi domain (misal: harus dari `cdn.thunderstore.io`).
2.  **Hardcoded Secrets/Config**:
    -   Beberapa konfigurasi navigasi dan path tampaknya di-hardcode di komponen UI (`Sidebar.tsx`) alih-alih menggunakan file konfigurasi terpusat.

### Low Priority Issues
1.  **Missing Error Handling in Frontend**:
    -   Banyak pemanggilan `invoke` tidak memiliki penanganan error yang spesifik di level UI, hanya logging ke console.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`)**:
    -   Satu file `stores.ts` berisi definisi `ModInfo`, `Profile`, `AppSettings`, `UIState` dan 4 store terpisah (`modStore`, `profileStore`, `settingsStore`, `uiStore`).
    -   **Dampak:** Sulit dipelihara, rawan konflik merge, dan melanggar prinsip Single Responsibility.
2.  **Linting Configuration Mismatch**:
    -   Proyek menggunakan ESLint v9+ (di `package.json`) tetapi masih menggunakan file konfigurasi legacy `.eslintrc.json`. Ini menyebabkan `npm run lint` berpotensi error atau tidak berjalan sesuai standar baru (Flat Config).

### Refactoring Opportunities
1.  **Split Stores**:
    -   Pecah `stores.ts` menjadi `src/stores/mod.store.ts`, `src/stores/profile.store.ts`, dll.
2.  **Centralize Types**:
    -   Pindahkan interface (`ModInfo`, `Profile`) ke `src/types/` atau `src/models/` agar bisa di-share antar komponen tanpa mengimpor store.

### Style & Consistency Issues
1.  **Mixed API Patterns**:
    -   Beberapa logika bisnis ada di komponen, beberapa di `src/lib/api`. Sebaiknya semua logika Tauri *invoke* dibungkus rapi dalam service layer.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Sync Directory Traversal in Async Context**:
    -   Fungsi `scan_mods` menggunakan `std::fs::read_dir` (blocking I/O) di dalam fungsi `async`. Seharusnya menggunakan `tokio::fs` atau menjalankannya di thread pool terpisah (`spawn_blocking`) untuk menghindari pemblokiran event loop Tauri.
2.  **Recursive Sequential Install**:
    -   Fungsi `install_mod_recursive_sequential` melakukan download dependensi satu per satu. Ini lambat untuk modpack besar. (Sudah ada upaya `install_mod_with_deps_parallel` tapi belum menjadi default/terintegrasi penuh).

### Scalability Concerns
1.  **Missing `src/config`**:
    -   Tidak ada manajemen konfigurasi terpusat untuk frontend. Perubahan URL API atau struktur menu memerlukan perubahan di banyak file komponen.

### Architecture Improvements
1.  **Backend Modularization**:
    -   Backend Tauri saat ini sudah cukup modular (`commands/`), namun logika bisnis dan akses DB masih bercampur di dalam command handler. Sebaiknya dipisahkan ke `services/` dan `repositories/` yang murni Rust (tanpa dependensi Tauri State langsung) untuk memudahkan testing.

---

## 4. Developer Experience & Documentation

### API Design Issues
1.  **Inconsistent Signatures**:
    -   Ketidaksesuaian antara definisi TypeScript (`src/lib/api/tauri.ts`) dan Rust Command (`src-tauri/src/commands/*.rs`) menunjukkan kurangnya sinkronisasi atau code generation (seperti `tauri-specta`) yang otomatis.

### Testing Gaps
1.  **Broken Test Environment**:
    -   Perintah `npm run test` gagal dengan error `vitest: not found`.
    -   Direktori `tests/` yang disebutkan di dokumentasi (`docs/DEVELOPMENT.md`) **tidak ada** di file sistem.
    -   Tidak ada Integration Test untuk backend Rust.
2.  **Low Coverage**:
    -   Hampir tidak ada unit test yang berjalan untuk logika bisnis kritis (scan mod, install mod).

### Documentation Quality
1.  **Outdated Documentation**:
    -   `docs/DEVELOPMENT.md` menjelaskan struktur folder testing yang tidak eksis. Ini membingungkan developer baru.
    -   Instruksi setup testing tidak valid.

---

## Metrics Summary
- **Security:** 5 High Vulnerabilities (Seroval), 3 Critical Misconfigurations (Tauri Config)
- **Quality:** 0% Code Coverage (Tests Broken), 1 God Object (>200 LOC mixed responsibilities)
- **Performance:** N/A (Load time belum diukur, tapi blocking I/O terdeteksi)
- **DX:** 50% API Documentation Accuracy (Mismatch found), Test Command Broken
