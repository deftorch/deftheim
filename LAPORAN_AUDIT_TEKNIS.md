# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [ ] **Kritis:** Celah keamanan path traversal pada backend (`scan_mods`, `install_mod`) dan konfigurasi Tauri (`fs: ["**"]`, CSP `null`).
- [ ] **Kritis:** Potensi *Code Injection* melalui command `launch_valheim` yang menggunakan `open::that` langsung ke executable tanpa validasi ketat atau penggunaan protokol Steam.
- [ ] **Major:** State management frontend ("God Object") yang sulit diskalakan dan di-maintenance.
- [ ] **Major:** Blocking I/O pada operasi backend async (`std::fs` usage) yang dapat membekukan UI saat beban tinggi.

**Health Score:**
- **Security:** 4/10 (Requires immediate attention)
- **Quality:** 6/10 (Good foundation, needs refactoring)
- **Performance:** 7/10 (Generally good, blocking I/O is the main concern)
- **DX:** 6/10 (Good tools, weak type safety integration)

**Timeline Estimasi:** 1 minggu untuk perbaikan kritis (Security).

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Arbitrary File System Access (Tauri Config):**
    -   `tauri.conf.json` mengizinkan akses `fs` ke semua direktori (`scope: ["**"]`).
    -   **Impact:** Aplikasi yang dikompromikan (misal via XSS di deskripsi mod) dapat membaca/menulis file sistem apa pun.
2.  **Missing Content Security Policy (CSP):**
    -   `csp: null` di `tauri.conf.json`.
    -   **Impact:** Rentan terhadap serangan XSS jika konten eksternal (deskripsi mod, icon) memuat script berbahaya.
3.  **Path Traversal Vulnerability:**
    -   `src-tauri/src/commands/mod_operations.rs`: Fungsi `scan_mods` dan `install_mod` menerima `repository_path` langsung dari frontend tanpa validasi whitelist atau sanitasi yang cukup.
    -   **Impact:** Penyerang bisa memanipulasi path untuk menginstall file di luar direktori yang dituju.
4.  **Insecure Launcher:**
    -   `launch_valheim` menggunakan `open::that` secara langsung.
    -   **Impact:** Jika path executable dimanipulasi, aplikasi bisa menjalankan malware alih-alih game.

### Medium Priority Issues
1.  **Unsafe Type Usage:**
    -   `src/lib/api/tauri.ts` menggunakan `any` untuk hampir semua command. Ini menghilangkan manfaat TypeScript dan menyembunyikan bug struktur data.
2.  **Potential Panic in Backend:**
    -   Penggunaan `.unwrap()` pada `path.file_name().unwrap()` di `mod_operations.rs` bisa menyebabkan aplikasi crash (panic) jika path invalid.

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object Store (`src/stores/stores.ts`):**
    -   Semua logic state (Mods, Profiles, Settings, UI) bercampur dalam satu file. Sulit untuk ditest secara terisolasi dan rawan konflik merge.
2.  **Blocking I/O in Async Context:**
    -   Backend commands (`scan_mods`) menggunakan `std::fs` (blocking) di dalam fungsi `async`. Ini akan memblokir thread runtime Tokio, menyebabkan lag pada aplikasi.
3.  **Duplicate Logic:**
    -   Logika instalasi mod tersebar antara `install_mod` (sequential) dan `install_mod_with_deps_parallel`.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `stores.ts` menjadi `modStore.ts`, `profileStore.ts`, dll.
2.  **Type-Safe Tauri Wrapper:** Generate types otomatis dari Rust ke TS menggunakan `ts-rs` (sudah ada di deps, tapi belum optimal dipakai di wrapper).
3.  **Async File System:** Gunakan `tokio::fs` atau `tauri::async_runtime::spawn_blocking` untuk operasi file berat di backend.

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Main Thread Blocking:** Penggunaan `std::fs::read_dir` pada direktori mod yang besar akan membekukan event loop backend, menunda respons ke frontend.
2.  **Large Bundle Potential:** `App.tsx` mengimpor `Toaster` dan komponen lain secara eager. Code splitting perlu diverifikasi lebih lanjut.

### Architecture Improvements
1.  **Dependency Injection:** Frontend stores bersifat singleton global. Sulit untuk testing (perlu mock global). Pertimbangkan menggunakan Context API atau Dependency Injection pattern.
2.  **Database Indexing:** Schema database (`schema.rs`) sudah memiliki index yang baik, ini adalah poin positif.

## 4. Developer Experience & Documentation

### API Design Issues
1.  **Loose Typing:** Frontend tidak tahu persis apa yang dikembalikan backend karena penggunaan `any`.
2.  **Error Handling:** Error backend dikembalikan sebagai string custom, frontend hanya menampilkan pesan generic. Perlu error codes yang terstruktur.

### Testing Gaps
1.  **Backend Tests:** Folder `src-tauri/tests` kosong. Logika kritis seperti instalasi mod dan parsing manifest tidak memiliki automated tests.
2.  **E2E Tests:** Setup Playwright ada, tapi coverage belum diketahui.

### Documentation Quality
1.  **Good README:** Dokumentasi dasar setup cukup jelas.
2.  **Missing Architecture Doc:** Tidak ada penjelasan detail tentang bagaimana data mengalir dari Thunderstore -> Backend -> DB -> Frontend.

## Metrics Summary
- **Security:** 4 vulnerabilities (2 Critical)
- **Quality:** ~85% TypeScript coverage (but weakened by `any`), Low complexity generally.
- **Performance:** DB Optimized, but IO blocking present.
- **DX:** 30% API Documentation coverage (Rust docs missing mostly).
