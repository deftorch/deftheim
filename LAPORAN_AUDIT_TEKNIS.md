# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif

Audit ini mengungkapkan beberapa celah keamanan **KRITIS** yang membuat aplikasi rentan terhadap serangan eksekusi kode jarak jauh (RCE), path traversal, dan manipulasi file sistem. Struktur kode backend dan frontend juga memerlukan refactoring signifikan untuk skalabilitas dan pemeliharaan.

### Temuan Paling Kritis
1.  **Keamanan Tauri (Critical):** Konfigurasi keamanan di `tauri.conf.json` sangat longgar (`csp: null`, `fs: ["**"]`, `shell: open: true`), memberikan akses penuh ke sistem file dan eksekusi perintah tanpa batasan.
2.  **Vulnerabilitas Backend (Critical):**
    *   `scan_mods`: Memungkinkan **Path Traversal** karena input path tidak divalidasi.
    *   `launch_valheim`: Memungkinkan **Arbitrary Code Execution** karena path executable diambil dari setting pengguna tanpa validasi ketat.
    *   `install_mod`: Memungkinkan **SSRF** dan manipulasi file karena URL download tidak divalidasi.
3.  **Kualitas Kode Frontend (Major):** `src/stores/stores.ts` bertindak sebagai "God Object" monolith, mencampur logika UI, data, dan API, yang menghambat testing dan maintenance.

### Health Score
- **Security:** 2/10 (Sangat Berisiko)
- **Quality:** 5/10 (Perlu Perbaikan Struktural)
- **Performance:** 7/10 (Baik, namun ada potensi optimasi I/O)
- **DX & Docs:** 4/10 (Dokumentasi Outdated, Minim Test Backend)

### Estimasi Timeline Perbaikan
- **Critical Fixes:** 3 Hari
- **Structural Improvements:** 2 Minggu

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Wajib Segera Diperbaiki)
- **[SEC-01] Unrestricted Filesystem Access:** `tauri.conf.json` mengizinkan `fs` scope `["**"]`, artinya frontend (atau script berbahaya yang disuntikkan via XSS) dapat membaca/menulis seluruh disk pengguna.
- **[SEC-02] No Content Security Policy (CSP):** `csp` diset `null`, membuka celah serangan XSS yang fatal.
- **[SEC-03] Arbitrary Code Execution:** Perintah `launch_valheim` di `src-tauri/src/commands/system_operations.rs` mengeksekusi path apa pun yang diset di `settings.valheim_path`. Penyerang bisa mengubah setting ini ke malware.
- **[SEC-04] Path Traversal:** Fungsi `scan_mods` di `src-tauri/src/commands/mod_operations.rs` menerima `repository_path` mentah dari frontend tanpa validasi whitelist, memungkinkan pembacaan direktori sensitif.
- **[SEC-05] Server-Side Request Forgery (SSRF):** Fungsi `install_mod` mengunduh file dari URL apa pun yang diberikan frontend tanpa membatasi domain ke sumber terpercaya (misal: thunderstore.io).

### Medium Priority Issues
- **[BUG-01] Potential Panic (DoS):** Penggunaan `.unwrap()` di backend (misal: `src-tauri/src/commands/mod_operations.rs`) berisiko menyebabkan aplikasi crash jika asumsi path salah.
- **[SEC-06] Weak Author Heuristics:** Deteksi penulis mod hanya berdasarkan parsing nama folder, mudah dimanipulasi.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
- **God Object (Frontend):** File `src/stores/stores.ts` menggabungkan `ModStore`, `ProfileStore`, `SettingsStore`, dan `UIStore`. Ini melanggar *Single Responsibility Principle*.
- **Dependency Mixing:** Store mengimpor langsung logika API (`@lib/api/tauri`), membuat unit testing store sulit tanpa mocking yang rumit.
- **Logic Leakage (Backend):** Banyak logika bisnis (validasi, parsing) tertulis langsung di dalam handler command (`#[tauri::command]`) daripada dipisah ke layer `Service` atau `Model`.

### Refactoring Opportunities
- **Split Stores:** Pecah `src/stores/stores.ts` menjadi `src/stores/mod.store.ts`, `profile.store.ts`, dll.
- **Service Layer (Backend):** Pindahkan logika scanning dan instalasi mod ke `src-tauri/src/services/mod_service.rs` agar bisa di-test terpisah dari Tauri context.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
- **Synchronous I/O in Async Context:** Fungsi `scan_mods` menggunakan `std::fs` dan iterasi sinkronus `WalkDir` di dalam fungsi `async`. Ini bisa memblokir thread executor Tokio jika direktori sangat besar.
- **Sequential Downloads:** Implementasi `install_mod` saat ini bersifat sekuensial (walaupun ada placeholder untuk parallel).

### Scalability Concerns
- **Database Logic:** Logika SQL tersebar di helper functions dalam file command. Sebaiknya gunakan Pattern Repository atau DAO (Data Access Object) yang terpusat di `src-tauri/src/db/`.

---

## 4. Developer Experience & Documentation

### Documentation Quality
- **Outdated Docs:** `docs/DEVELOPMENT.md` menyebutkan struktur folder `tests/` yang tidak ada di root directory. Status "In Progress" di dokumen tidak mencerminkan kode yang sudah ada.
- **Missing Guides:** Tidak ada `CONTRIBUTING.md` untuk standar kontribusi.

### Testing Gaps
- **Zero Backend Tests:** Tidak ditemukan unit test atau integration test di `src-tauri/tests` atau modul backend. Ini sangat berisiko mengingat logika backend menangani file system dan eksekusi proses.
- **Frontend Tests:** Ada `stores.test.ts`, namun cakupannya perlu ditingkatkan seiring pemecahan store.

## Metrics Summary
- **Security:** 5 High Vulnerabilities (Critical)
- **Quality:** Low cohesion in Stores, High coupling in Commands
- **Performance:** Potential blocking I/O in scanning
- **DX:** 0% Backend Test Coverage, Outdated Documentation
