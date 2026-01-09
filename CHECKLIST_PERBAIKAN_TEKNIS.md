# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs (broken features)

- [ ] **[SECURITY] Fix Tauri Config Vulnerabilities** (`src-tauri/tauri.conf.json`)
    - [ ] Set `csp` ke nilai restrictive (e.g., `default-src 'self'; img-src 'self' https://cdn.thunderstore.io`).
    - [ ] Batasi scope `fs` hanya ke direktori yang diperlukan (`$APP_DATA`, `$DOWNLOADS`), jangan `["**"]`.
- [ ] **[SECURITY] Fix Path Traversal in Backend** (`src-tauri/src/commands/mod_operations.rs`)
    - [ ] Validasi `repository_path` agar selalu berada di dalam direktori yang diizinkan.
    - [ ] Sanitasi `mod_id` untuk mencegah karakter traversal (`../`, `..\\`) sebelum join path.
- [ ] **[BUG] Fix `scan_mods` Argument Mismatch**
    - [ ] Update `src/lib/api/tauri.ts` agar `scanMods` mengirimkan `repositoryPath` yang diambil dari settings store.
    - [ ] ATAU Update `scan_mods` di Rust untuk mengambil path dari DB/State internal tanpa perlu dikirim frontend.
- [ ] **[SECURITY] Secure Game Launch** (`src-tauri/src/commands/system_operations.rs`)
    - [ ] Ubah `launch_valheim` untuk menggunakan protokol Steam (`steam://run/892970`) daripada menjalankan executable langsung.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review pass.
- [ ] `scan_mods` berfungsi normal (mod list muncul).
- [ ] Path traversal test cases gagal (aman).

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Refactoring utama, perbaikan arsitektur dasar

- [ ] **[REFACTOR] Split God Object Store** (`src/stores/stores.ts`)
    - [ ] Pecah menjadi `mod.store.ts`, `profile.store.ts`, `settings.store.ts`.
    - [ ] Update import path di seluruh komponen.
- [ ] **[ARCH] Fix App Initialization Race Condition** (`src/App.tsx`)
    - [ ] Ubah `Promise.all` menjadi sequential chain: `await loadSettings()` -> `await Promise.all([loadMods(), loadProfiles()])`.
    - [ ] Pastikan `scanMods` hanya dipanggil setelah path repositori valid tersedia.
- [ ] **[TEST] Add Backend Tests**
    - [ ] Buat `src-tauri/tests` folder.
    - [ ] Tambahkan unit test untuk `mod_operations` (terutama logic install dan checksum).
- [ ] **[FEAT] Implement Input Validation Helper** (`src-tauri/src/utils/validation.rs`)
    - [ ] Implementasi fungsi `validate_path(path: &str) -> Result<PathBuf>`.
    - [ ] Implementasi fungsi `validate_mod_id(id: &str) -> bool`.

**Definition of Done untuk Priority 2:**
- [ ] Tidak ada file TypeScript > 200 baris untuk logic store.
- [ ] App start up stabil tanpa error di console (terkait race condition).
- [ ] Minimal 1 test suite backend berjalan.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** DX, Dokumentasi, Type Safety

- [ ] **[DX] Strict Types for Tauri API** (`src/lib/api/tauri.ts`)
    - [ ] Ganti `any` dengan interface yang sesuai (e.g., `ModInfo`, `Profile`, `AppSettings`).
    - [ ] Gunakan `ts-rs` di Rust untuk generate TypeScript types secara otomatis (opsional tapi disarankan).
- [ ] **[PERF] Optimize File I/O**
    - [ ] Refactor `scan_mods` untuk menggunakan `tokio::fs` atau `spawn_blocking`.
- [ ] **[DOCS] Create Developer Documentation**
    - [ ] Buat `CONTRIBUTING.md` (setup guide, coding convention).
    - [ ] Buat `CHANGELOG.md`.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/3 completed
