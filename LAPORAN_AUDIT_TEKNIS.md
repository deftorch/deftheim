# Laporan Audit Teknis - Deftheim v2.0.0

## Ringkasan Eksekutif
Audit teknis ini mengidentifikasi **3 isu keamanan kritis** yang memerlukan perhatian segera untuk mencegah eksploitasi Remote Code Execution (RCE) dan manipulasi file sistem. Secara umum, proyek memiliki fondasi modern (SolidJS, Tauri v2, Rust) namun menderita hutang teknis pada konfigurasi keamanan dan manajemen state.

- [x] **Top 3 Critical Issues:**
  1.  **Tauri Security Misconfiguration:** Scope `fs` terbuka lebar (`["**"]`) dan CSP `null`, memungkinkan akses file sistem tidak terbatas jika frontend dikompromikan.
  2.  **Backend Input Validation:** Perintah `scan_mods`, `install_mod`, dan `launch_valheim` rentan terhadap Path Traversal dan Arbitrary Code Execution karena validasi input yang lemah.
  3.  **State Management Monolith:** `src/stores/stores.ts` bertindak sebagai "God Object", menyulitkan maintenance, testing, dan code splitting.

- **Overall Health Score:**
  - Security: **3/10** (Critical Vulnerabilities Present)
  - Quality: **6/10** (Modern stack, but poor separation of concerns)
  - Performance: **7/10** (Native backend helps, but blocking I/O needs fix)
  - DX: **5/10** (Missing critical docs, standard tooling present)

- **Timeline Estimasi:**
  - Critical Fixes: 2-3 hari
  - Refactoring & Foundation: 2 minggu

---

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Dangerous Tauri Scope Configuration (`tauri.conf.json`)**
    -   **Impact:** Critical. `fs: { scope: ["**"] }` mengizinkan aplikasi membaca/menulis seluruh hard drive pengguna.
    -   **Recommendation:** Batasi scope ke `$APP_DATA/*` dan direktori game Valheim saja.
    -   **CSP:** `csp: null` mematikan proteksi XSS. Set ke `default-src 'self'; ...`.

2.  **Path Traversal & SSRF (`mod_operations.rs`)**
    -   **Impact:** High. `repository_path` dan `url` diterima mentah dari frontend.
        -   `scan_mods`: Malicious path bisa membaca direktori lain.
        -   `install_mod`: Malicious URL bisa mendownload file berbahaya (SSRF), dan malicious `mod_id` bisa menimpa file sistem (Path Traversal via `../`).
    -   **Recommendation:** Validasi `repository_path` harus berada dalam whitelist/scope. Validasi `url` harus whitelist domain (`thunderstore.io`). Sanitize `mod_id`.

3.  **Arbitrary Code Execution Risk (`launch_valheim`)**
    -   **Impact:** High. `launch_valheim` mengeksekusi path executable yang ditentukan user (`settings.valheim_path`). Jika user diarahkan untuk menset path ke malware/cmd.exe, aplikasi akan mengeksekusinya.
    -   **Recommendation:** Verifikasi digital signature executable atau gunakan protokol Steam (`steam://run/892970`).

### Medium Priority Issues
-   **Unwrap Usage in Rust:** Penggunaan `.unwrap()` pada `path.file_name().unwrap()` di `scan_mods` berpotensi menyebabkan panic/crash pada path edge cases (e.g., path yang diakhiri `..`). Ini harus diganti dengan error handling yang aman.
-   **Weak Mod Author Heuristic:** Deteksi author hanya berdasarkan pemisahan string nama file (`-`) yang rapuh.

### Low Priority Issues
-   **Missing Author Identification:** Jika parsing gagal, author menjadi "Unknown" tanpa fallback ke metadata manifest yang lebih dalam.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`)**
    -   Menggabungkan `ModState`, `ProfileState`, `SettingsState`, dan `UIState` dalam satu file >250 baris.
    -   Melanggar Single Responsibility Principle. Menyulitkan testing terisolasi.

2.  **Backend Blocking I/O**
    -   `scan_mods` menggunakan `std::fs` dan `WalkDir` (sinkron) di dalam fungsi `async` tauri command. Ini bisa memblokir thread runtime Tokio jika direktori sangat besar.

### Refactoring Opportunities
-   **Split Stores:** Pecah `stores.ts` menjadi `stores/mods.ts`, `stores/profiles.ts`, dll.
-   **Service Layer Extraction:** Logika bisnis di `stores.ts` (fetching data) tercampur dengan state definition. Pindahkan ke service/api layer terpisah.
-   **Async FS:** Gunakan `tokio::fs` untuk operasi file di backend.

### Style & Consistency Issues
-   **Dependency Mixing:** Frontend mengimpor langsung dari `@lib/api/tauri` di dalam store methods. Ini membuat unit testing store sulit karena hard dependency pada API layer. Sebaiknya di-inject atau di-import via interface.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
-   **Synchronous Directory Walking:** `scan_mods` bisa menyebabkan UI freeze sesaat pada library mod yang sangat besar karena blocking I/O.
-   **Initial Bundle Load:** Karena semua state ada di satu file, semua logika bisnis dimuat di awal, menghambat efektivitas code splitting.

### Scalability Concerns
-   **Parallel Downloads:** Implementasi saat ini (sequential/recursive) lambat untuk modpack besar. (Note: `install_mod_with_deps_parallel` sudah ada tapi perlu dipastikan digunakan).

### Architecture Improvements
-   **Modular Backend:** Struktur `src-tauri/src/commands` sudah cukup baik, namun bisa ditingkatkan dengan memisahkan Logic murni ke folder `core` atau `services` yang agnostic terhadap Tauri, untuk memudahkan unit testing.

---

## 4. Developer Experience & Documentation

### API Design Issues
-   **Implicit Dependencies:** Beberapa command backend bergantung pada path yang dikirim frontend, membuat API sulit digunakan tanpa konteks frontend.

### Testing Gaps
-   **Backend Integration Tests:** Tidak ada folder `tests/` di root `src-tauri` (hanya unit test per modul jika ada).
-   **Frontend Component Tests:** Perlu diperluas untuk mencakup interaksi UI yang kompleks.

### Documentation Quality
-   **Missing Guidelines:** Tidak ada `CONTRIBUTING.md`.
-   **API Docs:** Tidak ada dokumentasi terpusat untuk Tauri Commands (input/output schemas).

---

## Metrics Summary
- **Security:** 3 Critical Vulnerabilities (Scope, Path Traversal, ACE risk).
- **Quality:** Low cohesion in state management, unsafe unwraps in backend.
- **Performance:** Blocking I/O identified in scan operations.
- **DX:** 0% API Documentation Coverage (External), missing contribution guidelines.
