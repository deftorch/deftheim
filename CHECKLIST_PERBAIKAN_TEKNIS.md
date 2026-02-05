# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers

- [ ] [SECURITY] Batasi scope `fs` di `tauri.conf.json` (Hapus `**`, ganti dengan whitelist spesifik `$APP_DATA/*`)
- [ ] [SECURITY] Implementasi CSP ketat di `tauri.conf.json` (`default-src 'self' ...`)
- [ ] [SECURITY] Perbaiki kerentanan `seroval` (Run `npm audit fix` atau update `solid-js` ke versi aman)
- [ ] [BUG] Fix potensi panic `unwrap()` di `mod_operations.rs` (scan_mods)
- [ ] [DX] Perbaiki konfigurasi testing (`npm run test` error `vitest: not found`) - Pastikan dev dependencies terinstall

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` bersih dari vulnerability High/Critical
- [ ] `tauri.conf.json` telah divalidasi dan aman
- [ ] Unit test sederhana untuk `scan_mods` pass tanpa panic
- [ ] `npm run test` berjalan sukses di local environment

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure

- [ ] [REFACTOR] Pecah `src/stores/stores.ts` menjadi multiple files (`mod.store.ts`, `profile.store.ts`, dll)
- [ ] [ARCH] Optimasi `scan_mods`: Ganti blocking `WalkDir` dengan `tokio::task::spawn_blocking` untuk performa UI yang smooth
- [ ] [SECURITY] Validasi input `url` pada `install_mod` (Whitelist domain Thunderstore)
- [ ] [QA] Tambahkan Unit Test untuk validasi path dan URL di backend
- [ ] [DOCS] Update `docs/DEVELOPMENT.md`: Hapus referensi folder `tests/` yang tidak ada, perbarui instruksi setup

**Definition of Done untuk Priority 2:**
- [ ] Struktur folder store baru terimplementasi dan aplikasi berjalan normal
- [ ] Tidak ada blocking operation di main thread Tauri saat scanning mod
- [ ] Dokumentasi development akurat dan bisa diikuti oleh developer baru

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation

- [ ] [STYLE] Migrasi ESLint config dari `.eslintrc.json` ke `eslint.config.js` (Support ESLint v9)
- [ ] [ARCH] Refactor logic `mod_operations.rs` ke `services/mod_service.rs` sepenuhnya
- [ ] [DOCS] Buat dokumentasi API untuk setiap Tauri Command (Input/Output schema)
- [ ] [PERF] Implementasi Lazy Loading untuk halaman/route yang jarang diakses (Settings, Logs)
- [ ] [DX] Setup pre-commit hooks (Husky) untuk linting otomatis

**Definition of Done untuk Priority 3:**
- [ ] `npm run lint` berjalan tanpa warning/error
- [ ] Semua Tauri command memiliki dokumentasi inline (RustDoc)
- [ ] Bundle size berkurang atau load time halaman sekunder lebih cepat

## Progress Tracking
- **Priority 1:** ⬜ 0/5 completed (Target: [Date])
- **Priority 2:** ⬜ 0/5 completed (Target: [Date])
- **Priority 3:** ⬜ 0/5 completed (Target: [Date])

## Notes & Dependencies
- Perbaikan `vitest` mungkin memerlukan reinstall `node_modules`.
- Update `solid-js` perlu dicek kompatibilitasnya dengan `@solidjs/router`.
