# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif

Audit ini mengungkapkan fondasi teknologi yang modern (Tauri v2, Rust, SolidJS) namun memiliki **celah keamanan kritis** pada konfigurasi dan validasi input. Struktur kode frontend terpusat pada satu file ("God Object") yang menghambat skalabilitas.

- [x] **Top 3 Temuan Kritis:**
    1.  **Tauri Security Misconfiguration:** `tauri.conf.json` memberikan akses file sistem penuh (`fs: ["**"]`) dan CSP dinonaktifkan (`csp: null`), membuka celah RCE (Remote Code Execution) jika XSS terjadi.
    2.  **Backend Input Validation:** `scan_mods` dan `install_mod` di Rust rentan terhadap *Path Traversal* dan *SSRF* karena mempercayai input frontend mentah tanpa sanitasi.
    3.  **State Management Monolith:** `src/stores/stores.ts` mencampuradukkan *domain logic* (Mods, Profiles, Settings, UI), membuatnya sulit diuji dan dirawat.

- [x] **Overall Health Score:**
    - **Security:** 4/10 (Kritis - Perlu perbaikan segera)
    - **Quality:** 6/10 (Baik secara sintaks, struktural perlu refactor)
    - **Performance:** 8/10 (Stack teknologi sangat efisien)
    - **DX/Docs:** 5/10 (Kurang testing backend & dokumentasi kontributor)

- [x] **Timeline Estimasi Fix:** 3-5 Hari untuk prioritas kritis (Keamanan).

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
1.  **Tauri Configuration Voids:**
    -   **File:** `src-tauri/tauri.conf.json`
    -   **Isu:** Scope `fs` diatur ke `["**"]` (akses semua file). `shell` scope `open: true` (unrestricted). `csp: null`.
    -   **Dampak:** Jika penyerang berhasil menyisipkan script (XSS) via deskripsi mod yang berbahaya, mereka dapat membaca/menulis file apa saja di sistem pengguna atau menjalankan program eksternal.
    -   **CVSS:** > 9.0 (Critical)

2.  **Path Traversal pada `scan_mods`:**
    -   **File:** `src-tauri/src/commands/mod_operations.rs`
    -   **Isu:** Fungsi menerima `repository_path` string dari frontend dan langsung menggunakannya.
    -   **Attack Vector:** Input `../../windows/system32` bisa mengekspos file sistem sensitif.

3.  **SSRF & Missing Integrity Check pada `install_mod`:**
    -   **File:** `src-tauri/src/commands/mod_operations.rs`
    -   **Isu:** Fungsi mengunduh file dari `url` sembarang. Checksum verification (`verify_checksum`) dilewati (passed `None`) pada instalasi rekursif/paralel.
    -   **Dampak:** Modifikasi file di tengah jalan (MITM) atau instalasi file berbahaya dari server pihak ketiga.

### Medium Priority Issues
1.  **Unsafe Unwrap Usage:**
    -   **File:** `src-tauri/src/commands/mod_operations.rs`
    -   **Isu:** Penggunaan `.unwrap()` pada `path.file_name()` dan parsing JSON.
    -   **Dampak:** Aplikasi backend *panic* (crash) jika menemui nama file aneh atau manifest rusak, menyebabkan DoS lokal.

### Low Priority Issues
1.  **Symlink Creation on Windows:**
    -   **File:** `src-tauri/src/commands/mod_operations.rs`
    -   **Isu:** Fallback `link_dir_contents` mungkin gagal jika permission tidak cukup, tanpa pesan error yang user-friendly ke frontend.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`):**
    -   File ini (327 baris) mengelola `modStore`, `profileStore`, `settingsStore`, dan `uiStore`.
    -   Melanggar *Single Responsibility Principle*. Perubahan pada fitur profil berisiko memecahkan fitur settings.

2.  **Mixed Concerns di Backend:**
    -   `mod_operations.rs` mencampur logic HTTP request, File I/O, Database Operations, dan JSON parsing dalam satu file.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `stores.ts` menjadi `stores/mods.ts`, `stores/profiles.ts`, dll. Gunakan Context API atau sinyal terpisah jika perlu komunikasi antar store.
2.  **Service Layer Pattern (Rust):** Ekstrak logika bisnis (seperti install mod) ke `src-tauri/src/services/mod_service.rs`, biarkan `commands` hanya menjadi *interface* antara Frontend dan Backend.

### Style & Consistency Issues
-   **Missing Backend Tests:** Tidak ada folder `src-tauri/tests`. Logic kritikal seperti instalasi mod tidak memiliki *unit test* atau *integration test*.
-   **Linting:** Konfigurasi ESLint ada, namun perlu ditegakkan (strict mode).

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
-   **Synchronous File I/O in Async Context:** Meskipun menggunakan `tokio`, penggunaan `std::fs` (blocking) di dalam loop `scan_mods` (via `WalkDir`) dapat memblokir thread eksekusi utama Tauri jika repositori mod sangat besar.

### Scalability Concerns
-   **Database Locking:** Penggunaan `Arc<Mutex<Connection>>` untuk SQLite adalah standar, namun jika operasi tulis menjadi intensif (bulk update 100+ mods), mutex ini akan menjadi bottleneck.

### Architecture Improvements
-   **Dependency Injection:** Gunakan `State` management Tauri lebih efektif untuk menyuntikkan konfigurasi atau service yang bisa di-mock saat testing.

---

## 4. Developer Experience & Documentation

### API Design Issues
-   **Inconsistent Error Handling:** Frontend hanya menangkap error dan menaruhnya di state `error`. Backend mengembalikan string error generik via `AppError` custom string. Sebaiknya gunakan error code yang terstruktur.

### Testing Gaps
-   **Frontend:** Hanya `stores.test.ts`. Komponen UI tidak di-test.
-   **Backend:** **NOL** tests. Ini sangat berisiko untuk aplikasi yang melakukan operasi file sistem destruktif.

### Documentation Quality
-   **Missing Files:** `CONTRIBUTING.md` direferensikan di README tapi tidak ada filenya.
-   **README:** Cukup baik untuk pengguna akhir, tapi kurang detail untuk arsitektur internal pengembang.

---

## Metrics Summary
- **Security:** 3 Critical Vulnerabilities (Config & Input Validation)
- **Quality:** 1 Major God Object, 0 Backend Tests
- **Performance:** Bundle size TBD (Vite/Rollup), Rust backend efficient.
- **DX:** 0% Backend Test Coverage, 50% Docs Coverage (Missing Contributing guide).
