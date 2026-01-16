# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis ini dilakukan pada kode sumber proyek Deftheim (v2.0.0). Temuan utama menunjukkan adanya risiko keamanan kritis pada konfigurasi Tauri dan validasi input backend yang memungkinkan *Remote Code Execution* (RCE) dan manipulasi sistem file. Secara arsitektur, kode frontend mengalami masalah *Code Smell* berupa "God Object" pada *state management* dan ketidaksesuaian tanda tangan fungsi antara API wrapper dan Backend command.

- **3 Temuan Paling Kritis:**
  1.  **Tauri Security Misconfiguration:** Scope filesystem tidak terbatas (`"**"`) dan Shell scope terbuka (`open: true`), serta CSP dimatikan (`null`).
  2.  **Backend Input Validation:** Fungsi `scan_mods` dan `install_mod` rentan terhadap *Path Traversal* dan *SSRF* karena menerima path/URL mentah dari frontend tanpa validasi server-side.
  3.  **API Integration Bug:** Ketidakcocokan parameter antara frontend (`src/lib/api/tauri.ts`) dan backend (`src-tauri/src/commands/mod_operations.rs`) menyebabkan fitur utama gagal berfungsi.

- **Overall Health Score:**
  - **Security:** 2/10 (Kritis)
  - **Code Quality:** 6/10 (Perlu Refactoring)
  - **Architecture:** 7/10 (Pondasi Solid, Implementasi Detail Kurang)
  - **Documentation:** 8/10 (Baik, namun ada diskrepansi)

- **Timeline Estimasi Fix:**
  - Critical Security & Bugs: 2-3 Hari
  - Refactoring & Architecture: 1-2 Minggu

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
1.  **Tauri Filesystem Scope (`tauri.conf.json`)**
    -   **Isu:** Konfigurasi `fs: { scope: ["**"] }` memberikan akses baca/tulis ke seluruh hard drive pengguna.
    -   **Dampak:** Malicious script (jika XSS terjadi) dapat mencuri atau menghapus file sistem apapun.
    -   **Rekomendasi:** Batasi scope ke `$APP_DATA/*` dan direktori game Valheim saja.

2.  **Path Traversal pada `scan_mods`**
    -   **Isu:** Command `scan_mods(repository_path: String)` mempercayai input path mentah dari frontend.
    -   **Dampak:** Penyerang dapat memanipulasi `repository_path` untuk memindai direktori sensitif di luar direktori mod.
    -   **Rekomendasi:** Validasi path di backend, pastikan berada dalam whitelist direktori yang diizinkan.

3.  **Server-Side Request Forgery (SSRF) pada `install_mod`**
    -   **Isu:** Command `install_mod` melakukan `reqwest::get(url)` tanpa validasi domain.
    -   **Dampak:** Penyerang dapat memaksa aplikasi melakukan request ke internal network pengguna.
    -   **Rekomendasi:** Whitelist domain yang diizinkan (misal: `thunderstore.io`, `github.com`).

4.  **Insecure `launch_valheim` Implementation**
    -   **Isu:** Menggunakan `open::that(exe_path)` untuk menjalankan executable secara langsung.
    -   **Dampak:** Bypass mekanisme launch Steam dan potensi eksekusi file berbahaya jika path dimanipulasi.
    -   **Rekomendasi:** Gunakan protokol Steam (`steam://run/892970`) untuk keamanan dan integrasi yang lebih baik.

### Medium Priority Issues
1.  **API Parameter Mismatch (Functional Bug)**
    -   **Isu:** `tauriCommands.scanMods` di frontend dipanggil tanpa argumen, padahal backend mengharapkan `repository_path`. `installMod` juga memiliki parameter yang hilang.
    -   **Dampak:** Fitur scanning dan instalasi mod akan gagal total (panic atau error).
    -   **Rekomendasi:** Sinkronisasi signature fungsi di `src/lib/api/tauri.ts` dengan Rust backend.

### Low Priority Issues
1.  **Weak Author Detection**
    -   **Isu:** Logika deteksi author di `scan_mods` hanya mengandalkan split string nama folder yang rapuh.
    -   **Dampak:** Metadata mod tidak akurat.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`)**
    -   File ini menggabungkan state management untuk Mod, Profile, Settings, dan UI dalam satu file besar (>300 baris).
    -   Mencampur logika UI (SolidJS Store) dengan logika pemanggilan API.
    -   Melanggar *Single Responsibility Principle*.

2.  **Unsafe `unwrap()` Usage (Rust)**
    -   Ditemukan penggunaan `.unwrap()` pada `mod_operations.rs` (misal: `path.file_name().unwrap()`).
    -   Risiko *panic* jika kondisi file system tidak sesuai harapan.

3.  **Empty Implementation Placeholders**
    -   `profile_operations.rs` memiliki fungsi `update_profile`, `delete_profile`, `switch_profile` yang hanya berisi log dan `TODO`, belum ada implementasi logika.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `stores.ts` menjadi `mod.store.ts`, `profile.store.ts`, dll.
2.  **Service Layer:** Pindahkan pemanggilan `import("@lib/api/tauri")` dari store ke service layer terpisah agar store murni mengurus state.
3.  **Backend Result Handling:** Ganti semua `unwrap()` dengan operator `?` dan `AppError` mapping.

### Style & Consistency Issues
-   Penggunaan `// @ts-ignore` pada `Sidebar.tsx` menunjukkan ketidakkonsistenan tipe data atau *laziness* dalam typing.
-   Styling menggunakan Tailwind string panjang di komponen, bisa diabstraksi ke utility class atau komponen atomik.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Sync WalkDir in Async Command:**
    -   `scan_mods` menggunakan `std::fs` dan `walkdir` (blocking I/O) di dalam fungsi `async`. Meskipun Tauri menjalankannya di thread pool, operasi blocking I/O berat sebaiknya dihindari atau dibungkus `tokio::task::spawn_blocking` secara eksplisit untuk kejelasan.

### Scalability Concerns
1.  **Monolithic Store:** Akan sulit di-scale jika fitur bertambah. Re-rendering komponen bisa menjadi tidak efisien jika store terlalu besar.

### Architecture Improvements
1.  **Dependency Injection:** Frontend API wrapper (`tauri.ts`) sebaiknya di-inject ke store/service untuk memudahkan unit testing (saat ini menggunakan `vi.mock` module global).

---

## 4. Developer Experience & Documentation

### API Design Issues
-   Ketidaksesuaian antara definisi API di Frontend dan Backend adalah isu DX major yang menyebabkan bug integrasi.

### Testing Gaps
-   **Missing Integration Tests:** Tidak ada tes integrasi yang memverifikasi komunikasi Frontend ke Backend.
-   **Frontend Tests:** Hanya unit test store dengan mock, tidak menjamin fitur berjalan.
-   **Folder `tests/` Missing:** Dokumentasi menyebutkan folder `tests/` di root, namun folder tersebut tidak ada.

### Documentation Quality
-   **README.md:** Cukup jelas.
-   **DEVELOPMENT.md:** Sangat detail dan bagus, namun ada informasi yang tidak akurat mengenai struktur folder tes.
-   **CONTRIBUTING.md:** Hilang.

---

## Metrics Summary
- **Security:** 4 Vulnerabilities (3 Critical/High)
- **Quality:** 0% Integration Test Coverage, 1 God Object
- **Performance:** N/A (Belum ada load test, namun blocking I/O terdeteksi)
- **DX:** 80% Documentation Coverage (Missing Contributing guide)
