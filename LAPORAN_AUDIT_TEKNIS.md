# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis ini mengungkapkan **kelemahan keamanan kritis** yang menempatkan pengguna pada risiko eksekusi kode arbitrer dan manipulasi sistem file. Aplikasi saat ini memiliki konfigurasi keamanan yang terlalu permisif dan validasi input yang tidak memadai pada level backend. Di sisi lain, fondasi arsitektur cukup solid dengan penggunaan Rust dan SolidJS, namun memerlukan restrukturisasi untuk skalabilitas dan maintainability.

- [x] **3 Temuan Paling Kritis:**
    1.  **Arbitrary File System Access:** Scope `fs: ["**"]` di `tauri.conf.json` dan command backend yang menerima path arbitrer (seperti `scan_mods`, `install_mod`) memungkinkan penyerang/malware membaca, menulis, atau menghapus file apa pun di sistem pengguna.
    2.  **Remote Code Execution (RCE) Potential:** Command `launch_valheim` mengeksekusi binary path tanpa validasi yang memadai, dan CSP yang `null` memungkinkan XSS yang dapat memicu command tersebut.
    3.  **Functional Bugs:** Wrapper API frontend (`src/lib/api/tauri.ts`) tidak sesuai dengan signature backend untuk fungsi inti seperti `installMod` dan `scanMods`, menyebabkan fitur utama tidak berfungsi.

- [x] **Overall Health Score:**
    - **Security:** 2/10 (Critical Risks)
    - **Quality:** 6/10 (Good foundation, needs refactoring)
    - **Architecture:** 7/10 (Modern stack, performance bottlenecks exist)
    - **DX & Docs:** 5/10 (Missing critical guides, strong typing gaps)

- [x] **Timeline Estimasi Fix:** 3-5 hari untuk critical security & functional fixes.

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
1.  **Unrestricted Filesystem Access (Tauri Config)**
    -   **Lokasi:** `src-tauri/tauri.conf.json`
    -   **Masalah:** `fs` scope diset ke `["**"]`.
    -   **Dampak:** Frontend yang terkompromi (misal lewat XSS dari deskripsi mod yang jahat) dapat mengakses seluruh file system pengguna.
    -   **Rekomendasi:** Batasi scope hanya ke direktori yang diperlukan (game path, app data, config).

2.  **Path Traversal & Arbitrary Write/Delete**
    -   **Lokasi:** `src-tauri/src/commands/mod_operations.rs` (`scan_mods`, `install_mod`, `uninstall_mod`, `enable_mod`)
    -   **Masalah:** Fungsi menerima `repository_path` string dari frontend tanpa validasi apakah path tersebut aman atau berada dalam *allowed scope*.
    -   **Dampak:** Penyerang dapat menghapus file sistem (`uninstall_mod`) atau menginstall malware (`install_mod`) di lokasi startup sistem.
    -   **Rekomendasi:** Backend harus mengelola path secara internal berdasarkan konfigurasi/state, atau memvalidasi input path secara ketat (whitelist/canonicalization).

3.  **Missing Content Security Policy (CSP)**
    -   **Lokasi:** `src-tauri/tauri.conf.json`
    -   **Masalah:** `csp: null`.
    -   **Dampak:** Rentan terhadap Cross-Site Scripting (XSS).
    -   **Rekomendasi:** Terapkan CSP ketat: `default-src 'self'; img-src 'self' asset: https://*.thunderstore.io; style-src 'self' 'unsafe-inline'; script-src 'self'`.

4.  **Arbitrary Code Execution via `launch_valheim`**
    -   **Lokasi:** `src-tauri/src/commands/system_operations.rs`
    -   **Masalah:** Menggunakan `open::that(exe_path)` pada path yang bisa dimanipulasi.
    -   **Rekomendasi:** Gunakan protokol Steam (`steam://run/892970`) untuk meluncurkan game, meminimalkan risiko eksekusi binary tak dikenal.

5.  **Broken API Integration (Functional Bug)**
    -   **Lokasi:** `src/lib/api/tauri.ts`
    -   **Masalah:** Signature fungsi frontend tidak cocok dengan backend.
        -   Frontend: `scanMods()` (0 args) vs Backend: `scan_mods(repository_path: String)`
        -   Frontend: `installMod(modId)` vs Backend: `install_mod(..., repository_path, mod_id, url)`
    -   **Dampak:** Fitur instalasi dan scan mod dipastikan gagal (panic/error).

### Medium Priority Issues
1.  **Usage of `any` Types in API Bridge**
    -   **Lokasi:** `src/lib/api/tauri.ts`
    -   **Masalah:** Penggunaan `invoke<any...>` menghilangkan manfaat type safety TypeScript.
    -   **Rekomendasi:** Gunakan tipe yang di-generate oleh `ts-rs` atau definisikan interface yang ketat.

2.  **Heuristic Mod Scanning**
    -   **Lokasi:** `scan_mods` di backend.
    -   **Masalah:** Mengandalkan nama folder dan keberadaan `manifest.json`.
    -   **Rekomendasi:** Validasi checksum atau struktur file yang lebih ketat.

### Low Priority Issues
1.  **Sync I/O in Async Commands**
    -   **Masalah:** `std::fs` dan `WalkDir` digunakan di dalam command async. Meskipun Tauri membungkusnya dalam thread pool, operasi file berat bisa mempengaruhi latency jika concurrency tinggi.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object Store**
    -   **Lokasi:** `src/stores/stores.ts`
    -   **Masalah:** File >250 baris mencampuradukkan `modStore`, `profileStore`, `settingsStore`, dan definisi tipe.
    -   **Dampak:** Sulit di-maintain, rawan merge conflict, dan melanggar *Single Responsibility Principle*.

2.  **Duplikasi Logika Backend**
    -   **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
    -   **Masalah:** Terdapat `install_mod` (recursive sequential) dan `install_mod_with_deps_parallel` yang memiliki logika serupa namun terpisah.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `src/stores/stores.ts` menjadi `src/stores/mods.ts`, `src/stores/profiles.ts`, dll.
2.  **Centralized Validation Logic:** Pindahkan logika validasi path ke module terpisah `src-tauri/src/utils/validation.rs` (saat ini kosong).

### Style & Consistency Issues
-   Project memiliki config ESLint dan Prettier, namun tidak ada *hook* (Husky/lint-staged) untuk memaksakan penggunaannya sebelum commit.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Mod Scanning:** `scan_mods` melakukan iterasi filesystem secara sinkronus. Untuk ribuan mod, ini akan lambat.
    -   **Solusi:** Implementasi caching database untuk installed mods, hanya scan perubahan (watcher) atau scan on-demand dengan pagination/lazy loading.

2.  **Launch Game:** Proses launch saat ini tidak memverifikasi integritas file game sebelum jalan.

### Scalability Concerns
-   **Database Locking:** Penggunaan `Arc<Mutex<Connection>>` untuk SQLite aman untuk thread, namun bisa menjadi bottleneck jika banyak operasi tulis konkuren.
-   **Frontend State:** Mengload semua mod ke dalam memori (SolidJS Store) bisa memberatkan browser jika jumlah mod mencapai ribuan. Perlu virtualisasi (sudah ada `@tanstack/solid-virtual` di deps, pastikan dipakai).

### Architecture Improvements
1.  **Dependency Injection:** Backend service (`ThunderstoreService`) di-instansiasi manual di dalam command. Gunakan `State` management Tauri lebih efektif.
2.  **Modular Commands:** Struktur command sudah terpisah per domain (`mod`, `profile`, `system`), ini bagus dan harus dipertahankan.

---

## 4. Developer Experience & Documentation

### API Design Issues
-   Ketidakcocokan parameter antara Frontend dan Backend adalah indikator kurangnya *contract testing* atau code generation tool yang otomatis.

### Testing Gaps
-   **Frontend:** Test suite ada (`src/stores/stores.test.ts`) tapi mock-nya mungkin menutupi bug integrasi (API signature mismatch).
-   **Backend:** Folder `tests/` di `src-tauri` tidak terlihat atau tidak lengkap. Unit test untuk logika bisnis (install/uninstall) sangat minim.

### Documentation Quality
-   **Missing Files:** `CONTRIBUTING.md`, `CHANGELOG.md`.
-   **API Docs:** Tidak ada dokumentasi Swagger/OpenAPI untuk internal commands (umum di Tauri project, tapi komentar kode sangat membantu). Komentar kode di Rust cukup baik.

---

## Metrics Summary
-   **Security:** 5 critical vulnerabilities (FS scope, RCE, Path Traversal).
-   **Quality:** Low coverage on integration checks. Complexity di `mod_operations` moderate.
-   **Performance:** Belum ada benchmark, tapi risiko blocking I/O teridentifikasi.
-   **DX:** Setup mudah (npm/cargo), tapi rawan error saat development karena mismatch API.
