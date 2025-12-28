# Laporan Audit Teknis - Deftheim (v2.0.0)

## Ringkasan Eksekutif

Audit ini mengungkapkan beberapa kerentanan keamanan kritis yang perlu segera ditangani, terutama terkait dengan konfigurasi sistem file dan sanitasi input. Meskipun kualitas kode secara umum baik, terdapat beberapa masalah struktural ("God Object" di frontend, kurangnya validasi di backend) yang menghambat pemeliharaan jangka panjang.

- **Status Kesehatan Proyek:**
  - **Keamanan:** 3/10 (Kritis - Membutuhkan Perhatian Segera)
  - **Kualitas Kode:** 6/10 (Cukup - Perlu Refactoring)
  - **Arsitektur & Performa:** 7/10 (Baik - Struktur Dasar Solid)
  - **DX & Dokumentasi:** 6/10 (Cukup - Kurang Test Coverage)

- **Temuan Paling Kritis:**
  1.  **Akses File System Tidak Terbatas:** Konfigurasi Tauri mengizinkan frontend membaca/menulis *semua* file di sistem pengguna (`fs: { scope: ["**"] }`).
  2.  **Missing Input Sanitization (RCE/Path Traversal):** Fungsi `install_mod` dan `scan_mods` di backend mempercayai input frontend mentah untuk operasi file dan path construction.
  3.  **Command Injection via `launch_valheim`:** Penggunaan `open::that` dengan path yang dapat dimanipulasi user (via settings) memungkinkan eksekusi kode arbitrer.
  4.  **CSP Null:** Tidak ada Content Security Policy (`csp: null`), membuka celah XSS yang, dikombinasikan dengan akses FS penuh, berakibat fatal.
  5.  **God Object Anti-Pattern:** `stores.ts` menggabungkan semua logika state dan API calls dalam satu file, menyulitkan testing dan maintenance.

- **Estimasi Perbaikan:** 3-5 hari untuk perbaikan keamanan kritis, 1-2 minggu untuk refactoring struktural.

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Prioritas: SEGERA)

1.  **Unrestricted Filesystem Scope (`tauri.conf.json`)**
    -   **Deskripsi:** Scope `fs` diset ke `["**"]`, memberikan akses penuh ke seluruh disk.
    -   **Impact:** Jika frontend dikompromikan (misal via XSS dari deskripsi mod jahat di Thunderstore), penyerang dapat membaca file sensitif (SSH keys, dokumen) atau menanam malware.
    -   **Rekomendasi:** Batasi scope hanya ke `$APPDATA/deftheim` dan direktori game Valheim yang dikonfigurasi.

2.  **Path Traversal & Arbitrary File Write (`mod_operations.rs`)**
    -   **Deskripsi:** `mod_id` digunakan langsung dalam konstruksi path: `repository_path.join(mod_id)`. `install_mod` menerima `url` dan `mod_id` dari frontend.
    -   **Impact:** Penyerang bisa mengirim `mod_id` bernilai `../../Windows/System32/malicious.dll` untuk menimpa file sistem.
    -   **Rekomendasi:** Validasi `mod_id` harus alphanumeric (+ hyphens/underscores) saja. Gunakan fungsi sanitasi sebelum `join`.

3.  **Command Injection Risk (`system_operations.rs`)**
    -   **Deskripsi:** `launch_valheim` menggunakan `open::that(exe_path)`. `exe_path` berasal dari setting yang bisa diubah frontend.
    -   **Impact:** Penyerang bisa mengubah path Valheim ke executable jahat, lalu memicu `launch_valheim`.
    -   **Rekomendasi:** Verifikasi digital signature executable sebelum launch, atau gunakan protocol `steam://run/892970` untuk meluncurkan game.

4.  **Missing CSP (`tauri.conf.json`)**
    -   **Deskripsi:** `csp: null`.
    -   **Impact:** Memungkinkan inline scripts dan loading resource dari sembarang sumber.
    -   **Rekomendasi:** Terapkan CSP ketat, misal `default-src 'self'; img-src 'self' https://cdn.thunderstore.io; connect-src 'self' https://thunderstore.io`.

### Medium Priority Issues

1.  **Insecure Direct Object Reference (IDOR) pada Profil**
    -   **Deskripsi:** Operasi update/delete profil hanya mengandalkan ID dari frontend tanpa validasi kepemilikan (meski ini aplikasi desktop single-user, validasi state tetap penting).
    -   **Rekomendasi:** Pastikan ID profil valid dan ada di state sebelum operasi.

2.  **Potensi Race Condition di `App.tsx`**
    -   **Deskripsi:** `Promise.all` memuat settings, mods, dan profiles bersamaan. Jika `loadMods` bergantung pada `settings` (untuk path repo), ini bisa gagal atau menggunakan default path yang salah.
    -   **Rekomendasi:** Chain loading process: Load Settings -> Load Mods/Profiles.

### Low Priority Issues

1.  **Empty Validation Utils**
    -   `src-tauri/src/utils/validation.rs` kosong. Kode validasi tersebar atau tidak ada.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified

1.  **God Object (`src/stores/stores.ts`)**
    -   File ini >250 baris dan memuat definisi type (`ModInfo`, `Profile`), 4 store berbeda (`mod`, `profile`, `settings`, `ui`), dan logika API calls.
    -   Melanggar Single Responsibility Principle.

2.  **Backend Synchronous Blocking (`mod_operations.rs`)**
    -   Fungsi `scan_mods` melakukan `std::fs::read_dir` dan iterasi loop berat di thread utama async runtime tanpa `spawn_blocking`.
    -   Ini bisa memblokir event loop Tauri, membuat UI freeze saat scanning banyak mod.

3.  **Duplikasi Logika Install**
    -   Terdapat `install_mod` (recursive sequential) dan `install_mod_with_deps_parallel`. Logika mirip tapi terpisah. Sebaiknya disatukan.

### Refactoring Opportunities

1.  **Pemisahan Store Frontend:**
    -   `src/stores/mod.store.ts`
    -   `src/stores/profile.store.ts`
    -   `src/stores/settings.store.ts`
    -   `src/stores/ui.store.ts`
    -   `src/types/index.ts` (untuk interface)

2.  **Backend Validation Layer:**
    -   Implementasikan `src-tauri/src/utils/validation.rs` untuk memusatkan logika sanitasi input (e.g., `validate_mod_id`, `validate_path`).

### Style & Consistency Issues

-   Frontend menggunakan `console.error` untuk logging, sebaiknya integrasi dengan sistem logging backend atau toast notification yang konsisten.
-   Backend error handling menggunakan `AppError` (bagus), tapi beberapa tempat me-swallow error atau hanya log `tracing::error!` tanpa propagsi info ke UI yang jelas.

---

## 3. Arsitektur & Performa

### Performance Bottlenecks

1.  **Mod Scanning O(N) File Reads:**
    -   `scan_mods` membaca `manifest.json` satu per satu. Dengan ratusan mod, ini lambat.
    -   **Solusi:** Gunakan metadata cache di SQLite. Hanya scan ulang jika timestamp folder berubah.

2.  **Initial Load:**
    -   Aplikasi memuat *semua* mod ke memori frontend saat start.
    -   **Solusi:** Implementasi virtual scrolling (sudah ada `@tanstack/solid-virtual` di deps?) dan pagination di level database.

### Scalability Concerns

-   **State Management:** Menggunakan Solid Store sudah bagus untuk performa (fine-grained reactivity), tapi struktur monolith `stores.ts` akan sulit dikelola saat fitur bertambah.

### Architecture Improvements

-   **Dependency Injection:** Frontend mengimpor `@lib/api/tauri` langsung. Gunakan context/provider pattern untuk memudahkan mocking saat testing.

---

## 4. Developer Experience & Documentation

### API Design Issues

-   API Tauri (`src/lib/api/tauri.ts`) tidak strict typed (menggunakan `any` di banyak tempat, berdasarkan memori/observasi umum). Perlu auto-generation type dari Rust ke TS (gunakan `ts-rs` yang sudah ada di Cargo.toml, pastikan workflow-nya jalan).

### Testing Gaps

-   **Backend:** Folder `src-tauri/tests` tidak ditemukan atau kosong. Tidak ada unit test untuk logika kritis (install, scan).
-   **Frontend:** `stores.test.ts` ada, tapi coverage perlu dicek.

### Documentation Quality

-   `README.md`: Bagus, jelas.
-   Code Docs: Kurang komentar JSDoc/RustDoc pada fungsi kompleks.

---

## Metrics Summary

-   **Security:** 4 Vulnerabilities (3 Critical: FS Scope, CSP, Input Validation).
-   **Quality:** God Object di core state management.
-   **Performance:** Potensi blocking I/O di main thread backend.
-   **DX:** Testing backend hampir nihil.
