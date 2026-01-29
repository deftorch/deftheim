# Laporan Audit Teknis - Deftheim

## Ringkasan Eksekutif
- [x] **3-5 Temuan Paling Kritis:**
    1.  **Critical Security Misconfiguration**: Konfigurasi `tauri.conf.json` memberikan akses penuh ke file system (`fs: ["**"]`) dan eksekusi shell tanpa batas, serta CSP diset ke `null`. Ini adalah pelanggaran keamanan "Class A" yang memungkinkan RCE (Remote Code Execution) trivial jika terjadi XSS.
    2.  **Runtime Panic Risk**: Penggunaan `.unwrap()` pada `src-tauri/src/commands/mod_operations.rs` (baris 49) tanpa pengecekan `Option`. Jika `path` berakhir dengan `..` atau root, aplikasi backend akan crash total (panic) dan menutup window.
    3.  **Broken Development Tools**: Skrip `npm run test` gagal total karena binary `vitest` hilang, dan `npm run lint` gagal karena inkompatibilitas konfigurasi ESLint v9. Ini berarti tidak ada *gatekeeper* kualitas kode saat ini.
    4.  **Blocking I/O in Async**: Backend command `scan_mods` menggunakan operasi blocking (`std::fs`, `WalkDir`) di dalam fungsi `async`. Pada library mod yang besar (500+ mods), ini akan memblokir *async executor* Tokio, menyebabkan UI freeze total selama scanning.
    5.  **"God Object" State Management**: `src/stores/stores.ts` menggabungkan state untuk Mod, Profile, Settings, dan UI dalam satu file >300 baris. Perubahan kecil pada fitur "Settings" memaksa re-evaluasi pada modul "Mod List", meningkatkan risiko regresi.

- [x] **Overall Health Score:**
    -   **Security**: 2/10 (Critical Vulnerabilities Present, High Risk)
    -   **Quality**: 4/10 (Linting/Tests broken, High Complexity in Core Modules)
    -   **Architecture**: 6/10 (Stack Modern & Solid, Implementation Details Poor)
    -   **DX**: 3/10 (Broken tooling, Decent docs but misleading structure)

- [x] **Timeline Estimasi Fixes**:
    -   **Phase 1 (Critical Security & Crash Fixes)**: 3 Hari.
    -   **Phase 2 (Tooling & Foundation)**: 1 Minggu.
    -   **Phase 3 (Refactoring & Architecture)**: 3-4 Minggu.

## 1. Keamanan & Bug Analysis

### Critical Issues

#### 1. Tauri Security Scope Misconfiguration
**Lokasi:** `src-tauri/tauri.conf.json`
**Severity:** Critical (CVSS 9.0)

Saat ini konfigurasi keamanan Tauri sangat longgar:
```json
// KODE SAAT INI (BERBAHAYA)
"fs": {
  "scope": ["**"]  // Mengizinkan akses ke SELURUH file system pengguna
},
"shell": {
  "open": true     // Mengizinkan membuka file/program apa saja
},
"csp": null        // Tidak ada Content Security Policy
```

**Rekomendasi Perbaikan:**
Batasi scope hanya ke direktori yang diperlukan dan terapkan CSP strict.
```json
// KODE YANG DISARANKAN
"fs": {
  "scope": ["$APP_DATA/*", "$RESOURCE/*"]
},
"shell": {
  "open": false // Atau whitelist URL tertentu saja
},
"csp": "default-src 'self'; img-src 'self' asset: https://cdn.thunderstore.io; style-src 'self' 'unsafe-inline';"
```

#### 2. Path Traversal via `scan_mods`
**Lokasi:** `src-tauri/src/commands/mod_operations.rs`
**Severity:** High

Fungsi `scan_mods` menerima `repository_path` langsung dari input frontend tanpa validasi. Penyerang bisa mengirim path seperti `C:\Windows\System32` atau `/etc/passwd`.

```rust
// KODE SAAT INI
#[tauri::command]
pub async fn scan_mods(repository_path: String) -> Result<Vec<ModInfo>> {
    let repo_path = Path::new(&repository_path); // Langsung dipakai
    // ...
}
```

**Rekomendasi:** Gunakan `canonicalize()` dan pastikan path dimulai dengan base path yang diizinkan (misal folder instalasi game atau AppData).

#### 3. Unchecked Unwrap (Panic Risk)
**Lokasi:** `src-tauri/src/commands/mod_operations.rs`
**Severity:** Medium (Availability Impact)

```rust
// KODE SAAT INI
let id = path.file_name().unwrap().to_string_lossy().to_string();
```
Jika `path` adalah root directory atau path khusus (`..`), `file_name()` mengembalikan `None`. `.unwrap()` akan mematikan aplikasi seketika.

**Rekomendasi:** Gunakan `unwrap_or_default()` atau proper error handling.
```rust
let id = path.file_name()
    .ok_or(AppError::InvalidPath)?
    .to_string_lossy()
    .to_string();
```

#### 4. SSRF via `install_mod`
**Lokasi:** `src-tauri/src/commands/mod_operations.rs`
**Severity:** High

Fungsi `install_mod` menerima parameter `url`. Tidak ada validasi domain. Frontend yang terkompromi (misal via XSS) bisa menyuruh backend mengunduh file dari server penyerang (malware) atau melakukan scanning port internal.

### Medium Priority Issues
-   **API Mismatch**: Wrapper frontend `scanMods` (di `src/lib/api/tauri.ts`) memanggil command `invoke("scan_mods")` tanpa argumen. Backend mengharapkan argument `repository_path`. Ini bug fungsional pasti gagal.
-   **Vulnerable Dependencies**: `seroval` (dependensi `solid-js`) memiliki histori kerentanan. Perlu audit manual atau update versi framework.

### Low Priority Issues
-   **Weak Heuristics**: Deteksi author mod menggunakan `split('-')` sangat rapuh. Contoh: Mod bernama `My-Mod-v1.0` akan dianggap authornya `My`, tapi `SuperMod` (tanpa dash) akan dianggap authornya `Unknown` atau error.

## 2. Kualitas Kode & Refactoring

### Code Smells Identified

#### 1. The "God Object" (`stores.ts`)
File `src/stores/stores.ts` melanggar Single Responsibility Principle secara ekstrim.
-   **Lines**: >300
-   **Responsibilities**:
    1.  Mod List State & Logic (CRUD, Filtering)
    2.  Profile State & Logic (Active Profile, Switching)
    3.  Settings State (Persistensi konfigurasi)
    4.  UI State (Sidebar toggle, navigation)
-   **Dampak**: Menambah fitur baru (misal: "Download Queue") akan semakin memperbesar file ini, meningkatkan kompleksitas kognitif dan risiko bug regresi.

#### 2. Blocking I/O in Async Context
Kode Rust backend mencampur paradigma async (Tokio) dengan sync (std::fs).
```rust
// Code Smell
#[tauri::command]
pub async fn scan_mods(...) {
    // std::fs::read_dir adalah operasi BLOCKING.
    // Ini akan menahan thread OS yang seharusnya melayani task async lain.
    for entry in std::fs::read_dir(repo_path)? { ... }
}
```
**Perbaikan**: Gunakan `tokio::fs::read_dir` atau wrap blok sinkronus dalam `task::spawn_blocking`.

#### 3. SQL Query Hardcoding
Query SQL tersebar di dalam logic Rust sebagai string literal.
```rust
conn.execute("INSERT OR IGNORE INTO mods ... VALUES (?1, ...)", ...)?;
```
Ini menyulitkan maintenance, testing query terpisah, dan review skema database. Sebaiknya gunakan constants atau file `.sql` terpisah (misal dengan `sqlx` macro, meski `rusqlite` lebih ringan).

### Style & Consistency Issues
-   **Linting Config Broken**: `.eslintrc.json` ada, tapi `eslint` v9 terinstall. Format file tidak kompatibel, menyebabkan linter tidak jalan sama sekali. Project seolah-olah "bersih" padahal tidak diperiksa.
-   **Import Path Inconsistency**: Campuran antara absolute imports `@lib/...` dan relative imports `../../`. Sebaiknya standarisasi menggunakan alias path `@/...`.

## 3. Arsitektur & Performance

### Performance Bottlenecks
-   **Serial Processing**: `scan_mods` memproses folder satu per satu. I/O disk adalah bottleneck utama. Tidak ada paralelisasi.
    -   *Current*: 100 mods * 10ms (read manifest) = 1s delay (blocking).
    -   *Target*: Parallel processing bisa menurunkan ini ke <200ms.
-   **Database Locking**: `Arc<Mutex<Connection>>` berarti hanya satu thread yang bisa akses DB dalam satu waktu. Untuk aplikasi desktop single-user ini oke, tapi jika ada background sync + UI read bersamaan, UI bisa stutter.

### Architecture Improvements
-   **Frontend Service Layer**: Saat ini komponen UI memanggil `stores`, dan `stores` memanggil `tauriCommands` (API wrapper) yang di-hardcode.
    -   *Masalah*: Tidak bisa menulis unit test untuk store tanpa me-mock modul global `tauriCommands`.
    -   *Solusi*: Inject `IApiClient` ke dalam store saat inisialisasi.
-   **Repo Pattern (Backend)**: Pisahkan logic database dari logic command. Buat `struct ModRepository` yang menangani semua query SQL.

## 4. Developer Experience & Documentation

### API Design Issues
-   **Inconsistent Naming**:
    -   Backend: `scan_mods` (snake_case) - Standard Rust.
    -   Frontend Wrapper: `scanMods` (camelCase) - Standard JS.
    -   Tapi parameter payload seringkali mismatch karena serialisasi otomatis Tauri kadang membingungkan jika tidak pakai `#[serde(rename_all = "camelCase")]`.

### Testing Gaps
-   **Missing Binary**: `vitest` tidak bisa dijalankan. Ini blocker utama untuk TDD atau CI.
-   **Test Folder Missing**: Dokumentasi menunjuk ke folder `tests/` yang tidak ada. Developer baru akan bingung mencari contoh test.

### Documentation Quality
-   **README**: Cukup baik untuk end-user.
-   **Developer Docs**: Perlu update signifikan terkait setup environment testing yang sebenarnya.
-   **Inline Docs**: Kode Rust minim komentar pada fungsi-fungsi kompleks.

## Metrics Summary
-   **Security**: **2/10**
    -   Vulnerabilities: 3 Critical (FS Scope, Shell, CSP), 2 High (SSRF, Path Traversal).
-   **Quality**: **4/10**
    -   Code Coverage: 0% (System broken).
    -   Linting: 0% (Config broken).
    -   Complexity: High (God Objects present).
-   **Performance**: **5/10**
    -   Frontend: Cepat (SolidJS).
    -   Backend: Suboptimal (Blocking I/O).
-   **DX**: **3/10**
    -   Onboarding: Sulit karena tools standar (`npm test`) tidak jalan.
    -   Docs Accuracy: 50%.
