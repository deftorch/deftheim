# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Restrict File System Scope**: Update `tauri.conf.json` `fs` scope. Jangan gunakan `["**"]`. Batasi hanya ke direktori aplikasi data, game path, dan download path yang spesifik.
- [ ] [SECURITY] **Implement CSP**: Set Content Security Policy di `tauri.conf.json` untuk membatasi sumber script dan style (e.g., `default-src 'self'; img-src 'self' https://cdn.thunderstore.io`).
- [ ] [SECURITY] **Sanitize Path Inputs**: Validasi `repository_path` di `scan_mods` dan `install_mod` (Rust). Pastikan path tersebut berada dalam whitelist direktori yang diizinkan user.
- [ ] [SECURITY] **Secure Launch**: Ubah `launch_valheim` untuk menggunakan protokol Steam (`steam://run/892970`) daripada menjalankan executable langsung, atau verifikasi signature executable sebelum run.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review pass.
- [ ] Konfigurasi Tauri divalidasi ketat.
- [ ] Test case dibuat untuk mencoba path traversal (harus gagal).

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [PERF] **Fix Blocking I/O**: Refactor `scan_mods` dan operasi file lainnya di backend untuk menggunakan `tokio::fs` atau `spawn_blocking`.
- [ ] [REFACTOR] **Split Frontend Stores**: Pecah `src/stores/stores.ts` menjadi modul terpisah (`modStore.ts`, `profileStore.ts`, `settingsStore.ts`, `uiStore.ts`).
- [ ] [DX] **Type-Safe API**: Buat wrapper `invoke` yang strongly-typed di `src/lib/api/tauri.ts`. Gunakan interface yang match dengan struct Rust (via `ts-rs`).
- [ ] [TEST] **Backend Unit Tests**: Tambahkan unit test di `src-tauri/tests` atau `mod_operations.rs` untuk memverifikasi logika parsing manifest dan checksum.

**Definition of Done untuk Priority 2:**
- [ ] Tidak ada lag UI saat scanning mod folder besar.
- [ ] Stores terorganisir modular.
- [ ] `any` type dihilangkan dari API calls utama.
- [ ] Backend test coverage minimal untuk happy path.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [QUALITY] **Remove Unwraps**: Ganti semua usage `.unwrap()` di kode Rust dengan proper error handling (`?` operator atau `match`).
- [ ] [FEATURE] **Parallel Install Unification**: Gabungkan logika `install_mod` dan `install_mod_with_deps_parallel` agar default install juga cepat.
- [ ] [DOCS] **Architecture Diagram**: Buat diagram alur data di `docs/ARCHITECTURE.md`.
- [ ] [UI] **Error Codes**: Implementasi mapping error code dari backend ke pesan user-friendly yang terlokalisasi di frontend.

**Definition of Done untuk Priority 3:**
- [ ] `cargo check` / `clippy` bersih dari warning unwrap.
- [ ] Dokumentasi arsitektur tersedia.
- [ ] User mendapatkan pesan error yang jelas (bukan raw string exception).

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes & Dependencies
- **Dependency:** Perubahan pada `tauri.conf.json` mungkin memerlukan restart dev server.
- **Risk:** Membatasi scope `fs` mungkin memblokir fitur jika user menyimpan mod di lokasi custom yang tidak terduga. Perlu mekanisme "Pick Folder" yang mengupdate scope allowlist secara dinamis (jika Tauri mendukung) atau guide user.
