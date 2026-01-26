# Laporan Audit Teknis - Deftheim v2.0.0

## Ringkasan Eksekutif

Audit ini mengungkapkan beberapa kerentanan keamanan **KRITIS** pada konfigurasi Tauri yang mengekspos sistem pengguna terhadap risiko penuh (*full system compromise*). Selain itu, ditemukan hutang teknis pada manajemen *state* frontend ("God Object") dan praktik penanganan error di backend (penggunaan `.unwrap()`).

**3-5 Temuan Paling Kritis:**
1.  **[KEAMANAN] Tauri Security Misconfiguration:** Scope `fs` diatur ke `["**"]` (akses penuh file sistem) dan CSP dimatikan (`null`). Ini memungkinkan eksekusi kode arbitrer jika terjadi XSS.
2.  **[KEAMANAN] Backend Input Validation:** Perintah `install_mod` dan `scan_mods` tidak memvalidasi URL atau path dengan ketat, membuka celah SSRF dan Path Traversal.
3.  **[KUALITAS] State Management Monolith:** File `src/stores/stores.ts` menggabungkan semua logic store, sulit dipelihara dan di-test.
4.  **[STABILITAS] Unsafe Rust Code:** Penggunaan `.unwrap()` yang berlebihan di backend berisiko menyebabkan aplikasi *crash* (panic) pada kondisi tak terduga.
5.  **[DX] Broken Testing Pipeline:** Script `npm run test` gagal dijalankan karena konfigurasi lingkungan yang tidak tepat (`vitest: not found` atau dependensi hilang).

**Health Score:**
- **Security:** 3/10 (Bahaya Tinggi)
- **Code Quality:** 5/10 (Perlu Refactoring)
- **Architecture:** 6/10 (Fondasi Solid, Implementasi Kurang)
- **DX & Docs:** 4/10 (Dokumentasi Tidak Sinkron & Tes Rusak)

**Estimasi Perbaikan:** 3 Minggu (1 minggu Security Fixes, 2 minggu Refactoring & Stability)

---

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Tauri FS Scope Wildcard (`tauri.conf.json`)**
    - **Deskripsi:** `plugins.fs.scope` diatur ke `["**"]`.
    - **Impact:** Frontend memiliki akses baca/tulis ke seluruh hard drive pengguna. Jika ada celah XSS, penyerang bisa mencuri atau menghapus file apa saja.
    - **Rekomendasi:** Batasi scope ke `$APP_DATA/*` dan direktori game Valheim spesifik.

2.  **Content Security Policy (CSP) Disabled**
    - **Deskripsi:** `app.security.csp` diatur ke `null`.
    - **Impact:** Tidak ada perlindungan terhadap serangan XSS. Script berbahaya dari sumber eksternal dapat dieksekusi.
    - **Rekomendasi:** Terapkan CSP ketat: `default-src 'self'; img-src 'self' asset: https://*.thunderstore.io; ...`.

3.  **Unrestricted Shell Scope**
    - **Deskripsi:** `plugins.shell.open` diaktifkan tanpa filter.
    - **Impact:** Memungkinkan aplikasi membuka file/program apa saja.
    - **Rekomendasi:** Gunakan `open: false` atau batasi regex pada URL yang diizinkan (misal hanya `https://`).

### Medium Priority Issues
1.  **Lack of URL Validation (`install_mod`)**
    - **Deskripsi:** Fungsi `install_mod` di Rust menerima `url` mentah dari frontend dan langsung mengunduhnya.
    - **Impact:** Potensi SSRF atau pengunduhan file berbahaya jika frontend dimanipulasi.
    - **Rekomendasi:** Validasi domain URL (whitelist `thunderstore.io`) sebelum request.

2.  **Input Validation (`scan_mods`)**
    - **Deskripsi:** Menggunakan `repository_path` langsung dari input user.
    - **Impact:** Potensi Path Traversal (meskipun saat ini scope `**` sudah mengizinkan semuanya).

### Low Priority Issues
1.  **Dependency Vulnerabilities**
    - **Deskripsi:** `npm audit` perlu dijalankan secara rutin. Dependensi frontend mungkin memiliki kerentanan umum.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`)**
    - File ini berisi `modStore`, `profileStore`, `settingsStore`, dan `uiStore`.
    - Total >300 baris dengan tanggung jawab tercampur (API calls, state logic, UI logic).
    - Melanggar *Single Responsibility Principle*.

2.  **Panic Risks (`.unwrap()` usage)**
    - Ditemukan banyak penggunaan `.unwrap()` di `src-tauri/src/commands/mod_operations.rs`.
    - Contoh: `path.file_name().unwrap()`, `metadata()...unwrap()`.
    - Jika operasi gagal, aplikasi backend akan crash total.

3.  **Hardcoded SQL Queries**
    - Query SQL ditulis sebagai string literal di dalam kode Rust (`update_db_from_manifest`).
    - Sulit dibaca dan dipelihara jika skema berubah.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `stores.ts` menjadi `src/stores/mod.store.ts`, `profile.store.ts`, dll.
2.  **Service Layer Backend:** Pindahkan logika bisnis dari `commands/*.rs` ke `services/*.rs` sepenuhnya. `commands` hanya boleh jadi wrapper.
3.  **Safe Error Handling:** Ganti `.unwrap()` dengan `match` atau `?` operator (Result propagation) dan kembalikan `AppError` yang deskriptif.

### Style & Consistency Issues
1.  **Legacy ESLint Config:** Proyek menggunakan ESLint v9 tapi masih ada `.eslintrc.json` (format lama). Perlu migrasi ke `eslint.config.js`.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
1.  **Synchronous Mod Scanning:**
    - `scan_mods` menggunakan `WalkDir` (sinkronus) di dalam thread pool Tauri. Untuk direktori mod yang sangat besar, ini bisa membebani thread pool.
    - **Saran:** Gunakan `tokio::fs` atau `async_walkdir` untuk operasi non-blocking sejati.

2.  **Frontend Re-rendering:**
    - Karena Store disatukan, update pada satu bagian state (misal UI) berpotensi memicu re-evaluasi komponen yang tidak perlu jika selector tidak spesifik.

### Scalability Concerns
1.  **Database Management:**
    - Belum ada sistem migrasi database yang jelas. `create_tables` dipanggil saat startup, tapi perubahan skema di masa depan akan sulit ditangani.

### Architecture Improvements
1.  **Dependency Injection (Frontend):**
    - Saat ini store mengimpor `@lib/api/tauri` secara langsung. Gunakan pattern DI atau Service Adapter agar mudah di-mock saat testing (saat ini di-mock via `vi.mock` global yang rapuh).

---

## 4. Developer Experience & Documentation

### API Design Issues
1.  **Inconsistent Command Signatures:**
    - Beberapa command Rust menerima `String` (owned), beberapa path. Penamaan parameter frontend vs backend perlu disinkronkan.

### Testing Gaps
1.  **Broken Test Environment:** `npm run test` gagal (`vitest: not found`). Ini blocker untuk kontributor baru.
2.  **No Backend Tests:** Tidak ditemukan unit test untuk logic Rust di `src-tauri/src`. Direktori `tests/` yang disebut di dokumentasi tidak ada.

### Documentation Quality
1.  **Misleading Docs:** `docs/DEVELOPMENT.md` mereferensikan struktur folder yang salah (`tests/` di root).
2.  **Missing Guidelines:** Tidak ada `CONTRIBUTING.md` untuk panduan kontribusi (branching model, PR process).

---

## Metrics Summary

- **Security:** 2 Critical Vulnerabilities (FS Scope, CSP), 2 High Risk (Shell, Input Val).
- **Quality:** ~25% Effective Test Coverage (Frontend unit tests ada tapi env rusak), High Complexity di `stores.ts`.
- **Performance:** Unknown (perlu benchmark load mod).
- **DX:** 0% Backend Documentation Coverage, Test command failing.
