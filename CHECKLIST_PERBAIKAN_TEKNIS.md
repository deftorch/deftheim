# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, data loss risks.

- [ ] **[SECURITY]** Fix Unrestricted FS Access (`tauri.conf.json`)
  - Batasi scope `plugins.fs` hanya ke `$APP_DATA/*` dan direktori game yang relevan.
  - Hapus wildcard global `["**"]`.
- [ ] **[SECURITY]** Implement Content Security Policy (CSP)
  - Set `app.security.csp` di `tauri.conf.json` dengan policy yang ketat (e.g., allow `thunderstore.io`).
- [ ] **[SECURITY]** Fix Path Traversal di `scan_mods` (Rust)
  - Validasi input `repository_path` di backend sebelum memproses file system.
  - Pastikan path berada dalam whitelist direktori yang aman.
- [ ] **[SECURITY]** Fix SSRF Risk di `install_mod` (Rust)
  - Validasi URL input terhadap allowlist domain (misal: `*.thunderstore.io`).
  - Tolak URL yang mengarah ke localhost atau private IP.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan manual security review bersih dari isu kritikal.
- [ ] Konfigurasi Tauri divalidasi aman.
- [ ] Input validation test cases pass (unit tests).

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, code stability, testing infrastructure.

- [ ] **[REFACTOR]** Modularisasi State Management (`stores.ts`)
  - Pecah file `src/stores/stores.ts` menjadi modul terpisah (`mod.store.ts`, `profile.store.ts`, dll).
  - Pastikan tidak ada circular dependency.
- [ ] **[QUALITY]** Hapus Penggunaan `.unwrap()` di Backend
  - Refactor kode Rust untuk menggunakan `match` atau `?` operator (error propagation).
  - Implementasi proper error types di `AppError`.
- [ ] **[PERF]** Optimize `scan_mods` Performance
  - Pindahkan operasi `WalkDir` ke dalam `tokio::task::spawn_blocking` untuk mencegah blocking pada async runtime.
- [ ] **[TEST]** Inisialisasi Integration Tests
  - Buat folder `tests/` yang sebenarnya.
  - Tambahkan minimal 1 integration test flow (e.g., Scan -> List Mods).

**Definition of Done untuk Priority 2:**
- [ ] Store frontend terpecah dan aplikasi tetap berjalan normal (no regression).
- [ ] Tidak ada panic/crash saat runtime error di backend.
- [ ] Test suite dapat dijalankan via `npm test` atau `cargo test`.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Developer experience, documentation, minor improvements.

- [ ] **[DOCS]** Perbaiki Discrepancy Dokumentasi
  - Update `DEVELOPMENT.md` agar sesuai dengan struktur proyek (hapus referensi `tests/` phantom).
  - Perbaiki link broken di `README.md`.
- [ ] **[DOCS]** Buat `CONTRIBUTING.md`
  - Tambahkan panduan kontribusi yang hilang.
- [ ] **[DX]** Improve Type Safety
  - Tambahkan validasi runtime (e.g., Zod) untuk respon API Tauri di frontend.
- [ ] **[FEAT]** Enhance Mod Parsing
  - Improve logika parsing author di `scan_mods` agar lebih akurat membaca `manifest.json`.

**Definition of Done untuk Priority 3:**
- [ ] Dokumentasi lengkap dan akurat.
- [ ] Onboarding developer baru bisa dilakukan < 15 menit.

## Progress Tracking
- **Priority 1:** ⬜ 0/4 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/4 completed

## Notes
- Perbaikan Security (Priority 1) harus dilakukan **SEGERA** sebelum rilis beta/public apapun.
- Refactoring Store (Priority 2) disarankan dilakukan sebelum fitur baru ditambahkan untuk menghindari merge conflict yang masif.
