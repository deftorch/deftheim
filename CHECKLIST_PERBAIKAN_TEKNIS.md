# Checklist Perbaikan Teknis - Deftheim

## ✅ Prioritas 1: Kritis (Timeline: 1-3 hari)
**Kriteria:** Security vulnerabilities, critical bugs, production blockers.

- [ ] **[SECURITY] Perbaiki Tauri FS Scope**
    -   Lokasi: `src-tauri/tauri.conf.json`
    -   Action: Ubah `fs: { scope: ["**"] }` menjadi scope spesifik (e.g., `$APP/*`, `$RESOURCE/*`) atau hapus jika backend menangani semua I/O.

- [ ] **[SECURITY] Implementasi Content Security Policy (CSP)**
    -   Lokasi: `src-tauri/tauri.conf.json`
    -   Action: Set `csp` string: `default-src 'self'; img-src 'self' asset: https://*.thunderstore.io; style-src 'self' 'unsafe-inline'; script-src 'self'`.

- [ ] **[SECURITY] Validasi Path di Backend**
    -   Lokasi: `src-tauri/src/commands/mod_operations.rs`
    -   Action: Sanitasi input `repository_path`. Pastikan path berada di dalam direktori yang diizinkan (sandbox). Tolak input yang mengandung `..` atau path absolut di luar scope.

- [ ] **[SECURITY] Amankan `launch_valheim`**
    -   Lokasi: `src-tauri/src/commands/system_operations.rs`
    -   Action: Ubah `open::that(exe_path)` menjadi launch via Steam Protocol (`steam://run/892970`) jika memungkinkan, atau validasi `exe_path` secara ketat (signature check/whitelist).

- [ ] **[BUG] Perbaiki Frontend API Signature (`scanMods`)**
    -   Lokasi: `src/lib/api/tauri.ts` & `src/stores/stores.ts`
    -   Action: Sesuaikan panggilan `invoke('scan_mods', ...)` agar mengirim parameter `repository_path` yang valid (diambil dari settings store).

- [ ] **[BUG] Perbaiki Frontend API Signature (`installMod`)**
    -   Lokasi: `src/lib/api/tauri.ts`
    -   Action: Update `installMod` untuk menerima dan mengirim `repository_path` dan `url` ke backend.

**Definition of Done untuk Priority 1:**
- [ ] `npm audit` dan `cargo audit` bersih dari critical issues.
- [ ] Tes manual verifikasi instalasi mod dan launch game berhasil.
- [ ] Mencoba path traversal (misal scan `/`) gagal/ditolak backend.

---

## ✅ Prioritas 2: Fondasi (Timeline: 1-2 minggu)
**Kriteria:** Architecture improvements, significant refactoring, infrastructure.

- [ ] **[REFACTOR] Pecah God Object Store**
    -   Lokasi: `src/stores/stores.ts`
    -   Action: Extract menjadi `stores/modStore.ts`, `stores/profileStore.ts`, `stores/settingsStore.ts`.

- [ ] **[TYPE] Type Safety untuk API Bridge**
    -   Lokasi: `src/lib/api/tauri.ts`
    -   Action: Hapus penggunaan `any`. Buat/Generate interface TypeScript yang match 1:1 dengan struct Rust (gunakan `ts-rs` yang sudah ada di cargo.toml, pastikan export dijalankan).

- [ ] **[DX] Setup Husky & Lint-Staged**
    -   Action: Install `husky` dan `lint-staged`. Konfigurasi pre-commit hook untuk menjalankan `npm run lint` dan `cargo fmt`.

- [ ] **[ARCH] Unified Mod Installation Logic**
    -   Lokasi: `src-tauri/src/commands/mod_operations.rs`
    -   Action: Gabungkan logika `install_mod` (sequential) dan `install_mod_with_deps_parallel`. Default-kan ke parallel, hapus kode duplikat.

**Definition of Done untuk Priority 2:**
- [ ] Codebase frontend terorganisir per domain.
- [ ] Tidak ada `any` pada file API wrapper.
- [ ] Pre-commit hook aktif mencegah bad code.

---

## ✅ Prioritas 3: Peningkatan (Timeline: 1-4 minggu)
**Kriteria:** Code quality improvements, developer experience, documentation.

- [ ] **[DOCS] Tambahkan Developer Docs**
    -   Action: Buat `CONTRIBUTING.md` (cara setup dev env), `CHANGELOG.md`, dan perbaiki `README.md`.

- [ ] **[PERF] Optimasi Mod Scanning**
    -   Action: Ubah `scan_mods` agar tidak memblokir thread terlalu lama atau gunakan database caching untuk menghindari re-scan penuh setiap saat.

- [ ] **[TEST] Tambah Backend Unit Tests**
    -   Action: Buat unit test di `src-tauri/src/tests/` untuk memvalidasi logika parsing manifest dan dependency resolution.

**Definition of Done untuk Priority 3:**
- [ ] Dokumentasi lengkap untuk kontributor baru.
- [ ] Test coverage backend meningkat (>60%).
- [ ] UI tetap responsif saat scanning ribuan mod.

---

## Progress Tracking
- **Priority 1:** ⬜ 0/6 completed
- **Priority 2:** ⬜ 0/4 completed
- **Priority 3:** ⬜ 0/3 completed

## Notes
- Perlu koordinasi dengan tim produk mengenai perubahan UI jika validasi path membutuhkan input user yang lebih eksplisit.
