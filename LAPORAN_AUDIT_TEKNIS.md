# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis ini dilakukan pada kode sumber proyek Deftheim v2.0.0. Fokus utama adalah mengidentifikasi kerentanan keamanan kritis, hambatan arsitektur, dan masalah kualitas kode yang perlu segera ditangani sebelum pengembangan fitur lebih lanjut.

**Temuan Kritis Utama:**
1. **Konfigurasi Keamanan Tauri Sangat Berisiko (Critical):** `tauri.conf.json` memberikan akses penuh ke sistem file (`fs: { scope: ["**"] }`) dan eksekusi shell tanpa batasan. Ini adalah celah keamanan fatal yang memungkinkan malware atau mod berbahaya mengambil alih sistem pengguna.
2. **Dependensi Rentan (High):** Terdeteksi kerentanan High Severity pada paket `seroval` (via `solid-js`) yang memungkinkan Denial of Service (DoS) dan potensi Remote Code Execution (RCE).
3. **Risiko Runtime Panic (High):** Penggunaan `unwrap()` pada `path.file_name()` di fungsi backend `scan_mods` dapat menyebabkan aplikasi crash (panic) jika path tidak valid (misalnya diakhiri dengan `..`).
4. **God Object pada State Management (Medium):** File `src/stores/stores.ts` menggabungkan semua logic state (Mods, Profiles, Settings, UI) dalam satu file, menyulitkan maintenance dan testing.

**Health Score:**
- **Security:** 3/10 (Kritis - Memerlukan perbaikan segera)
- **Quality:** 4/10 (Perlu refactoring signifikan pada state management)
- **Architecture:** 6/10 (Struktur backend cukup modular, frontend perlu pemisahan)
- **DX:** 5/10 (Testing suite rusak, dokumentasi tidak akurat)

**Estimasi Timeline Perbaikan Kritis:** 1 minggu (Priority 1 items).

---

## 1. Keamanan & Bug Analysis

### Critical Issues
- **[SEC-01] Unrestricted File System Access:** `tauri.conf.json` mengonfigurasi `fs` plugin dengan scope `["**"]`. Ini memberikan aplikasi (dan potensi script XSS) akses baca/tulis ke SELURUH disk pengguna.
  - *Dampak:* Kehilangan data pengguna, instalasi malware, pencurian data sensitif.
  - *Rekomendasi:* Batasi scope hanya ke `$APP_DATA/*`, `$RESOURCE/*`, dan direktori game spesifik yang dipilih pengguna.
- **[SEC-02] Missing Content Security Policy (CSP):** `csp` diatur ke `null`.
  - *Dampak:* Rentan terhadap serangan Cross-Site Scripting (XSS).
  - *Rekomendasi:* Terapkan CSP ketat, misal: `default-src 'self'; img-src 'self' asset: https:; script-src 'self'; style-src 'self' 'unsafe-inline'`.
- **[SEC-03] Vulnerable Dependency (`seroval`):** `npm audit` menunjukkan kerentanan High pada `seroval` (versi <=1.4.0).
  - *Dampak:* DoS dan potensi RCE.
  - *Rekomendasi:* Update `solid-js` atau override resolusi dependensi untuk menggunakan versi aman.

### Medium Priority Issues
- **[BUG-01] Potential Panic in `scan_mods`:** Kode `path.file_name().unwrap()` di `src-tauri/src/commands/mod_operations.rs` baris 49 tidak aman.
  - *Dampak:* Aplikasi crash jika direktori repository memiliki struktur path tidak standar.
  - *Rekomendasi:* Gunakan pattern matching atau `unwrap_or_default()`.
- **[SEC-04] SSRF Risk in `install_mod`:** Parameter `url` diterima langsung dari frontend tanpa validasi whitelist domain.
  - *Dampak:* Penyerang bisa memicu request ke internal network pengguna.
  - *Rekomendasi:* Validasi `url` agar hanya mengarah ke domain terpercaya (misal: `thunderstore.io`).

### Low Priority Issues
- **[BUG-02] No Checksum Verification Enforcement:** Fungsi `install_single_mod` menerima `Option<&str>` untuk hash, dan frontend seringkali passing `None`.
  - *Dampak:* Risiko korupsi file atau man-in-the-middle attack saat download mod.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
- **God Object (`src/stores/stores.ts`):** File ini memiliki >280 baris dan mencampur 4 domain berbeda (`Mod`, `Profile`, `Settings`, `UI`). Ini melanggar *Single Responsibility Principle*.
- **Hardcoded Strings:** Path dan pesan error sering di-hardcode di dalam fungsi backend dan frontend.

### Refactoring Opportunities
- **Split State Management:** Pecah `src/stores/stores.ts` menjadi folder `src/stores/` dengan file terpisah: `mod.store.ts`, `profile.store.ts`, `settings.store.ts`, `ui.store.ts`.
- **Backend Service Layer:** Logic di `mod_operations.rs` (seperti download dan unzip) sebaiknya dipindah ke `services/mod_service.rs` agar `commands` hanya berfungsi sebagai controller.

### Style & Consistency Issues
- **Linting Config Mismatch:** Proyek menggunakan ESLint v9 tapi masih menggunakan `.eslintrc.json` (legacy format). Ini menyebabkan `npm run lint` berpotensi error atau tidak berjalan optimal.
- **Formatting:** Inkonsistensi penggunaan trailing comma dan semicolon di beberapa file Rust.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
- **Blocking I/O in Async Context:** Fungsi `scan_mods` menggunakan `WalkDir` (synchronous) di dalam fungsi `async`. Meskipun berjalan cepat untuk direktori kecil, ini bisa memblokir thread executor Tauri jika direktori mod sangat besar.
  - *Solusi:* Bungkus operasi blocking dengan `tokio::task::spawn_blocking`.
- **Large Bundle Size Potential:** Semua komponen di-import langsung. Belum ada implementasi *Lazy Loading* untuk route halaman yang jarang diakses.

### Scalability Concerns
- **Frontend State:** Menggunakan satu global store object bisa menyebabkan *unnecessary re-renders* jika tidak dikelola dengan hati-hati (meskipun SolidJS memiliki fine-grained reactivity, struktur store yang monolith mempersulit tracking dependency).

### Architecture Improvements
- **Dependency Injection:** Frontend meng-import `tauriCommands` secara langsung di dalam store. Sebaiknya buat interface API adapter agar logic store bisa di-test tanpa dependency ke Tauri (mocking lebih mudah).

---

## 4. Developer Experience & Documentation

### API Design Issues
- **Inconsistent Error Handling:** Backend mengembalikan error string sederhana di beberapa tempat, sementara di tempat lain menggunakan `AppError`. Frontend hanya menampilkan `err.message` tanpa handling kode error spesifik.

### Testing Gaps
- **Broken Test Environment:** Perintah `npm run test` gagal dengan error `vitest: not found`. Ini menunjukkan dev dependency tidak terinstall dengan benar atau path binary salah.
- **Missing Integration Tests:** Folder `tests/` yang disebutkan di `DEVELOPMENT.md` tidak ditemukan di root project. Tidak ada tes integrasi untuk flow instalasi mod.

### Documentation Quality
- **Inaccurate Docs:** `docs/DEVELOPMENT.md` mereferensikan struktur folder yang tidak ada (`tests/` di root).
- **No API Docs:** Tidak ada dokumentasi spesifik untuk command Tauri (input/output schema).

---

## Metrics Summary
- **Security:** 2 High Vulnerabilities (Seroval, Tauri Config), 0 Critical Code Bugs (tapi 1 High Panic Risk).
- **Quality:** Code Coverage Unknown (Test suite broken). Complexity Score: High di `mod_operations.rs`.
- **Performance:** Belum ada benchmark load time. Potensi blocking di `scan_mods`.
- **DX:** 0% API Documentation Coverage (Formal). Setup time terhambat oleh broken test scripts.
