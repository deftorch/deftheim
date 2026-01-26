# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] **Tauri FS Scope:** Ubah `src-tauri/tauri.conf.json` dari `["**"]` menjadi whitelist spesifik (`$APP_DATA/*`, `$RESOURCE/*`, path Valheim user).
- [ ] [SECURITY] **Enable CSP:** Aktifkan Content Security Policy di `tauri.conf.json`. Set `default-src 'self'`.
- [ ] [SECURITY] **Shell Scope:** Batasi konfigurasi `shell` di `tauri.conf.json`. Jangan izinkan `open: true` tanpa filter regex.
- [ ] [SECURITY] **Backend Input Validation:** Perbaiki `install_mod` di `mod_operations.rs` untuk memvalidasi URL (hanya izinkan domain `thunderstore.io`).
- [ ] [BUG] **Fix Test Environment:** Perbaiki error `vitest: not found` agar `npm run test` berjalan sukses. Pastikan dependensi terinstall.

**Definition of Done untuk Priority 1:**
- [ ] `npm run test` passing.
- [ ] `tauri.conf.json` memiliki konfigurasi keamanan yang ketat.
- [ ] Unit test ditambahkan untuk memverifikasi validasi URL backend.
- [ ] Tidak ada warning security kritikal saat startup.

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] **Split God Object:** Refactor `src/stores/stores.ts` menjadi modul terpisah (`mod.store.ts`, `profile.store.ts`, `settings.store.ts`, `ui.store.ts`).
- [ ] [STABILITY] **Remove Unwraps:** Cari dan ganti semua penggunaan `.unwrap()` di kode Rust dengan `match` atau `?` operator untuk mencegah panic.
- [ ] [TEST] **Backend Tests:** Buat struktur folder `src-tauri/tests` atau unit tests inline untuk modul Rust (terutama `mod_operations`).
- [ ] [ARCH] **Dependency Injection:** Implementasikan DI sederhana untuk `tauriCommands` di frontend agar store lebih mudah dites tanpa mocking global.

**Definition of Done untuk Priority 2:**
- [ ] File `stores.ts` hilang/kosong, digantikan folder `stores/`.
- [ ] `grep "unwrap()" src-tauri/src` menghasilkan 0 matches (kecuali di test).
- [ ] Backend memiliki minimal 1 test case per command.

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [DOCS] **Fix Documentation:** Perbaiki `docs/DEVELOPMENT.md` agar sesuai dengan struktur folder proyek yang sebenarnya.
- [ ] [DOCS] **Add Contributing Guide:** Buat file `CONTRIBUTING.md` di root proyek.
- [ ] [STYLE] **Update ESLint:** Migrasi dari `.eslintrc.json` ke `eslint.config.js` (Flat Config) untuk mendukung ESLint v9+.
- [ ] [PERF] **Async WalkDir:** Ganti penggunaan `walkdir` sinkronus di `scan_mods` dengan alternatif asinkronus (`tokio::fs` recursive).
- [ ] [REFACTOR] **SQL Constants:** Pindahkan query SQL hardcoded ke file konstan atau gunakan query builder.

**Definition of Done untuk Priority 3:**
- [ ] `npm run lint` berjalan tanpa error/warning.
- [ ] Dokumen development akurat dan bisa diikuti user baru.
- [ ] Kontribusi baru memiliki panduan yang jelas.

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [Date + 3 Days])
- **Priority 2:** ⬜ 0/4 completed (Target: [Date + 2 Weeks])
- **Priority 3:** ⬜ 0/5 completed (Target: [Date + 4 Weeks])

## Notes & Dependencies
- Perbaikan `npm run test` adalah prasyarat utama sebelum refactoring besar dilakukan untuk memastikan tidak ada regresi.
- Validasi URL Thunderstore memerlukan daftar domain CDN yang valid dari dokumentasi Thunderstore.
