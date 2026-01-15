# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [x] **Tauri Security Misconfiguration**: Konfigurasi `fs` scope yang terlalu luas (`"**"`) dan CSP yang dimatikan (`null`) membuka celah keamanan kritikal (RCE & XSS).
- [x] **Backend Input Validation**: Fungsi `scan_mods` dan `install_mod` tidak memvalidasi input path dan URL, menyebabkan kerentanan Path Traversal dan SSRF.
- [x] **State Management Monolith**: Frontend state terpusat dalam satu file (`stores.ts`), menyulitkan maintenance dan testing.
- [ ] **Overall Health Score**:
  - Security: 4/10 (Critical Risks Found)
  - Quality: 6/10 (Blocking I/O in Async, Unwraps)
  - Performance: 7/10 (Generally efficient, but blocking I/O issues)
  - DX: 6/10 (Missing docs, centralized state)
- [ ] **Timeline Estimasi**: Perbaikan kritikal (Security) membutuhkan waktu 1-3 hari. Refactoring fondasi membutuhkan 1-2 minggu.

## 1. Keamanan & Bug Analysis
### Critical Issues
1.  **Insecure Tauri Configuration (`tauri.conf.json`)**:
    -   `fs` plugin scope di-set ke `["**"]`, mengizinkan frontend membaca/menulis *seluruh* file di komputer pengguna.
    -   `csp` (Content Security Policy) di-set ke `null`, menghilangkan proteksi terhadap XSS.
    -   `shell` scope `open: true` mengizinkan eksekusi perintah/URL arbitrer.
2.  **Path Traversal pada `scan_mods` (`src-tauri/src/commands/mod_operations.rs`)**:
    -   Parameter `repository_path` dari frontend digunakan langsung tanpa sanitasi. Penyerang dapat mengirim path seperti `../../` untuk memindai direktori sensitif.
3.  **SSRF pada `install_mod`**:
    -   Parameter `url` diterima mentah-mentah dan dipassing ke `reqwest::get`. Penyerang bisa melakukan request ke internal network atau skema file lokal.

### Medium Priority Issues
1.  **Unsafe `unwrap()` Usage**:
    -   Ditemukan penggunaan `.unwrap()` pada `src-tauri/src/commands/mod_operations.rs` (baris 48, 55). Jika file system mengembalikan error tak terduga (misal path ends in `..`), aplikasi akan panic (Crash).
2.  **Race Conditions**:
    -   Instalasi mod konkuren (`install_mod_with_deps_parallel`) mungkin mengalami race condition saat membuat direktori jika mod yang sama diinstall bersamaan.

### Low Priority Issues
1.  **Missing Checksum Validation enforcement**:
    -   Meskipun `verify_checksum` ada, penggunaannya opsional di beberapa path code.

## 2. Kualitas Kode & Refactoring
### Code Smells Identified
1.  **Blocking I/O in Async Function**:
    -   Fungsi `scan_mods` (async) menggunakan `std::fs::read_dir` dan `walkdir::WalkDir` yang bersifat *blocking*. Ini akan memblokir thread async runtime Tauri, menyebabkan UI freeze jika operasi file memakan waktu lama.
2.  **God Object (`src/stores/stores.ts`)**:
    -   File ini (280+ baris) menggabungkan logic untuk Mods, Profiles, Settings, dan UI. Melanggar Single Responsibility Principle.

### Refactoring Opportunities
1.  **Split Stores**: Pecah `stores.ts` menjadi `stores/modStore.ts`, `stores/profileStore.ts`, dll.
2.  **Async File Operations**: Ganti `std::fs` dengan `tokio::fs` atau bungkus operasi blocking dengan `tauri::async_runtime::spawn_blocking`.
3.  **Error Handling**: Ganti `unwrap()` dengan `match` atau `?` operator (Result propagation) untuk mencegah panic.

### Style & Consistency Issues
1.  **No Explicit Test Folder**: Struktur folder `src-tauri` tidak memiliki folder `tests` standar atau module test inline yang terlihat jelas pada command utama.

## 3. Arsitektur & Performance
### Performance Bottlenecks
1.  **Synchronous Directory Walking**: `scan_mods` melakukan iterasi file system secara synchronous. Pada library mod yang besar, ini akan terasa lambat dan membekukan aplikasi.
2.  **Duplicate Dependency Downloads**: Logika parallel download tidak memiliki mekanisme deduplikasi request yang sedang berjalan (in-flight requests).

### Scalability Concerns
1.  **State Complexity**: Seiring bertambahnya fitur, `stores.ts` akan menjadi sangat sulit dikelola dan rentan regresi.

### Architecture Improvements
1.  **Service Layer**: Pisahkan logika bisnis (misal: install mod, scan mod) dari Store/UI logic.
2.  **Dependency Injection**: Frontend mengimport langsung `@lib/api/tauri`. Sebaiknya dibungkus dalam interface service agar mudah dimock saat testing.

## 4. Developer Experience & Documentation
### API Design Issues
1.  **Inconsistent Parameter Passing**: Frontend API wrapper kadang tidak sinkron dengan ekspektasi backend (misal parameter urutan atau tipe).

### Testing Gaps
1.  **Missing Integration Tests**: Tidak ditemukan tes integrasi yang memverifikasi alur end-to-end dari command Tauri ke database.
2.  **Unit Tests**: Tidak terlihat unit test pada file `mod_operations.rs` yang diaudit.

### Documentation Quality
1.  **Missing Contributing Guide**: File `CONTRIBUTING.md` direferensikan di `README.md` tetapi tidak ada di repositori.
2.  **API Documentation**: Tidak ada dokumentasi formal untuk command Tauri (backend API).

## Metrics Summary
- **Security**: 4 Critical Vulnerabilities (Scope, CSP, Traversal, SSRF)
- **Quality**: Low Test Coverage (0% found in audited file), High Coupling in Frontend State.
- **Performance**: Blocking I/O detected.
- **DX**: Missing critical documentation files.
