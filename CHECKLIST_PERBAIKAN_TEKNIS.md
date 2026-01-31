# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Tauri FS Scope:** Ubah `tauri.conf.json` `fs: { scope: ["**"] }` menjadi restrictive (hanya `$APP_DATA/*` dan `$RESOURCE/*`).
- [ ] [SECURITY] **Tauri Shell Scope:** Nonaktifkan `shell: { open: true }` atau batasi hanya untuk URL tertentu. Hindari eksekusi arbitrary binary.
- [ ] [SECURITY] **CSP Enforcement:** Set `csp` di `tauri.conf.json` menjadi string valid (e.g., `default-src 'self'; img-src 'self' asset: data: https:;`).
- [ ] [SECURITY] **Path Traversal Fix:** Sanitasi input `mod_id` di `mod_operations.rs` sebelum menggabungkan dengan path. Gunakan `canonicalize()` dan cek prefix.
- [ ] [BUG] **Fix Panic Risk:** Ganti `path.file_name().unwrap()` di `mod_operations.rs` dengan error handling yang aman (safe unwrap).
- [ ] [SECURITY] **Secure Launch:** Ubah implementasi `launch_valheim` untuk menggunakan protokol `steam://run/892970` daripada mengeksekusi binary `.exe` langsung.
- [ ] [BUG] **Fix Test Script:** Perbaiki konfigurasi `npm run test` (pastikan vitest terinstall dan path benar) agar CI bisa berjalan.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih dari kerentanan High/Critical.
- [ ] Manual penetration test untuk path traversal gagal (aman).
- [ ] `unwrap()` dihapus dari hot paths di Rust.
- [ ] `npm run test` pass (hijau).

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Split God Object:** Pecah `src/stores/stores.ts` menjadi `mod.store.ts`, `profile.store.ts`, `settings.store.ts`, `ui.store.ts`.
- [ ] [ARCH] **Service Layer:** Buat layer `src/services/` untuk membungkus pemanggilan `tauriCommands`. Store tidak boleh import `@lib/api/tauri` langsung.
- [ ] [ARCH] **DB Concurrency:** Implementasikan SQLite WAL mode atau connection pooling di `main.rs` untuk menghindari lock contention.
- [ ] [PERF] **Async Scan:** Refactor `scan_mods` di backend agar tidak memblokir thread utama (gunakan `tokio::fs` atau `spawn_blocking`).
- [ ] [DX] **Restore Config:** Buat direktori `src/config` dan file konfigurasi yang hilang sesuai referensi alias `@config`.

**Definition of Done untuk Priority 2:**
- [ ] Tidak ada file source code >200 baris yang melakukan >2 tanggung jawab berbeda.
- [ ] UI tidak freeze saat scanning mods (non-blocking).
- [ ] Struktur direktori frontend mengikuti best practice (stores/services separation).

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] **Contributing Guide:** Buat `CONTRIBUTING.md` berisi panduan setup, coding convention, dan PR process.
- [ ] [DOCS] **API Docs:** Dokumentasikan input/output setiap Tauri Command di `src-tauri/README.md` atau via komentar Rustdoc.
- [ ] [TEST] **Backend Tests:** Tambahkan integration tests di folder `src-tauri/tests` untuk command utama (`install_mod`, `profile_ops`).
- [ ] [STYLE] **ESLint Migration:** Migrasi `.eslintrc.json` (legacy) ke `eslint.config.js` (flat config) untuk kompatibilitas ESLint v9.
- [ ] [DX] **Pre-commit Hooks:** Setup Husky untuk menjalankan linting dan type checking sebelum commit.

**Definition of Done untuk Priority 3:**
- [ ] Coverage test meningkat (target awal 20%).
- [ ] Developer baru bisa setup project <15 menit dengan membaca `CONTRIBUTING.md`.
- [ ] Linter berjalan otomatis dan konsisten.

## Progress Tracking
- **Priority 1:** ⬜ 0/7 completed (Target: [Date + 3 Days])
- **Priority 2:** ⬜ 0/5 completed (Target: [Date + 2 Weeks])
- **Priority 3:** ⬜ 0/5 completed (Target: [Date + 4 Weeks])

## Notes & Dependencies
- Perbaikan Priority 1 memerlukan audit ulang manual setelah implementasi.
- Refactoring frontend (P2) mungkin menyebabkan regresi sementara, perlu testing UI menyeluruh.
