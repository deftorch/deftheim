# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Menutup celah keamanan yang memungkinkan RCE, XSS, atau kerusakan data sistem.

- [ ] **[SECURITY] Perketat CSP di `tauri.conf.json`**
    - Set `default-src 'self'`; `img-src 'self' asset: https://*.thunderstore.io`; `style-src 'self' 'unsafe-inline'`.
    - Hapus `null`.
- [ ] **[SECURITY] Batasi Scope Filesystem (`fs`)**
    - Ubah scope `["**"]` menjadi whitelist spesifik: `["$APP_DATA/*", "$RESOURCE/*", "path/to/valheim/*"]`.
    - Implementasikan validasi path di backend untuk memastikan operasi file tidak keluar dari direktori yang diizinkan (cegah Path Traversal).
- [ ] **[SECURITY] Validasi Input Command Rust**
    - Refactor `scan_mods`, `install_mod`, `delete_profile` untuk memvalidasi input path/ID sebelum diproses.
    - Pastikan `url` yang didownload berasal dari domain terpercaya (Thunderstore).
- [ ] **[BUG] Fix `scan_mods` Invocation**
    - Perbaiki wrapper `src/lib/api/tauri.ts` agar mengirimkan parameter `repository_path` yang valid ke backend.

**Definition of Done untuk Priority 1:**
- [ ] `tauri.conf.json` telah dikonfigurasi dengan prinsip *least privilege*.
- [ ] Pen test sederhana (coba path traversal `../`) gagal.
- [ ] Aplikasi berjalan normal dengan CSP ketat.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Meningkatkan stabilitas, tipe data, dan performa dasar aplikasi.

- [ ] **[ARCH] Refactor "God Store" (`stores.ts`)**
    - Pecah menjadi file terpisah: `modStore.ts`, `profileStore.ts`, `settingsStore.ts`.
- [ ] **[DX] Implementasi Type Safety pada API Wrapper**
    - Hapus penggunaan `any` di `src/lib/api/tauri.ts`.
    - Buat interface TypeScript yang 1:1 dengan struct Rust (`ModInfo`, `Profile`).
- [ ] **[PERF] Non-blocking I/O di Rust**
    - Bungkus operasi `fs::read_dir`, `zip::extract`, dan `WalkDir` di dalam `tauri::async_runtime::spawn_blocking` untuk mencegah UI freeze.
- [ ] **[FEAT] Integrasi Launch via Steam Protocol**
    - Ubah `launch_valheim` untuk mendukung opsi `steam://run/892970` selain direct executable, untuk kompatibilitas overlay yang lebih baik.

**Definition of Done untuk Priority 2:**
- [ ] Kode frontend terorganisir per domain.
- [ ] Tidak ada `any` di layer komunikasi API.
- [ ] UI tetap responsif saat scanning 100+ mod.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Peningkatan UX, dokumentasi, dan fitur lanjutan.

- [ ] **[UX] Perbaiki Heuristik Deteksi Author**
    - Gunakan `manifest.json` sebagai source of truth utama daripada parsing nama folder.
- [ ] **[TEST] Tambah Unit Test Backend**
    - Buat test case untuk `mod_operations` (mock filesystem).
- [ ] **[DOCS] Lengkapi README & Contributing Guide**
    - Tambahkan instruksi setup development yang jelas.
    - Dokumentasikan arsitektur store dan command flow.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/3 completed

## Notes
- Perbaikan CSP mungkin memblokir beberapa asset gambar jika tidak di-whitelist dengan benar. Test dengan berbagai icon mod.
- Refactoring store memerlukan penyesuaian import di seluruh komponen frontend.
