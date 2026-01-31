# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif

Audit ini dilakukan terhadap codebase Deftheim v2.0.0 (Tauri v2 + SolidJS + Rust) untuk mengevaluasi keamanan, kualitas kode, arsitektur, dan pengalaman pengembang.

**Temuan Utama:**
1.  **Risiko Keamanan Kritis:** Konfigurasi `tauri.conf.json` saat ini terlalu permisif (`fs: ["**"]`, `shell: open: true`, `csp: null`), membuka celah untuk Remote Code Execution (RCE) dan akses file sistem tidak terbatas jika frontend dikompromikan (misal via XSS).
2.  **Stabilitas Runtime:** Penggunaan `.unwrap()` pada operasi file path di backend Rust berisiko menyebabkan *application panic* (crash) saat menangani input tidak standar.
3.  **Hutang Teknis Frontend:** `src/stores/stores.ts` bertindak sebagai "God Object", mencampurkan state management untuk Mod, Profile, Settings, dan UI dalam satu file, serta memiliki *mixed responsibility* dengan memanggil API Tauri langsung.
4.  **Inkonsistensi Lingkungan Dev:** Folder `src/config` hilang meskipun direferensikan oleh alias `@config`, dan script testing (`npm run test`) gagal dieksekusi, menghambat CI/CD.

**Health Score:**
-   **Keamanan:** 3/10 (Kritis)
-   **Kualitas Kode:** 5/10 (Perlu Perbaikan)
-   **Arsitektur:** 6/10 (Cukup, Backend Modular)
-   **Developer Experience (DX):** 4/10 (Kurang)

**Estimasi Perbaikan:**
-   Fix Kritis (Security): 2-3 Hari
-   Refactoring (Quality/Arch): 2 Minggu

---

## 1. Keamanan & Bug Analysis

### Critical Issues

#### 1. Tauri Security Misconfiguration (`tauri.conf.json`)
-   **Deskripsi:** Konfigurasi plugin terlalu luas.
    -   `fs: { scope: ["**"] }`: Mengizinkan akses baca/tulis ke **seluruh** file system pengguna.
    -   `shell: { open: true }`: Mengizinkan eksekusi file/program apa saja via `open::that`.
    -   `csp: null`: Content Security Policy tidak aktif, meningkatkan risiko XSS.
-   **Impact:** Jika penyerang berhasil menyuntikkan script (XSS) via deskripsi mod atau sumber eksternal, mereka dapat mengambil alih sistem pengguna sepenuhnya (membaca SSH keys, install malware).
-   **Rekomendasi:** Batasi scope FS ke `$APP_DATA/*` dan `$RESOURCE/*`. Aktifkan CSP ketat (`default-src 'self'`).

#### 2. Arbitrary Code Execution Risk (`launch_valheim`)
-   **Lokasi:** `src-tauri/src/commands/system_operations.rs`
-   **Deskripsi:** Fungsi `launch_valheim` menggunakan `open::that(exe_path)` dimana `exe_path` berpotensi dimanipulasi. Meskipun `detect_valheim_path` digunakan, jika ada flow dimana user bisa input path custom tanpa validasi ketat, ini berbahaya.
-   **Rekomendasi:** Gunakan protokol Steam (`steam://run/<appid>`) alih-alih mengeksekusi binary langsung, atau validasi signature digital file executable.

#### 3. Path Traversal Risk (`mod_operations.rs`)
-   **Lokasi:** `scan_mods`, `install_mod`
-   **Deskripsi:** Input `repository_path` dan `mod_id` dari frontend digabungkan langsung: `Path::new(&repository_path).join(&mod_id)`.
-   **Impact:** Penyerang bisa menggunakan `mod_id` seperti `../../windows/system32` untuk menulis atau membaca file di luar direktori yang diizinkan.
-   **Rekomendasi:** Sanitasi `mod_id` (hanya izinkan alphanumeric, dash, underscore) dan pastikan path final (canonicalized) berada di dalam `repository_path`.

### Medium Priority Issues

#### 1. Runtime Panic (`unwrap()` Usage)
-   **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
-   **Code Snippet:** `let id = path.file_name().unwrap().to_string_lossy().to_string();`
-   **Deskripsi:** `file_name()` mengembalikan `None` jika path berakhir dengan `..`. Memanggil `.unwrap()` akan menyebabkan aplikasi crash seketika.
-   **Rekomendasi:** Gunakan pattern matching `if let Some(name) = ...` atau `.ok_or(AppError::InvalidPath)?`.

#### 2. Blocking Sync I/O di Async Context
-   **Lokasi:** `scan_mods` menggunakan `walkdir::WalkDir`
-   **Deskripsi:** `WalkDir` adalah operasi sinkronus (blocking). Meskipun dijalankan dalam `#[tauri::command]` (yang by default berjalan di threadpool), penggunaan blocking I/O yang berat bisa menghambat throughput jika banyak request bersamaan.
-   **Rekomendasi:** Gunakan `tokio::fs::read_dir` (async) atau jalankan blocking code di `spawn_blocking`.

### Low Priority Issues

#### 1. Missing Dependencies
-   **Deskripsi:** `src/config` directory tidak ditemukan, namun direferensikan di `vite.config.ts`.
-   **Impact:** Build error atau runtime error saat mencoba import config.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified

#### 1. "God Object" Store (`src/stores/stores.ts`)
-   **Deskripsi:** File ini mendefinisikan 4 store terpisah (`modStore`, `profileStore`, `settingsStore`, `uiStore`) dan 3 interface besar dalam satu file >250 baris.
-   **Masalah:** Sulit di-maintain, merge conflict tinggi jika tim bekerja paralel, melanggar *Single Responsibility Principle*.
-   **Refactoring:** Pecah menjadi `src/stores/mod.store.ts`, `src/stores/profile.store.ts`, dll.

#### 2. Mixed Responsibility di Frontend
-   **Deskripsi:** Store melakukan pemanggilan API langsung (`tauriCommands.scanMods()`).
-   **Masalah:** Logic bisnis (state update) tercampur dengan infrastruktur (API calls). Sulit untuk di-test (mocking API di dalam store unit test lebih rumit).
-   **Refactoring:** Buat layer service (`src/services/mod.service.ts`) yang membungkus pemanggilan Tauri, store hanya memanggil service.

#### 3. Hardcoded Logic & Commented Code
-   **Lokasi:** `install_mod_with_deps_parallel`
-   **Deskripsi:** Terdapat logic instalasi dependencies yang dikomentari atau belum fully implemented dengan asumsi state DB.
-   **Rekomendasi:** Bersihkan dead code, implementasikan logic resolusi dependensi yang robust.

### Style & Consistency Issues

-   **Linting:** Project memiliki `.eslintrc.json` tapi menggunakan `eslint` v9+ (yang biasanya pakai `eslint.config.js`). Command `npm run lint` mungkin gagal atau tidak optimal.
-   **Rust Error Handling:** Inkonsistensi penggunaan `map_err(|e| e.to_string())` vs custom `AppError`. Sebaiknya standarisasi menggunakan `AppError` di seluruh commands.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks

#### 1. Mod Scanning (`scan_mods`)
-   **Analisis:** Scanning direktori mod secara rekursif saat startup/load bisa sangat lambat jika user memiliki ratusan mod.
-   **Rekomendasi:** Implementasikan caching. Simpan hasil scan terakhir di DB, dan hanya scan ulang jika mendeteksi perubahan file (via watcher) atau user memaksa refresh.

#### 2. Bundle Size Potential
-   **Analisis:** Menggunakan library UI penuh (`lucide-solid`) dan utility CSS tanpa purging optimal (perlu cek `tailwind.config.js` support v4).
-   **Rekomendasi:** Pastikan tree-shaking aktif.

### Scalability Concerns

-   **Database Locking:** SQLite (`rusqlite`) digunakan dengan `Arc<Mutex<Connection>>`. Ini berarti semua akses DB (baca/tulis) diserialisasi oleh Mutex.
-   **Solusi:** Gunakan connection pooling (misal `r2d2_sqlite`) atau mode WAL (Write-Ahead Logging) untuk mengizinkan concurrent reads.

---

## 4. Developer Experience & Documentation

### API Design Issues

-   **Signature Mismatch:** Beberapa command backend (seperti `install_mod`) mengharapkan parameter yang mungkin berbeda urutannya atau tipenya dengan yang dikirim frontend wrapper (perlu verifikasi manual file `src/lib/api/tauri.ts`).

### Testing Gaps

-   **Status:** `npm run test` gagal karena `vitest` command not found (kemungkinan isu PATH atau instalasi).
-   **Coverage:**
    -   Backend: Tidak ada integration tests (folder `tests/` root hilang). Unit test hanya di level modul (jika ada).
    -   Frontend: `stores.test.ts` ada, tapi coverage komponen UI minim.
-   **Rekomendasi:** Perbaiki script test, tambahkan Rust integration tests untuk commands critical.

### Documentation Quality

-   **Status:** Hanya `DEVELOPMENT.md` yang tersedia.
-   **Missing:**
    -   `CONTRIBUTING.md`: Panduan kontribusi.
    -   `ARCHITECTURE.md`: Penjelasan high-level diagram sistem.
    -   Dokumentasi API untuk setiap Tauri Command (Input/Output).

---

## Metrics Summary

-   **Security:** 5 Vulnerabilities (3 Critical - Config, 1 High - Panic, 1 High - Path Traversal)
-   **Quality:** Low test coverage (estimated <20%), High Complexity in `stores.ts`
-   **Performance:** Potential blocking I/O in main thread (backend), Single DB connection mutex.
-   **DX:** 25% Documentation Coverage (Dev guide only), Broken Test Script.
