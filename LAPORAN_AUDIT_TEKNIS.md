# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Proyek Deftheim (v2.0.0) memiliki fondasi teknologi yang modern (Tauri v2, SolidJS, Rust), namun saat ini memiliki celah keamanan kritis yang mengekspos pengguna pada risiko tinggi. Struktur kode backend cukup modular, tetapi frontend mengalami pemusatan state yang berlebihan ("God Object"). Dokumentasi teknis tersedia namun tidak sinkron dengan struktur folder aktual.

### Temuan Paling Kritis
1.  **Tauri Security Misconfiguration (Critical):** Konfigurasi `tauri.conf.json` memberikan akses penuh ke sistem file (`"scope": ["**"]`) dan eksekusi shell tanpa batasan yang memadai, serta mematikan Content Security Policy (CSP).
2.  **Backend Input Validation (High):** Perintah `scan_mods` dan `install_mod` menerima input jalur file dan URL dari frontend tanpa validasi memadai, membuka celah *Path Traversal* dan *SSRF*.
3.  **State Management Monolith (Medium):** `src/stores/stores.ts` menggabungkan seluruh logic aplikasi (Mod, Profile, Settings, UI) dalam satu file, menyulitkan testing dan maintenance.

### Health Score
| Kategori | Skor (1-10) | Catatan |
| :--- | :---: | :--- |
| **Keamanan** | **4/10** | Konfigurasi default Tauri yang tidak aman sangat berisiko. |
| **Kualitas Kode** | **6/10** | Linting rusak, penggunaan `.unwrap()` berisiko panic. |
| **Arsitektur** | **7/10** | Backend modular, Frontend perlu refactoring state. |
| **Performa** | **8/10** | Penggunaan Rust dan SolidJS menjamin performa dasar yang baik. |
| **Dokumentasi/DX** | **6/10** | Dokumentasi ada tapi *stale*, testing suite belum lengkap. |

### Estimasi Timeline Perbaikan
- **Critical Fixes:** 3 hari (Fokus pada Security & Crash Prevention).
- **Foundation:** 1-2 minggu (Refactoring Stores & Setup Testing).
- **Improvement:** 2-4 minggu (Fitur profil lengkap & Dokumentasi API).

---

## 1. Keamanan & Bug Analysis

### Critical Issues
1.  **Unrestricted Filesystem Access** (`src-tauri/tauri.conf.json`)
    -   **Temuan:** `plugins.fs.scope` diatur ke `["**"]`.
    -   **Dampak:** Aplikasi (atau skrip jahat yang disuntikkan via XSS) dapat membaca/menulis file apa pun di sistem pengguna (misal: SSH keys, dokumen pribadi).
    -   **Rekomendasi:** Batasi scope hanya ke `$APP_DATA/*` dan direktori game Valheim yang terdeteksi.

2.  **Weak Shell Scope** (`src-tauri/tauri.conf.json`)
    -   **Temuan:** `plugins.shell.open` diatur ke `true` tanpa filter.
    -   **Dampak:** Memungkinkan eksekusi perintah berbahaya jika parameter input tidak disanitasi.
    -   **Rekomendasi:** Konfigurasikan scope spesifik untuk URL (browser) dan folder file explorer saja.

3.  **Missing Content Security Policy (CSP)**
    -   **Temuan:** `app.security.csp` diatur ke `null`.
    -   **Dampak:** Membuka celah serangan XSS (Cross-Site Scripting) penuh.
    -   **Rekomendasi:** Terapkan CSP ketat, misal: `default-src 'self'; img-src 'self' asset: https:; ...`

### Medium Priority Issues
1.  **Path Traversal pada `scan_mods`** (`src-tauri/src/commands/mod_operations.rs`)
    -   **Temuan:** Fungsi menerima `repository_path` string mentah dari frontend.
    -   **Dampak:** Penyerang bisa memanipulasi path untuk memindai direktori sensitif di luar folder mod.
    -   **Rekomendasi:** Validasi bahwa path berada dalam whitelist direktori yang diizinkan.

2.  **Arbitrary Execution pada `launch_valheim`** (`src-tauri/src/commands/system_operations.rs`)
    -   **Temuan:** Menggunakan `open::that(exe_path)` dimana `exe_path` diturunkan dari setting user yang bisa dimanipulasi.
    -   **Dampak:** Jika user settings diubah (misal oleh malware lain atau bug), aplikasi bisa meluncurkan malware alih-alih game.
    -   **Rekomendasi:** Verifikasi digital signature executable atau gunakan protokol `steam://run/` jika memungkinkan.

### Low Priority Issues
-   **Unsafe Unwrap Usage:** Ditemukan penggunaan `.unwrap()` pada `path.file_name().unwrap()` di `mod_operations.rs`. Jika path berakhir dengan `..`, ini bisa menyebabkan panic/crash pada backend.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1.  **God Object (`src/stores/stores.ts`):**
    -   File tunggal menangani 4 domain berbeda: Mod, Profile, Settings, UI.
    -   Menyulitkan *code splitting* dan testing terisolasi.
    -   Tipe data (Interfaces) tercampur dengan logic state.

2.  **Broken Linting Configuration:**
    -   Project menggunakan ESLint v9 tetapi masih memiliki `.eslintrc.json` (format legacy).
    -   Perintah `npm run lint` gagal total.
    -   Tidak ada standar *formatting* yang dipaksakan di CI/pre-commit.

### Refactoring Opportunities
1.  **Split Stores:** Pecah `stores.ts` menjadi `stores/mod.store.ts`, `stores/profile.store.ts`, dst.
2.  **Backend Error Handling:** Ganti semua `.unwrap()` dengan `?` operator atau `match` untuk mengembalikan `AppError` yang informatif ke frontend.
3.  **Unimplemented Commands:** Fungsi `update_profile`, `delete_profile`, `switch_profile` di backend masih kosong (TODO).

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
-   **Synchronous `WalkDir`:** Fungsi `scan_mods` menggunakan `WalkDir` standar (sinkronus) di dalam `tauri::command`. Walaupun dijalankan di thread pool Tauri, untuk direktori besar ini bisa memblokir operasi file system lain. Disarankan menggunakan `tokio::fs` atau `jwalk`.
-   **Asset Loading:** Icon mod dimuat langsung saat scan. Jika ada ribuan mod, ini akan memakan memori besar.

### Scalability Concerns
-   **Database Queries:** `list_profiles` tidak memuat mods (masih `vec![]`), tetapi jika nanti dimuat, perlu hati-hati terhadap masalah N+1 query.

### Architecture Improvements
-   **Backend Structure:** Saat ini `src-tauri` adalah binary crate. Sebaiknya logika inti dipisah ke `lib.rs` agar bisa di-test (Integration Test) tanpa menjalankan aplikasi GUI penuh.

---

## 4. Developer Experience & Documentation

### API Design Issues
-   Inkonsistensi parameter: Beberapa command backend menerima `repository_path` dari argumen (frontend), padahal path ini seharusnya dikelola secara sentral oleh Backend (State) berdasarkan Settings yang tersimpan. Frontend tidak seharusnya mengirimkan path sistem mentah.

### Testing Gaps
-   **Missing Root `tests/`:** Dokumen `DEVELOPMENT.md` menyebutkan folder `tests/` di root, namun folder tersebut tidak ada.
-   **Unit Tests:** Tidak ditemukan unit test untuk backend logic yang kritis (parsing manifest, kalkulasi hash).

### Documentation Quality
-   `README.md` cukup jelas.
-   `DEVELOPMENT.md` perlu diperbarui agar sesuai dengan struktur folder aktual.

---

## Metrics Summary
-   **Security:** 3 Critical Vulnerabilities (Filesystem, Shell, CSP).
-   **Quality:** Linting Failed, >5 unwrap() calls identified.
-   **Performance:** 0 vulnerabilities in dependencies (npm audit clean).
-   **DX:** Dokumentasi API lengkap di kode (Rust), namun testing suite tidak eksis.
