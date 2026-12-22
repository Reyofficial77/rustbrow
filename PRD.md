# PRD — RustBrow

## 1. Ringkasan & Tujuan
- **Produk:** RustBrow adalah browser desktop Windows ringan yang ditulis dengan Rust dan menggunakan Microsoft Edge WebView2 (Chromium bawaan Windows), terinspirasi dari [madriztra/Madify](https://github.com/madriztra/Madify).
- **Masalah & Solusi:** Browser modern memakan RAM dan ruang disk besar, sedangkan banyak proyek Rust Windows mensyaratkan Visual Studio/MSVC. RustBrow memanfaatkan WebView2 yang sudah terpasang dan dikompilasi lewat toolchain `x86_64-pc-windows-gnu` + MSYS2 MinGW tanpa Visual Studio.
- **Target Metrik Sukses:**
  - Kompilasi release sukses tanpa Visual Studio (`cargo build --release --target x86_64-pc-windows-gnu`).
  - Ukuran binary aplikasi inti (di luar runtime WebView2) < 5 MB (target ideal < 2 MB).
  - Membuka tab baru, memuat halaman, dan menampilkan favicon asli situs selesai tanpa freeze pada UI chrome.
  - **0% penggunaan ikon huruf inisial website** di tab bar, bookmark, maupun history.

## 2. Target Pengguna & Peran
| Peran | Deskripsi | Hak Akses Utama |
| --- | --- | --- |
| Pengguna Desktop (Lokal) | Pengguna Windows 10/11 yang ingin browser ringan tanpa akun/cloud | Mengakses seluruh fitur browsing, mengelola tab, bookmark, dan history secara lokal |

## 3. Ruang Lingkup (Scope)
- **In-Scope (MVP / P0):**
  - Jendela desktop native Windows dengan multi-tab (tambah, tutup, pindah, tampil judul & favicon asli).
  - Toolbar navigasi: Back, Forward, Reload/Stop, dan Address/Search bar.
  - Fetching, decoding, dan caching **favicon asli website** (tanpa fallback huruf).
  - Bookmark lokal (tambah/hapus/buka, tampil di bar atau panel ringkas).
  - History lokal (pencatatan otomatis kunjungan, cari, buka ulang, hapus/clear).
  - Halaman New Tab sederhana lokal (search input + shortcut bookmark) dan persistensi data lokal.
- **Out-of-Scope (Ditunda ke Pasca-MVP / P1–P2):**
  - Tab sleep / RAM meter (ala Fire Meter Madify).
  - Private tab auto-close (ala Ember Tab Madify).
  - Ad & tracker blocker, Encrypted DNS (DoH).
  - Theme switcher multi-tema, custom wallpaper, dan download manager lanjutan.
  - Sinkronisasi cloud, akun pengguna, ekstensi browser, dan dukungan macOS/Linux.

## 4. Permukaan UI & Alur Utama
- **Permukaan (Surfaces):**
  - **Main Window (Chrome):** Title/Tab strip (tab + favicon asli + tombol tutup + tombol `+`), Navigation toolbar (Back, Forward, Reload/Stop, Address bar, tombol Bookmark bintang, tombol History).
  - **Content Viewport (WebView2):** Area render halaman web aktif (di-resize otomatis mengikuti ukuran jendela).
  - **New Tab View (`rustbrow://newtab`):** Kolom pencarian/URL dan daftar shortcut bookmark dengan ikon asli website.
  - **Bookmarks & History Panel/View:** Daftar item lokal yang dapat dicari, dibuka di tab aktif/baru, atau dihapus.
- **Alur Inti:**
  1. `Buka RustBrow → Buat 1 tab aktif → Tampilkan New Tab View`.
  2. `Ketik URL atau kata kunci di Address bar → Enter → Navigasi ke URL (atau mesin pencari default) → Perbarui judul & ambil favicon asli situs`.
  3. `Klik + → Tab baru dibuat & difokuskan → Klik tab lain untuk beralih → Klik × untuk menutup (tutup aplikasi atau buka New Tab bila tab terakhir)`.
  4. `Klik ikon Bookmark → Simpan URL/judul/path favicon ke file lokal → Muncul di daftar bookmark`.
  5. `Buka History → Cari atau klik entri → Halaman terbuka di tab aktif → Opsi hapus per item atau bersihkan semua`.

## 5. Spesifikasi Fitur
| ID | Fitur | Prioritas | Deskripsi Singkat | Acceptance Criteria |
| --- | --- | --- | --- | --- |
| F-01 | Multi-tab management | P0 | Tambah (`+`/`Ctrl+T`), pindah (`Ctrl+Tab`/klik), dan tutup (`×`/`Ctrl+W`) tab; setiap tab memiliki instance/state navigasi WebView2 terpisah. | User dapat membuka >= 5 tab sekaligus; judul, URL, dan tombol Back/Forward otomatis berubah mengikuti tab aktif; menutup tab terakhir membuka New Tab kosong atau menutup app secara bersih tanpa crash. |
| F-02 | Navigation toolbar | P0 | Tombol Back, Forward, Reload/Stop dengan state aktif/nonaktif sesuai riwayat tab. | Tombol Back/Forward hanya aktif bila tab aktif punya riwayat ke belakang/depan; Reload berubah menjadi Stop saat halaman sedang dimuat; shortcut `Alt+Left`, `Alt+Right`, `F5`/`Ctrl+R` berfungsi. |
| F-03 | Address & search bar | P0 | Input tunggal untuk URL (`http/https`, domain seperti `example.com`) maupun kata kunci pencarian (`Ctrl+L` fokus). | Input `example.com` dinormalisasi ke `https://example.com`; input tanpa format host/URL diarahkan ke query search default (URL-encoded); URL selalu sinkron saat link diklik di dalam halaman. |
| F-04 | Original website favicon | P0 | Mengambil dan menampilkan ikon asli website (ICO/PNG/SVG/WebP) pada tab, bookmark, dan history. **Dilarang membuat ikon huruf inisial domain/judul.** | Saat situs memiliki favicon (`WebView2 FaviconChanged`, `<link rel="icon">`, atau `/favicon.ico`), gambar asli tampil di tab/bookmark/history dan di-cache ke disk. Selama loading atau jika situs gagal memberi ikon, tampil ikon globe netral (bukan huruf). |
| F-05 | Local bookmarks | P0 | Toggle tambah/hapus bookmark untuk halaman aktif, serta daftar bookmark yang persisten antar-sesi. | Klik bintang menyimpan `{title, url, icon_path, created_at}` ke disk; klik lagi menghapusnya; restart aplikasi mempertahankan seluruh bookmark beserta ikon aslinya. |
| F-06 | Local history | P0 | Pencatatan otomatis halaman `http/https` yang selesai dimuat, dengan pencarian dan aksi hapus. | Setiap navigasi sukses tercatat (kecuali URL internal/kosong); pencarian memfilter berdasarkan judul/URL secara case-insensitive; hapus 1 item atau hapus semua langsung tersimpan ke disk. |
| F-07 | New Tab view | P0 | Halaman awal internal berisi input URL/search dan grid shortcut bookmark dengan favicon asli. | Membuka tab baru langsung menampilkan input fokus dan maksimal 8 bookmark terakhir; klik shortcut membuka situs di tab yang sama; tidak membutuhkan server eksternal. |
| F-08 | Session/window basics | P0 | Resize responsif viewport WebView2 mengikuti jendela utama dan cleanup aman saat keluar. | Resize/maximize/minimize tidak memotong konten atau membuat area kosong permanen; menutup jendela menulis ulang perubahan state lokal yang tertunda sebelum exit. |
| F-09 | Tab sleep & RAM meter | P1 | Indikator penggunaan RAM & auto/manual sleep tab tidak aktif (ala Fire Meter Madify). | Ditunda ke pasca-MVP. |
| F-10 | Private auto-close tab | P1 | Tab privat terisolasi yang otomatis tutup & hapus data (ala Ember Tab Madify). | Ditunda ke pasca-MVP. |
| F-11 | Ad/tracker block & DoH | P2 | Pemblokiran domain iklan dasar dan opsi Encrypted DNS (Cloudflare/Quad9/dll.). | Ditunda ke pasca-MVP. |
| F-12 | Themes, wallpaper & downloads | P2 | Pilihan tema warna, mode gelap/terang, wallpaper New Tab, dan download manager. | Ditunda ke pasca-MVP. |

## 6. Model Data & Integrasi
- **Penyimpanan Lokal (tanpa database server/auth):** Direktori data aplikasi `%LOCALAPPDATA%\RustBrow\`:
  - `bookmarks.json`: array `{ id, title, url, icon_file?, created_at }`.
  - `history.json`: array `{ id, title, url, icon_file?, visited_at }` (dibatasi mis. 1.000 entri terbaru agar file tetap ringan).
  - `favicons\`: cache file gambar asli (dinamai berdasarkan hash host/URL ikon) dengan validasi ukuran & batas aman.
  - `webview2\`: `user_data_folder` WebView2 untuk cookie/storage sesi.
- **Aturan Resolusi Favicon (F-04):**
  1. Event/stream favicon asli dari WebView2 (prioritas utama, otomatis mengikuti `<link rel="icon">` situs termasuk SPA).
  2. Fallback HTTP `GET <origin>/favicon.ico` (dengan timeout pendek & validasi content-type/magic bytes gambar).
  3. Cache lokal `%LOCALAPPDATA%\RustBrow\favicons\`.
  4. Placeholder terakhir: ikon **globe netral** (bukan huruf inisial).
- **Integrasi Eksternal:** Hanya Microsoft Edge WebView2 Runtime yang sudah terpasang di Windows + akses jaringan standar untuk memuat situs dan favicon.

## 7. Kebutuhan Non-Fungsional & Tech Stack
- **Lingkungan Build Terverifikasi (tanpa Visual Studio):**
  - Rust: `rustc 1.100.1` / `cargo 1.100.1`
  - Target aktif: `stable-x86_64-pc-windows-gnu`
  - C/binutils linker: `C:\msys64\mingw64\bin` (`gcc.exe`, `dlltool.exe`) — dikonfigurasi lewat `PATH` atau `.cargo/config.toml`
  - Runtime browser: Microsoft Edge WebView2 Runtime (`159.0.4402.72` terdeteksi)
- **Kandidat Crate Minimalis (sesuai prinsip ponytail — dipilih yang paling tipis & stabil di GNU):**
  - UI/Windowing + WebView2: `windows` / `webview2-com` **atau** `tao` + `wry` (verifikasi kompatibilitas build `x86_64-pc-windows-gnu` di Fase 1).
  - Serialisasi lokal: `serde` + `serde_json`.
  - Validasi URL & parsing ringan: `url` (atau parser minimal stdlib jika cukup).
- **Keamanan & Keandalan:**
  - Validasi skema URL (hanya izinkan `http://`, `https://`, dan halaman internal `rustbrow://` dari input address bar; tolak eksekusi skema berbahaya secara otomatis).
  - Jangan pernah panic pada URL invalid, JSON korup (fallback ke list kosong + backup log), atau favicon gagal/bukan gambar.
  - Decode favicon dibatasi ukuran/dimensinya agar file besar/rusak tidak menghabiskan memori atau memblokir UI thread.
- **Performa & Aksesibilitas:**
  - Fetch favicon berjalan non-blocking (background thread) agar perpindahan tab tetap responsif.
  - Seluruh kontrol utama punya tooltip/label jelas, kontras teks terbaca (target WCAG AA), dan dukungan navigasi keyboard (`Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+Tab`, `Alt+Left/Right`, `F5`).
