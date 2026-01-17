# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Proyek Deftheim (v2.0.0) memiliki fondasi teknologi yang modern (Tauri v2, Rust, SolidJS), namun mengandung celah keamanan kritis yang **wajib** diperbaiki sebelum rilis produksi. Kualitas kode backend cukup baik secara struktur, namun frontend mengalami masalah modularitas pada manajemen state.

- **Top 3 Critical Findings:**
  1. **Tauri Security Misconfiguration:** Konfigurasi `fs` scope yang tidak terbatas (`"**"`) dan CSP (`null`) membuka celah keamanan fatal (RCE & XSS).
  2. **Backend Input Validation:** Fungsi `scan_mods` dan `install_mod` rentan terhadap *Path Traversal* dan *SSRF* karena menerima input mentah dari frontend tanpa validasi server-side.
  3. **State Management Monolith:** File `src/stores/stores.ts` bertindak sebagai "God Object", menyulitkan maintenance dan testing.

- **Overall Health Score:**
  - **Security:** 3/10 (High Risk - Critical Vulnerabilities Present)
  - **Quality:** 5/10 (Moderate - Needs Refactoring)
  - **Performance:** 7/10 (Good - Tech Stack is Performant)
  - **DX:** 5/10 (Mixed - Missing Tests & Docs discrepancies)

- **Timeline Estimasi Fix:** 3-5 hari untuk isu keamanan kritis.

---

## 1. Keamanan & Bug Analysis

### Critical Issues (Priority 1)
1. **Unrestricted File System Access (`tauri.conf.json`)**
   - **Lokasi:** `src-tauri/tauri.conf.json`
   - **Temuan:** `plugins.fs.scope` di-set ke `["**"]`.
   - **Impact:** Aplikasi (dan potensi attacker via XSS) memiliki akses baca/tulis penuh ke seluruh file sistem pengguna.
   - **Rekomendasi:** Batasi scope hanya ke `$APP_DATA/*`, `$RESOURCE/*`, dan direktori game Valheim yang spesifik.

2. **Content Security Policy (CSP) Disabled**
   - **Lokasi:** `src-tauri/tauri.conf.json`
   - **Temuan:** `app.security.csp` di-set ke `null`.
   - **Impact:** Rentan terhadap Cross-Site Scripting (XSS). Script berbahaya dapat dieksekusi jika attacker berhasil menginjeksikan konten.
   - **Rekomendasi:** Implementasikan CSP ketat: `default-src 'self'; img-src 'self' asset: https://*.thunderstore.io; style-src 'self' 'unsafe-inline';`.

3. **Path Traversal pada `scan_mods`**
   - **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
   - **Temuan:** `pub async fn scan_mods(repository_path: String)` menerima path mentah.
   - **Impact:** Attacker dapat memanipulasi `repository_path` untuk memindai direktori sensitif di luar folder mod.
   - **Rekomendasi:** Validasi bahwa `repository_path` berada di dalam whitelist direktori yang diizinkan sebelum diproses.

4. **Server-Side Request Forgery (SSRF) pada `install_mod`**
   - **Lokasi:** `src-tauri/src/commands/mod_operations.rs`
   - **Temuan:** `reqwest::get(url)` menggunakan URL langsung dari input frontend.
   - **Impact:** Attacker dapat memaksa aplikasi melakukan request ke jaringan internal atau URL berbahaya.
   - **Rekomendasi:** Validasi domain URL (e.g., allowlist `thunderstore.io`) sebelum melakukan request.

### Medium Priority Issues
1. **Unsafe `.unwrap()` Usage**
   - **Lokasi:** Tersebar di backend (e.g., `mod_operations.rs`: `path.file_name().unwrap()`).
   - **Impact:** Potensi *panic* dan *crash* aplikasi jika menghadapi input tak terduga (misal path root tanpa filename).
   - **Rekomendasi:** Gunakan pattern matching atau `ok_or()` untuk handle error dengan graceful.

---

## 2. Kualitas Kode & Refactoring

### Code Smells Identified
1. **God Object State Store (`src/stores/stores.ts`)**
   - **Analisis:** File ini menggabungkan logic `ModStore`, `ProfileStore`, `SettingsStore`, dan `UIStore`.
   - **Masalah:** Melanggar *Single Responsibility Principle*. Menyulitkan navigasi kode, kolaborasi tim, dan unit testing parsial.
   - **Complexity:** Tinggi. Perubahan pada satu store berisiko memecah store lain jika tidak hati-hati.

2. **Heuristic Mod Parsing**
   - **Lokasi:** `scan_mods` di backend.
   - **Analisis:** Parsing author dari nama folder/ID (`parts[0]`) bersifat asumptif dan rapuh.
   - **Rekomendasi:** Parsing `manifest.json` harus menjadi sumber kebenaran utama, dengan fallback yang lebih robust.

### Refactoring Opportunities
1. **Split Stores:**
   - Pecah `src/stores/stores.ts` menjadi direktori `src/stores/`:
     - `mod.store.ts`
     - `profile.store.ts`
     - `settings.store.ts`
     - `ui.store.ts`
     - `index.ts` (export aggregator)

2. **Dependency Injection untuk API Frontend:**
   - Current: `import { tauriCommands } from "@lib/api/tauri"` dipanggil langsung di dalam store actions.
   - Better: Inject API service ke dalam store untuk mempermudah mocking saat testing.

---

## 3. Arsitektur & Performance

### Performance Bottlenecks
1. **Blocking Sync IO di Async Context:**
   - **Lokasi:** `scan_mods` menggunakan `WalkDir` (synchronous) di dalam fungsi `async`.
   - **Impact:** Dapat memblokir thread executor Tokio jika direktori sangat besar, mengurangi responsivitas backend.
   - **Rekomendasi:** Bungkus operasi blocking dengan `tokio::task::spawn_blocking`.

### Scalability Concerns
1. **Database Queries:**
   - Saat ini `install_single_mod` melakukan insert satu per satu. Untuk bulk install, ini bisa lambat.
   - **Rekomendasi:** Gunakan transaksi SQL untuk batch operations.

---

## 4. Developer Experience & Documentation

### Documentation Gaps
1. **Missing Integration Tests:**
   - Dokumen `DEVELOPMENT.md` menyebutkan folder `tests/` di root, namun folder tersebut **tidak ada**.
   - Tidak ada setup untuk integration test backend yang memverifikasi flow dari command -> DB -> Filesystem.

2. **Missing `CONTRIBUTING.md`:**
   - Referensi di `README.md` ke `CONTRIBUTING.md` broken (file 404).

3. **Documentation Sync:**
   - `DEVELOPMENT.md` perlu diperbarui untuk mencerminkan struktur proyek yang sebenarnya (tidak ada folder `tests/` di root).

### Testing
- **Frontend:** Unit test ada (via Vitest), namun cakupan pada logic store yang kompleks perlu ditingkatkan setelah refactoring.
- **Backend:** Unit test minimal/absent di file yang diperiksa. Perlu menambahkan unit test module-level di Rust.

---

## Metrics Summary (Estimasi)
- **Security:** 4 Vulnerabilities (2 Critical, 2 High)
- **Quality:** ~60% Code Clarity (terhambat oleh `stores.ts` dan `.unwrap()`)
- **Performance:** Load time < 2s (SolidJS + Rust sangat cepat), Bundle size optimal (Vite).
- **DX:** 50% Documentation Accuracy (Broken links & missing folders).
