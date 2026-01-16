# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Fix Tauri Config**: Update `tauri.conf.json`
    - [ ] Set `csp` string yang ketat (bukan `null`).
    - [ ] Batasi `fs` scope ke `$APP_DATA` dan path Valheim spesifik.
    - [ ] Hapus permission `shell: { open: true }` atau batasi dengan scope regex.
- [ ] [SECURITY] **Backend Input Validation**: Refactor `mod_operations.rs`
    - [ ] Validasi `repository_path` di `scan_mods` dan `install_mod` (Path Traversal).
    - [ ] Validasi `url` di `install_mod` (SSRF).
- [ ] [BUG] **Fix API Mismatch**: Sinkronisasi `src/lib/api/tauri.ts`
    - [ ] Update `scanMods` untuk mengirim `repositoryPath`.
    - [ ] Update `installMod` untuk mengirim `repositoryPath`, `modId`, `url`.
- [ ] [SECURITY] **Secure Launch**: Update `launch_valheim` di `system_operations.rs`
    - [ ] Ganti `open::that` dengan protokol `steam://run/892970` atau command eksekusi yang tersanitasi.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review pass.
- [ ] Fitur scan & install mod berfungsi end-to-end tanpa error.
- [ ] Tidak ada akses filesystem di luar direktori yang diizinkan.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [QUALITY] **Refactor Stores**: Pecah `src/stores/stores.ts`
    - [ ] Buat file terpisah: `src/stores/mod.store.ts`, `profile.store.ts`, `settings.store.ts`, `ui.store.ts`.
- [ ] [BACKEND] **Panic Safety**: Audit `unwrap()`
    - [ ] Ganti semua `.unwrap()` di `src-tauri/src` dengan error handling `?` dan `AppError`.
- [ ] [FEATURE] **Implement Profile Operations**: Isi fungsi kosong di `profile_operations.rs`
    - [ ] Implementasi `update_profile`, `delete_profile`, `switch_profile`.
- [ ] [DOCS] **Fix Documentation**:
    - [ ] Buat `CONTRIBUTING.md`.
    - [ ] Koreksi `DEVELOPMENT.md` terkait struktur folder `tests/`.

**Definition of Done untuk Priority 2:**
- [ ] Store terpecah dan tes store berjalan sukses.
- [ ] Backend bebas dari `unwrap()` yang berpotensi panic.
- [ ] Dokumentasi akurat dan lengkap.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [TEST] **Add Integration Tests**:
    - [ ] Buat tes integrasi Rust di `src-tauri/tests`.
- [ ] [DX] **Strict TypeScript**:
    - [ ] Hapus `// @ts-ignore` di komponen.
    - [ ] Perbaiki tipe data yang longgar.
- [ ] [PERF] **Async I/O**:
    - [ ] Refactor `scan_mods` untuk menggunakan `tokio::fs` atau `spawn_blocking` sepenuhnya.

**Definition of Done untuk Priority 3:**
- [ ] Test coverage meningkat >50%.
- [ ] Type checking strict mode enabled tanpa error.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/3 completed

## Notes & Dependencies
- Perbaikan API Mismatch (P1) memblokir pengujian manual fitur modding.
- Implementasi Profile Operations (P2) diperlukan sebelum fitur switch profile bisa dites.
