# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Fix Tauri FS Scope**: Batasi `fs` scope di `tauri.conf.json` hanya ke folder yang diperlukan (misal: `$APP_DATA/*`, `$RESOURCE/*`). Jangan gunakan `["**"]`.
- [ ] [SECURITY] **Implement CSP**: Set Content Security Policy di `tauri.conf.json` (e.g., `default-src 'self'; img-src 'self' asset: data: https://*.thunderstore.io`).
- [ ] [SECURITY] **Fix Path Traversal**: Validasi `repository_path` di `scan_mods` (`src-tauri/src/commands/mod_operations.rs`) untuk memastikan path berada dalam whitelist direktori aman.
- [ ] [SECURITY] **Fix SSRF**: Validasi input `url` di `install_mod` (pastikan protokol `https://` dan domain whitelist jika memungkinkan).
- [ ] [BUG] **Remove Unwraps**: Ganti semua penggunaan `.unwrap()` di `src-tauri/src/commands/mod_operations.rs` dengan proper error handling (`Result/match`) untuk mencegah panic.

**Definition of Done untuk Priority 1:**
- [ ] Security scan manual memverifikasi celah tertutup
- [ ] Aplikasi tidak crash saat diberikan input invalid (path/url)
- [ ] Deployed/Committed ke branch utama

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [ARCH] **Non-blocking I/O**: Refactor `scan_mods` untuk menggunakan `tokio::task::spawn_blocking` atau `tokio::fs` agar tidak memblokir main thread.
- [ ] [REFACTOR] **Split State Store**: Pecah `src/stores/stores.ts` menjadi modul terpisah (`stores/mods.ts`, `stores/profiles.ts`, `stores/settings.ts`, `stores/ui.ts`).
- [ ] [TEST] **Backend Unit Tests**: Buat unit test untuk `mod_operations.rs` (terutama parsing manifest dan validasi input).

**Definition of Done untuk Priority 2:**
- [ ] UI tetap responsif saat scanning folder besar
- [ ] Codebase frontend lebih modular
- [ ] Test coverage backend > 40%

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] **Create CONTRIBUTING.md**: Buat panduan kontribusi untuk developer baru.
- [ ] [DOCS] **API Documentation**: Dokumentasikan signature command Tauri untuk referensi tim frontend.
- [ ] [DX] **Standardize API Imports**: Buat layer abstraksi untuk panggilan Tauri API di frontend agar mudah di-mock.

**Definition of Done untuk Priority 3:**
- [ ] Developer baru bisa setup project < 15 menit
- [ ] Dokumentasi tersedia di folder `docs/`

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed
- **Priority 2:** ⬜ 0/3 completed
- **Priority 3:** ⬜ 0/3 completed

## Notes & Dependencies
- Perbaikan security scope mungkin memblokir fitur scanning folder bebas di sistem. Perlu desain UI "Add Library Folder" yang menggunakan dialog native Tauri untuk memberikan izin eksplisit.
