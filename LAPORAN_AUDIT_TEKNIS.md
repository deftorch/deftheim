# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit ini telah mengidentifikasi **4 temuan kritis** yang berdampak langsung pada keamanan dan integritas pengguna sistem. Secara umum, proyek memiliki struktur dasar yang baik namun memerlukan pengerasan keamanan dan refactoring arsitektur state management sebelum fase produksi.

- **Security Risks:** Konfigurasi Tauri Security yang sangat permisif (CSP null, FS Scope `**`) mengekspos pengguna pada risiko RCE (Remote Code Execution) jika konten eksternal (mod/manifest) berhasil disusupi.
- **Backend Vulnerability:** Fungsi `scan_mods` dan `install_mod` menerima input path mentah dari frontend tanpa validasi server-side yang memadai, memungkinkan Path Traversal dan penulisan file arbitrer.
- **Architecture Issues:** State management frontend terpusat pada satu file (`stores.ts`) menciptakan "God Object" yang sulit di-maintain dan di-test secara terisolasi.
- **Performance:** Penggunaan Synchronous Blocking I/O (`std::fs`) di dalam command async Rust dapat membekukan UI thread saat menangani operasi file besar.

### Health Score Card (1-10)
- **Security:** 3/10 (Requires Immediate Action)
- **Code Quality:** 6/10 (Refactoring Needed)
- **Performance:** 7/10 (Blocking I/O Issues)
- **Documentation:** 4/10 (Missing detailed docs)

---

## 1. Keamanan & Bug Analysis

### 🔴 Critical Issues (Priority 1)
1.  **Insecure Content Security Policy (CSP)**
    *   **Lokasi:** `src-tauri/tauri.conf.json`
    *   **Masalah:** `"csp": null` mengizinkan eksekusi script inline dan loading resource dari origin mana saja. Ini adalah celah XSS fatal jika aplikasi merender HTML/Markdown dari deskripsi mod eksternal.
    *   **Dampak:** Potensi pencurian data atau eksekusi perintah sistem via XSS.

2.  **Unrestricted File System Access**
    *   **Lokasi:** `src-tauri/tauri.conf.json`
    *   **Masalah:** `"scope": ["**"]` memberikan akses baca/tulis ke seluruh drive pengguna.
    *   **Dampak:** Aplikasi yang dikompromikan dapat membaca/menghapus file sensitif pengguna di luar direktori game.

3.  **Path Traversal & Lack of Sanitization**
    *   **Lokasi:** `src-tauri/src/commands/mod_operations.rs` (`scan_mods`, `install_mod`)
    *   **Masalah:** Parameter `repository_path` diterima langsung dari frontend tanpa validasi apakah path tersebut masih berada dalam *allowed directory* yang dikonfigurasi.
    *   **Dampak:** Penyerang dapat memanipulasi frontend untuk memindai atau menginstall file di direktori sistem kritis.

4.  **Shell Execution Scope**
    *   **Lokasi:** `src-tauri/tauri.conf.json`
    *   **Masalah:** `"shell": { "open": true }` mengizinkan pembukaan URL/File apa saja tanpa whitelist.
    *   **Dampak:** Membuka file executable berbahaya secara tidak sengaja.

### 🟡 Medium Priority Issues
1.  **Blocking I/O in Async Commands**
    *   **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
    *   **Masalah:** Penggunaan `std::fs::read_dir` dan `WalkDir` secara sinkronus di dalam `async fn`.
    *   **Dampak:** Memblokir thread runtime Tauri, menyebabkan UI freeze saat scanning folder mod yang besar.

2.  **Weak Author Detection Heuristic**
    *   **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
    *   **Masalah:** Logika `id.split('-')` rentan gagal jika format folder tidak standar, menyebabkan metadata salah.

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object Pattern (`stores.ts`)**
    *   File `src/stores/stores.ts` menggabungkan `ModStore`, `ProfileStore`, `SettingsStore`, dan `UIStore`.
    *   **Risiko:** Konflik merge tinggi, sulit ditest per unit, dan melanggar *Single Responsibility Principle*.

2.  **Loss of Type Safety (`tauri.ts`)**
    *   File `src/lib/api/tauri.ts` menggunakan tipe `any` secara ekstensif untuk parameter dan return value.
    *   **Risiko:** Bug runtime yang tidak terdeteksi oleh TypeScript compiler.

3.  **Frontend-Backend Contract Mismatch**
    *   Command `scan_mods` di Rust membutuhkan `repository_path` string, namun wrapper di `tauri.ts` (`scanMods`) memanggilnya tanpa argumen (bergantung pada logic lain atau bug).

### Refactoring Opportunities
*   **Split Stores:** Pecah `stores.ts` menjadi `stores/mod.store.ts`, `stores/profile.store.ts`, dll.
*   **Rust Async Wrapper:** Bungkus operasi berat `fs` dengan `tauri::async_runtime::spawn_blocking`.
*   **Typed Tauri Wrapper:** Gunakan `zod` atau definisi interface eksplisit di `tauri.ts` untuk memvalidasi payload.

## 3. Arsitektur & Performance

### Performance Bottlenecks
*   **Sequential Mod Scanning:** `scan_mods` melakukan iterasi folder satu per satu. Untuk 100+ mod, ini akan lambat. Disarankan menggunakan `rayon` untuk paralelisme atau `tokio::fs`.
*   **UI Re-rendering:** Store tunggal dapat memicu re-render yang tidak perlu jika selektor state tidak granular.

### Scalability Concerns
*   Logic instalasi dependensi (`install_mod_recursive_sequential`) menggunakan rekursi manual. Bisa diganti dengan graph traversal yang lebih efisien dan parallel (sudah ada upaya `install_mod_with_deps_parallel` namun belum terintegrasi penuh).

## 4. Developer Experience & Documentation

### Missing Documentation
*   Tidak ada dokumentasi arsitektur (ADR).
*   API backend tidak terdokumentasi (misal: Swagger/OpenAPI untuk Rust commands tidak tersedia di Tauri, namun komentar kode minim).

### Testing Gaps
*   Unit test untuk logic Rust (`mod_operations.rs`) sangat minim/tidak ada di folder `tests/`.
*   Test frontend (`stores.test.ts`) ada, namun mocking `tauri` module masih manual dan berpotensi drift dari implementasi asli.

## Metrics Summary
- **Security:** 4 Critical Vulnerabilities
- **Quality:** ~60% Code Quality Score (due to loose typing & structural issues)
- **Performance:** 2 Potential Bottlenecks (I/O Blocking)
- **DX:** Missing Audit & Contribution Guidelines
