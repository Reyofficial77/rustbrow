# ROADMAP — RustBrow

Daftar kerja bertahap berdasarkan [PRD.md](./PRD.md). Detail spesifikasi dan *acceptance criteria* tetap mengacu ke `PRD.md`.

## Fase 1 — Desain & Fondasi Build (Tanpa Visual Studio)
- [x] Review & setujui `PRD.md`
- [ ] Review & setujui `DESIGN.md` (layout chrome, warna, tipografi, aturan ikon)
- [ ] Inisialisasi `Cargo.toml` dan konfigurasi toolchain `x86_64-pc-windows-gnu` + `C:\msys64\mingw64\bin`
- [ ] Verifikasi smoke test: kompilasi & buka 1 jendela WebView2 kosong di target GNU tanpa Visual Studio

## Fase 2 — Fitur Inti (MVP / P0)
- [ ] `F-08` Window & resize handling viewport WebView2 + cleanup saat exit
- [ ] `F-01` Multi-tab management (tambah, pindah, tutup, state navigasi per tab)
- [ ] `F-02` Navigation toolbar (Back, Forward, Reload/Stop + shortcut keyboard)
- [ ] `F-03` Address & search bar terpadu (normalisasi URL, validasi skema, search query)
- [ ] `F-04` Pipeline favicon asli website (WebView2 icon / `/favicon.ico` + validasi + disk cache + fallback globe netral, tanpa huruf inisial)
- [ ] `F-05` Bookmark lokal (`bookmarks.json`, toggle bintang, daftar persisten)
- [ ] `F-06` History lokal (`history.json`, pencatatan otomatis, cari, hapus satuan/semua)
- [ ] `F-07` New Tab view internal (kolom URL/search + shortcut bookmark dengan ikon asli)

## Fase 3 — Polish & QA
- [ ] Uji regresi & unit test (normalisasi URL, validasi skema, store JSON korup, parser/cache favicon)
- [ ] Cek aksesibilitas (kontras WCAG AA, fokus keyboard, label kontrol)
- [ ] Verifikasi manual 0% ikon huruf inisial pada situs umum (termasuk situs tanpa favicon)
- [ ] Build release (`--release --target x86_64-pc-windows-gnu`) & catat ukuran binary akhir

## Fase 4 — Pasca-MVP (P1 / P2)
- [ ] `F-09` Tab sleep & RAM meter (ala Fire Meter Madify)
- [ ] `F-10` Private auto-close tab (ala Ember Tab Madify)
- [ ] `F-11` Ad/tracker blocker dasar & Encrypted DNS (DoH)
- [ ] `F-12` Theme switcher, custom wallpaper & download manager
