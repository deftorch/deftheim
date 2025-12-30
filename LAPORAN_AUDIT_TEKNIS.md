# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis ini mengungkapkan **3 kerentanan keamanan kritis** yang memerlukan tindakan segera (Priority 1) untuk melindungi pengguna dan sistem file. Secara arsitektur, proyek ini memiliki fondasi yang baik dengan stack modern (Tauri v2 + SolidJS), namun terhambat oleh **praktik manajemen state yang monolitik** dan **isue performa** pada operasi I/O backend.

- **Critical Security Impact**: High (Potensi RCE dan Path Traversal)
- **Code Quality Health**: 6/10 (Perlu refactoring modul utama)
- **Overall Health Score**: 7/10

### Temuan Paling Kritis
1. **[CRITICAL] Insecure Content Security Policy (CSP)**: `csp: null` pada `tauri.conf.json` memungkinkan eksekusi skrip berbahaya dan XSS tanpa batasan.
2. **[CRITICAL] Unrestricted File System Access**: Scope `fs: ["**"]` memberikan akses baca/tulis penuh ke seluruh disk pengguna kepada aplikasi.
3. **[CRITICAL] Path Traversal Vulnerability**: Fungsi backend (`scan_mods`, `install_mod`) menerima path direktori langsung dari frontend tanpa validasi server-side yang memadai.

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
- **Content Security Policy (CSP) Null**: Konfigurasi `src-tauri/tauri.conf.json` menonaktifkan CSP. Ini adalah celah keamanan fatal yang membuat aplikasi rentan terhadap serangan XSS jika ada injeksi konten dari mod/manifest eksternal.
- **FS Scope Wildcard**: Konfigurasi `plugins.fs.scope: ["**"]` melanggar prinsip *least privilege*. Frontend yang terkompromi dapat membaca/menghapus file apa pun di sistem operasi pengguna.
- **Arbitrary Command Execution**: Fungsi `launch_game` menggunakan `open::that` dengan path yang disediakan frontend. Penyerang dapat memanipulasi ini untuk menjalankan executable berbahaya.
- **Path Traversal**: Parameter `repository_path` pada command seperti `scan_mods` dan `install_mod` tidak disanitasi, memungkinkan akses ke direktori di luar scope aplikasi.

### Medium Priority Issues
- **Unchecked Input Length**: Tidak ada validasi panjang input pada form profil atau pencarian mod, berpotensi menyebabkan DoS ringan atau UI break.
- **Insecure Dependency Handling**: `install_single_mod` tidak melakukan verifikasi signature digital pada file zip yang diunduh (hanya hash SHA256 opsional jika disediakan frontend).

### Low Priority Issues
- **Exposed Error Messages**: Pesan error internal backend (`e.to_string()`) sering dikirim langsung ke frontend, berpotensi membocorkan path sistem atau struktur database.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
- **God Object State Management**: File `src/stores/stores.ts` (370+ baris) menggabungkan logika Mods, Profiles, Settings, dan UI dalam satu file. Ini menyulitkan maintenance dan testing terisolasi.
- **Any Type Abuse**: Wrapper API `src/lib/api/tauri.ts` menggunakan `any` secara ekstensif (`invoke<any>`), menghilangkan manfaat type safety TypeScript dan meningkatkan risiko runtime errors.
- **Blocking I/O in Async**: Fungsi `scan_mods` menggunakan `std::fs::read_dir` (synchronous) di dalam `async fn` tanpa `spawn_blocking`. Ini memblokir thread executor Tokio, menyebabkan UI freeze saat scanning folder besar.

### Refactoring Opportunities
- **Split Stores**: Pecah `stores.ts` menjadi `src/stores/modStore.ts`, `src/stores/profileStore.ts`, dll.
- **Strict API Typing**: Buat definisi interface yang ketat untuk semua payload command Tauri.
- **Backend Error Enum**: Gunakan `thiserror` untuk error handling yang terstruktur alih-alih string conversion ad-hoc.

### Style & Consistency Issues
- **Mixed Error Handling**: Backend kadang menggunakan `map_err`, kadang `?` operator dengan konversi manual.
- **Missing Constants**: Magic strings untuk nama tabel database dan path konfigurasi tersebar di berbagai file.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
- **Sync Filesystem Ops**: Operasi file sistem masif (seperti scan mod folder) dilakukan secara blocking pada thread async.
- **O(N) Lookups**: Beberapa operasi filter/search di frontend melakukan iterasi array `Object.values` setiap kali render atau input berubah tanpa memoization yang optimal.

### Scalability Concerns
- **Single SQLite Connection**: Penggunaan `Arc<Mutex<Connection>>` membatasi throughput database menjadi serial penuh (satu query pada satu waktu). Untuk aplikasi desktop single-user ini mungkin cukup, namun bisa menjadi bottleneck saat bulk insert/update.
- **Frontend Bundle**: Semua kode diload di awal. Belum ada implementasi dynamic import/lazy loading untuk route yang jarang diakses (misal: Settings).

### Architecture Improvements
- **Service Layer Pattern**: Backend sudah mulai menerapkan pattern service (`ThunderstoreService`), ini harus dilanjutkan untuk logika bisnis lain agar terpisah dari `commands`.
- **Parallel Downloads**: Implementasi `install_mod_with_deps_parallel` sudah ada namun belum digunakan sebagai default untuk instalasi mod tunggal yang punya dependensi.

---

## 4. Developer Experience & Documentation

### API Design Issues
- **Inconsistent Naming**: Beberapa command menggunakan `snake_case` (Rust standard) tapi frontend memanggilnya dengan inkonsistensi parameter (kadang object, kadang positional argument wrapper).
- **Implicit Contracts**: Frontend harus "tahu" path argumen apa yang diharapkan backend tanpa kontrak tipe yang jelas.

### Testing Gaps
- **Backend Tests**: Direktori `src-tauri/tests` ada tetapi kosong/minimal. Tidak ada unit test untuk logika bisnis kritis seperti parsing manifest atau validasi dependensi.
- **E2E Tests**: Belum ada setup Cypress/Playwright yang terlihat untuk tes integrasi alur instalasi mod.

### Documentation Quality
- **Developer Guide**: File `CONTRIBUTING.md` hilang dari root (hanya referensi di README).
- **Inline Documentation**: Dokumentasi kode backend (doc comments) sangat minim, terutama pada fungsi kompleks seperti `scan_mods`.

---

## Metrics Summary
- **Security**: 3 Critical Vulnerabilities, 2 Medium.
- **Quality**: 0 Linting Errors (Good), tetapi Type Safety rendah di boundary API.
- **Performance**: Scan time linear terhadap jumlah file (Blocking I/O).
- **DX**: 0% API Documentation Coverage, Setup time < 5 menit (Good).
