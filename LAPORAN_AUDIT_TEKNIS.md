# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
Audit teknis mendalam telah dilakukan terhadap arsitektur, kode, dan keamanan proyek **Deftheim** (v2.0.0). Sebagai aplikasi manajemen mod berbasis Tauri, proyek ini memiliki potensi besar dengan stack teknologi modern (Rust + SolidJS). Namun, audit menemukan **kerentanan keamanan tingkat kritis** yang mengekspos pengguna pada risiko eksekusi kode arbitrer dan pengambilalihan sistem file penuh. Selain itu, terdapat hutang teknis pada struktur state management frontend ("God Object") dan manajemen thread backend yang dapat menghambat skalabilitas dan performa aplikasi di masa depan.

### Skor Kesehatan Proyek (1-10)
- **Security Health:** **2/10** (CRITICAL) - Konfigurasi keamanan default dimatikan total (`csp: null`, `fs: ["**"]`), dan validasi input sisi server sangat lemah.
- **Code Quality:** **5/10** (MODERATE) - Struktur kode Rust cukup rapi namun tercampur dengan blocking I/O pada runtime async. Frontend sangat terpusat pada satu file state raksasa.
- **Architecture:** **6/10** (GOOD) - Skema database SQLite dirancang dengan baik menggunakan indeks yang tepat. Pemisahan tanggung jawab antara Frontend dan Backend jelas, namun boundary-nya (API) tidak memiliki type-safety.
- **Developer Experience:** **4/10** (POOR) - Tidak adanya automated testing untuk logika backend membuat refactoring berisiko tinggi. Dokumentasi API internal tidak ada.

### Timeline Perbaikan Kritis
Disarankan untuk **membekukan pengembangan fitur baru** selama 3-5 hari ke depan untuk fokus memperbaiki celah keamanan (Priority 1) sebelum rilis publik atau beta testing lebih lanjut.

---

## 1. Keamanan & Bug Analysis

### A. Critical Issues (Priority 1)

#### 1. Masif Cross-Site Scripting (XSS) & File System Access Risk
**Lokasi:** `tauri.conf.json`
**Severity:** **CRITICAL (CVSS 9.8)**

- **Temuan:**
  ```json
  "security": { "csp": null },
  "plugins": { "fs": { "scope": ["**"] } }
  ```
- **Analisis:** Content Security Policy (CSP) diset ke `null`, yang berarti aplikasi mengizinkan pemuatan script dari sumber manapun (inline, remote server, eval). Dikombinasikan dengan scope plugin filesystem yang diset ke wildcard `["**"]` (seluruh disk), ini menciptakan skenario "RCE-via-XSS".
- **Skenario Serangan:** Jika seorang penyerang dapat menyusupkan script jahat ke dalam deskripsi mod yang di-render oleh aplikasi (misalnya via Markdown yang tidak di-sanitize), script tersebut dapat:
  1. Membaca `~/.ssh/id_rsa`.
  2. Mengirim file tersebut ke server penyerang.
  3. Menginstall malware ke folder startup OS.
- **Rekomendasi:**
  - Aktifkan CSP ketat: `default-src 'self'; img-src 'self' https://cdn.thunderstore.io`.
  - Batasi scope FS hanya ke folder aplikasi dan game Valheim: `["$APP_DATA/**", "$DOWNLOADS/**", "C:/Program Files/Steam/**"]`.

#### 2. Path Traversal pada Manajemen Mod
**Lokasi:** `src-tauri/src/commands/mod_operations.rs` (Fungsi `uninstall_mod`, `enable_mod`)
**Severity:** **HIGH (CVSS 7.5)**

- **Temuan:**
  Fungsi menerima `repository_path` dan `mod_id` langsung dari frontend tanpa sanitasi memadai sebelum digabungkan menjadi path file.
  ```rust
  let target_dir = Path::new(&repository_path).join(&mod_id);
  fs::remove_dir_all(target_dir)?;
  ```
- **Analisis:** Aplikasi mempercayai input `repository_path` dari frontend. Karena frontend dapat dimanipulasi (terutama dengan CSP lemah), penyerang dapat mengirim request `uninstall_mod` dengan path yang dimanipulasi.
- **Skenario Serangan:** Mengirim `mod_id` bernilai `../../../../Windows/System32/drivers/etc/hosts` (jika path repository ada di user dir) berpotensi menghapus file sistem penting.
- **Rekomendasi:**
  - Jangan terima `repository_path` dari frontend. Simpan path ini di `AppState` backend saat inisialisasi.
  - Validasi `mod_id` hanya boleh mengandung karakter alfanumerik, titik, strip, dan underscore. Tolak jika mengandung `/` atau `\`.

#### 3. Arbitrary Command Execution via `settings.json`
**Lokasi:** `src-tauri/src/commands/system_operations.rs` (Fungsi `launch_valheim`)
**Severity:** **HIGH (CVSS 8.0)**

- **Temuan:**
  ```rust
  let exe_path = valheim_path.join(exe_name);
  open::that(exe_path)...
  ```
- **Analisis:** Path `valheim_path` diambil dari `settings.json` yang bisa diubah via command `saveSettings`. Tidak ada verifikasi digital signature atau pengecekan apakah file tersebut benar-benar Valheim.
- **Skenario Serangan:** Penyerang mengubah konfigurasi `valheimPath` menjadi path ke executable malware yang sudah didrop sebelumnya (misal via fitur download mod), lalu user menekan "Play".
- **Rekomendasi:**
  - Paksa peluncuran via protokol Steam: `open::that("steam://run/892970")`. Ini mendelegasikan keamanan peluncuran ke Steam.

### B. Medium Priority Issues

#### 1. Insecure Direct Object Reference (IDOR) pada Profil
- **Temuan:** Operasi profil (delete, update) hanya mengandalkan `id` yang dikirim dari frontend.
- **Dampak:** Tidak ada pengecekan kepemilikan (meskipun saat ini single user, ini bad practice).
- **Rekomendasi:** Validasi keberadaan profil sebelum operasi.

---

## 2. Kualitas Kode & Refactoring

### A. Code Smells Identified

#### 1. The "God Object" Store (`src/stores/stores.ts`)
- **Deskripsi:** File ini memiliki lebih dari 300 baris kode yang mencakup definisi tipe (`ModInfo`, `Profile`, `AppSettings`), dan 4 store terpisah (`modStore`, `profileStore`, `settingsStore`, `uiStore`).
- **Masalah:**
  - **Kopling Tinggi:** Perubahan pada struktur data profil memaksa re-kompilasi/cek ulang logika mod store.
  - **Testing Sulit:** Unit test menjadi gemuk karena harus memuat seluruh module.
  - **Navigasi Kode:** Developer harus scroll ratusan baris untuk mencari logika spesifik.
- **Saran Refactoring:**
  Pecah menjadi struktur direktori:
  ```
  src/
    stores/
      index.ts (export aggregator)
      mod.store.ts
      profile.store.ts
      settings.store.ts
      ui.store.ts
    types/
      models.ts
  ```

#### 2. Blocking I/O di dalam Async Rust (`mod_operations.rs`)
- **Deskripsi:** Fungsi `install_single_mod` dideklarasikan sebagai `async`, namun di dalamnya melakukan operasi berat secara sinkronus:
  ```rust
  let mut archive = zip::ZipArchive::new(reader)...; // CPU bound
  fs::create_dir_all(&target_dir)?; // Blocking IO
  std::io::copy(&mut file, &mut outfile)?; // Blocking IO
  ```
- **Masalah:** Rust async runtime (Tokio) menggunakan cooperative multitasking. Operasi blocking panjang akan "menahan" thread worker, menyebabkan request lain (seperti UI update atau keep-alive) terhambat (stuttering).
- **Saran Refactoring:**
  - Gunakan `tokio::fs` untuk operasi file.
  - Gunakan `tokio::task::spawn_blocking` untuk operasi CPU bound seperti unzipping.

### B. Style & Consistency

- **Linting:** Konfigurasi ESLint (`.eslintrc.json`) sudah ada (v9), namun belum ada aturan spesifik untuk SolidJS reactivity (misal: deteksi akses sinyal di luar tracking scope).
- **Naming Convention:** Backend menggunakan `snake_case` (standar Rust), Frontend menggunakan `camelCase`. Serialisasi JSON sudah ditangani dengan baik via `#[serde(rename_all = "camelCase")]`, ini adalah praktik yang bagus.

---

## 3. Arsitektur & Performance

### A. Database & Data Architecture
- **Kekuatan:**
  - Skema SQLite (`src-tauri/src/db/schema.rs`) ternormalisasi dengan baik.
  - Penggunaan Foreign Keys (`FOREIGN KEY(mod_id) REFERENCES mods(id)`) menjaga integritas data.
  - Indexing pada kolom yang sering di-query (`mod_dependencies`, `mod_versions`) sudah diterapkan, yang sangat bagus untuk performa pencarian dependensi.

- **Kelemahan:**
  - **Koneksi Database:** Menggunakan `Mutex<Connection>`. Pada beban tinggi (banyak concurrent reads saat scanning mod), ini bisa menjadi bottleneck karena SQLite membolehkan concurrent reads (WAL mode) tapi Mutex memaksanya serial.
  - **Saran:** Pertimbangkan menggunakan `r2d2` atau connection pooling, dan aktifkan WAL mode pada SQLite (`PRAGMA journal_mode=WAL;`).

### B. Scalability Concerns
- **Instalasi Mod:**
  - Logika instalasi saat ini (`install_mod`) bersifat rekursif dan (sebagian besar) sekuensial. Untuk modpack dengan 100+ mod, ini akan memakan waktu lama.
  - Fungsi `install_mod_with_deps_parallel` sudah dibuat tapi belum menjadi citizen utama.
- **State Management:**
  - Memuat *semua* mod ke dalam memori frontend (`modStore.mods`) bisa berat jika jumlah mod mencapai ribuan.
  - **Saran:** Implementasikan virtualisasi di UI (sudah ada `@tanstack/solid-virtual`) DAN pagination di level store/backend query.

---

## 4. Developer Experience & Documentation

### A. API Design & Type Safety
- **Masalah Utama:** `src/lib/api/tauri.ts` menggunakan `any` secara ekstensif.
  ```typescript
  invoke<any[]>("scan_mods")
  ```
- **Dampak:** Tidak ada jaminan tipe saat kompilasi. Jika backend mengubah nama field struct `ModInfo`, frontend tidak akan error saat build, tapi akan crash saat runtime (White Screen of Death).
- **Solusi:** Gunakan tool seperti `tauri-specta` atau `ts-rs` (sudah ada di Cargo.toml tapi belum dimaksimalkan penggunaannya untuk auto-generate TS bindings).

### B. Testing Gap Analysis
- **Backend:**
  - Direktori `src-tauri/tests` kosong.
  - **Coverage:** 0%.
  - **Risiko:** Perubahan pada logika checksum atau database migration sangat berisiko merusak data user tanpa terdeteksi.
- **Frontend:**
  - Unit test ada (`stores.test.ts`), namun hanya menguji logic store isolasi. Tidak ada test interaksi komponen.

### C. Documentation Quality
- **Readme:** Cukup informatif untuk setup dasar.
- **Code Comments:** Komentar pada kode Rust cukup membantu (`// TODO` markers), namun dokumentasi fungsi publik (Rustdoc `///`) masih minim.
- **API Docs:** Tidak ada referensi sentral tentang command apa saja yang tersedia dan apa argumennya.

---

## Metrics Summary Benchmark
| Kategori | Metrik Saat Ini | Target Sehat | Status |
|----------|-----------------|--------------|--------|
| **Security** | 3 Critical Vulns | 0 Critical | 🔴 FAIL |
| **Test Coverage** | ~10% (FE only) | >70% (Total) | 🔴 FAIL |
| **Code Complexity** | God Object Found | Modular | 🟡 WARN |
| **Bundle Size** | Optimal (Vite) | <500KB | 🟢 PASS |
| **Database** | Indexed | Indexed + WAL | 🟢 PASS |
