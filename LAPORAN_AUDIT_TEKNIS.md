# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [ ] **Critical Security Risks**: Aplikasi memiliki celah Path Traversal kritis dan konfigurasi keamanan Tauri yang sangat longgar (`csp: null`, `fs: ["**"]`).
- [ ] **Critical Functional Bug**: Fitur utama `scan_mods` rusak karena ketidakcocokan argumen antara Frontend dan Backend.
- [ ] **Architectural Debt**: State management menggunakan pola "God Object" yang sulit diskalakan, dan inisialisasi aplikasi rentan terhadap race conditions.
- [ ] **Overall Health Score**: 4/10 (High Risk)
- [ ] **Timeline Fix**: Perbaikan kritis diperlukan segera (1-3 hari).

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
1.  **Path Traversal & Unvalidated Input (`mod_operations.rs`)**:
    -   Command `scan_mods` menerima `repository_path` langsung dari frontend tanpa validasi whitelist atau sanitasi. Penyerang dapat membaca struktur direktori apapun di sistem pengguna.
    -   Command `install_mod` menggabungkan `mod_id` ke path tanpa sanitasi yang memadai.
    -   Command `enable_mod` mempercayai `repository_path` dari frontend sepenuhnya.

2.  **Tauri Configuration Vulnerabilities (`tauri.conf.json`)**:
    -   **CSP (Content Security Policy) set ke `null`**: Membuka aplikasi terhadap serangan XSS penuh. Script jahat dapat dieksekusi tanpa batasan.
    -   **FS Scope set ke `["**"]`**: Mengizinkan akses baca/tulis ke SELURUH file system, yang dikombinasikan dengan XSS atau path traversal bisa berakibat fatal (ransomware/data theft).
    -   **Shell Open Scope**: Diizinkan secara luas, memungkinkan eksekusi program berbahaya.

3.  **Command Injection Risk (`system_operations.rs`)**:
    -   `launch_valheim` menggunakan `open::that(exe_path)`. Walaupun path dibangun dari settings, input path Valheim di settings tidak divalidasi cukup ketat. Disarankan menggunakan protokol `steam://run/892970` untuk keamanan dan integrasi yang lebih baik.

4.  **Broken Feature (`scanMods`)**:
    -   **Bug**: Frontend `tauriCommands.scanMods()` dipanggil tanpa argumen. Backend `scan_mods(repository_path: String)` mewajibkan satu argumen string.
    -   **Impact**: Mod scanning akan selalu gagal (error invoke), fitur inti tidak berfungsi.

### Medium Priority Issues
-   **No Input Validation Middleware**: File `src-tauri/src/utils/validation.rs` kosong. Tidak ada layer validasi terpusat untuk input backend.
-   **Race Condition in App Initialization (`App.tsx`)**: Menggunakan `Promise.all` untuk `loadSettings`, `loadMods`, `loadProfiles`.
    -   `loadMods` bergantung pada path yang diset oleh `loadSettings`. Karena berjalan paralel, `loadMods` mungkin berjalan sebelum settings termuat, menyebabkan scan pada path default/kosong.

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object Store (`src/stores/stores.ts`)**:
    -   Satu file (250+ baris) menampung `ModStore`, `ProfileStore`, `SettingsStore`, `UIStore`, dan semua definisi Type.
    -   **Impact**: Sulit di-maintain, rawan konflik merge, sulit di-test secara terisolasi.
    -   **Recommendation**: Split menjadi `src/stores/mod.store.ts`, `src/stores/profile.store.ts`, dll.

2.  **Logic Duplication (`mod_operations.rs`)**:
    -   Terdapat dua implementasi install: `install_mod` (sequential/recursive lama) dan `install_mod_with_deps_parallel`.
    -   Logika `install_single_mod` sudah diekstrak tapi penggunaannya belum konsisten di seluruh command.

3.  **Type Safety Gaps (`src/lib/api/tauri.ts`)**:
    -   Wrapper API menggunakan `any` untuk hampir semua return type dan parameter invoke.
    -   **Impact**: Kehilangan manfaat TypeScript, developer tidak tahu bentuk data yang diharapkan tanpa melihat kode Rust.

### Refactoring Opportunities
-   **Centralized Validation**: Isi `validation.rs` dengan fungsi validasi path dan input, gunakan di semua command.
-   **Store Splitting**: Pecah `stores.ts` ke modul terpisah.
-   **Async Initialization Chain**: Ubah `App.tsx` untuk memuat Settings -> lalu Mods & Profiles.

## 3. Arsitektur & Performance

### Performance Bottlenecks
-   **Synchronous I/O in Async Command**: `scan_mods` menggunakan `std::fs::read_dir` (synchronous) di dalam loop. Walaupun Tauri menjalankan command di thread pool, operasi I/O berat sebaiknya di-offload ke `spawn_blocking` atau menggunakan `tokio::fs` untuk responsivitas UI yang lebih baik saat scanning ribuan mod.
-   **Missing Virtualization**: Jika list mod mencapai ratusan/ribuan, rendering akan lambat tanpa virtual scrolling (walaupun memori menyebutkan `@tanstack/solid-virtual` digunakan, perlu dipastikan implementasinya di komponen UI).

### Architecture Improvements
-   **Dependency Injection for Services**: `ThunderstoreService` di-instansiasi langsung di dalam command. Sebaiknya di-inject atau dikelola via State managed tauri untuk testability.
-   **Database Usage**: Schema dan query sudah menggunakan prepared statements (`rusqlite`), yang bagus untuk keamanan SQLi dasar.

## 4. Developer Experience & Documentation

### Documentation Quality
-   **Missing Standards**: Tidak ada `CONTRIBUTING.md` atau `CHANGELOG.md`.
-   **API Docs**: Kode Rust cukup bersih tapi dokumentasi fungsi minim.

### Testing Gaps
-   **Backend Tests Missing**: Direktori `src-tauri/tests` tidak ditemukan. Logic kritis di backend tidak teruji secara otomatis.
-   **Frontend Mocking**: Test frontend (`stores.test.ts`) ada, tapi karena `tauri.ts` menggunakan `any`, mock-nya mungkin tidak akurat merepresentasikan behavior backend asli.

## Metrics Summary
-   **Security**: 3 Critical Vulnerabilities (Path Traversal, CSP, FS Scope).
-   **Quality**: God Object >250 lines.
-   **Performance**: Sync I/O usage detected.
-   **DX**: 0 Backend Tests found.
