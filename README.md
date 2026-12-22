# RustBrow 1.0.0

Download platform packages from the GitHub Releases page. Windows requires the Microsoft Edge WebView2 Evergreen Runtime. Keep WebView2Loader.dll beside rustbrow.exe. Linux requires GTK 3 and WebKitGTK 4.1 and runs under X11 or XWayland. macOS packages contain an unsigned app bundle. Android provides an arm64 APK for sideloading, signed with the build runner’s debug key. Android uses the system WebView. The macOS and Linux browser and Android app currently provide basic navigation. Windows retains the existing tabs, bookmarks and history interface.

## Build and test

Use stable Rust and run `cargo test --locked` and `cargo build --locked --release`. Linux builds require GTK 3, WebKitGTK 4.1 and OpenSSL development packages. Android builds require JDK 17, Gradle 8.10.2, Android SDK 35, NDK 27.2.12479018, cargo-ndk and the aarch64-linux-android Rust target. Build the native library with `cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --locked --release --lib`, then run `gradle -p android assembleDebug`.

GitHub Actions checks, tests and builds desktop targets and packages Android. Push a matching version tag such as `v1.0.0` to publish the generated packages after all jobs succeed.

---

# RustBrow

Browser desktop Windows ringan yang ditulis dengan Rust dan WebView2 (Chromium bawaan Windows), terinspirasi dari [madriztra/Madify](https://github.com/madriztra/Madify). Didesain agar dapat dikompilasi **tanpa Visual Studio** menggunakan toolchain `x86_64-pc-windows-gnu` + MSYS2 MinGW.

> Sumber kebenaran spesifikasi: [PRD.md](./PRD.md) · Progres pengerjaan: [ROADMAP.md](./ROADMAP.md) · Dokumen desain: `DESIGN.md` *(tahap berikutnya setelah PRD disetujui)*

## Fitur Utama (MVP / P0)
- Multi-tab native (tambah, pindah, tutup, sinkron judul & riwayat per tab)
- Navigation toolbar (Back, Forward, Reload/Stop) dan Address/Search bar terpadu
- **Favicon asli website** dengan cache lokal (tanpa ikon huruf inisial domain/judul)
- Bookmark dan History lokal persisten (`%LOCALAPPDATA%\RustBrow\`)
- Halaman New Tab internal ringan + shortcut bookmark

## Tech Stack
- **Bahasa:** Rust (`1.100.1`, target `stable-x86_64-pc-windows-gnu`)
- **Linker (tanpa VS):** MSYS2 MinGW-w64 (`C:\msys64\mingw64\bin`)
- **Engine Web:** Microsoft Edge WebView2 Runtime (terpasang di Windows)
- **Penyimpanan:** JSON lokal + cache file favicon di `%LOCALAPPDATA%\RustBrow\`

## Rencana Struktur Folder
```text
rustbrow/
├── PRD.md
├── DESIGN.md          # dibuat setelah PRD disetujui
├── ROADMAP.md
├── README.md
├── Cargo.toml
├── .cargo/
│   └── config.toml    # opsi linker GNU jika diperlukan
└── src/
    ├── main.rs        # entry point, window & event loop
    ├── tabs.rs        # manajemen tab & state WebView2
    ├── favicon.rs     # fetch, validasi, cache ikon asli website
    └── store.rs       # baca/tulis bookmarks.json & history.json
```

## Build (Windows, tanpa Visual Studio)
Prasyarat: Rust target `x86_64-pc-windows-gnu`, MSYS2 MinGW (`C:\msys64\mingw64\bin`), dan Edge WebView2 Runtime.

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

Skrip menjalankan cek kode, unit test, build release, lalu membuat `web\RustBrow.zip` (berisi `rustbrow.exe` dan `WebView2Loader.dll`).

## Deploy halaman unduhan ke Vercel
Aplikasi desktop tidak dapat dijalankan di Vercel. Yang di-deploy adalah folder `web/` (halaman unduhan beserta zip).

1. Jalankan `build.ps1` sampai selesai agar `web\RustBrow.zip` ada.
2. Commit dan push ke GitHub, termasuk `web\RustBrow.zip`.
3. Di dashboard Vercel: Add New > Project, import repo, set **Root Directory** = `web`, **Framework Preset** = Other, lalu Deploy.

Setiap rilis baru: jalankan `build.ps1`, commit, push. Vercel deploy ulang otomatis.

