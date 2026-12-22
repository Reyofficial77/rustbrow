# DESIGN.md - RustBrow

Acuan desain visual untuk [PRD.md](./PRD.md). Fokus: browser desktop Windows yang tenang, tajam, hemat ruang, dan selaras dengan estetika native minimalis seperti Madify.

> Catatan karakter: seluruh dokumen dan UI memakai tanda hubung biasa (`-`), tanpa em dash, tanpa gradien neon, tanpa radial glow, tanpa glassmorphism, dan tanpa fallback ikon huruf inisial.

## 1. Arah Visual & Prinsip
- **Tone:** Tenang, utilitarian, fokus konten web (chrome tidak bersaing dengan halaman).
- **Gaya:** Minimalis dark-charcoal native Windows dengan garis pembatas tipis (*hairline* `1px`) dan aksen tembaga/karat solid (*burnt rust*) yang merepresentasikan nama RustBrow.
- **Prioritas Layar:** Desktop-first (Windows 10/11, minimum `800×600`, nyaman di `1280×720` hingga `2560×1440`).
- **Gerak & Animasi:** Minimal dan cepat (`100ms-150ms` hanya untuk transisi warna/border hover dan buka/tutup popover); wajib menghormati `prefers-reduced-motion: reduce` (matikan seluruh transisi).

## 2. Token Warna (Proporsi 60-30-10)

### 2.1 Palet Utama
| Peran | Proporsi | Token | Hex | Penggunaan |
| --- | --- | --- | --- | --- |
| Background | 60% | `bg.canvas` | `#181A1F` | Base tab strip, latar New Tab, latar jendela utama |
| Surface | 30% | `bg.surface` | `#21242B` | Toolbar navigasi, tab aktif, address bar, kartu shortcut flat, baris daftar |
| Elevated | - | `bg.elevated` | `#282C35` | Popover/dropdown melayang (Bookmarks/History menu, menu konteks) |
| Hover | - | `bg.hover` | `#2B303A` | State hover tab tidak aktif, tombol ikon, baris daftar |
| Active/Press | - | `bg.pressed` | `#343A46` | State active/pressed kontrol chrome |
| Border Hairline | - | `border.default` | `#323742` | Garis pemisah `1px` antara chrome dan viewport, outline address bar/kartu flat |
| Border Kuat | - | `border.strong` | `#464D5C` | Border hover pada input dan shortcut tile |
| Text Primary | - | `text.primary` | `#EDEBE6` | Judul tab aktif, URL aktif, heading New Tab, judul bookmark/history |
| Text Secondary | - | `text.secondary` | `#A8AEBA` | Judul tab tidak aktif, URL sekunder di daftar, label ikon |
| Text Muted | - | `text.muted` | `#868D9B` | Placeholder input, timestamp history, teks bantuan |
| Accent (Solid) | 10% | `accent.rust` | `#E07A47` | Indikator tab aktif (`2px`), focus ring, tombol submit utama, ikon bookmark aktif, tautan penting |
| Accent Hover | - | `accent.rustHover` | `#EA8E5F` | Hover tombol aksi utama |
| Danger | - | `status.danger` | `#E06C65` | Aksi hapus history/bookmark, pesan error URL/navigasi |
| Success | - | `status.success` | `#6FAF83` | Konfirmasi singkat tersimpan (tanpa toast berlebihan) |

### 2.2 Verifikasi Kontras (WCAG AA)
| Kombinasi | Rasio | Status |
| --- | --- | --- |
| `#EDEBE6` di atas `#181A1F` | `14.61:1` | Lulus AAA |
| `#EDEBE6` di atas `#21242B` | `13.04:1` | Lulus AAA |
| `#A8AEBA` di atas `#181A1F` | `7.82:1` | Lulus AAA |
| `#A8AEBA` di atas `#21242B` | `6.97:1` | Lulus AA/AAA |
| `#A8AEBA` di atas `#282C35` | `6.28:1` | Lulus AA |
| `#868D9B` di atas `#181A1F` | `5.22:1` | Lulus AA |
| `#868D9B` di atas `#21242B` | `4.66:1` | Lulus AA |
| `#E07A47` di atas `#181A1F` | `5.84:1` | Lulus AA |
| `#E07A47` di atas `#21242B` | `5.21:1` | Lulus AA |
| `#181A1F` di atas `#E07A47` | `5.84:1` | Lulus AA |
| `#E06C65` di atas `#21242B` | `4.81:1` | Lulus AA |
| `#6FAF83` di atas `#21242B` | `6.02:1` | Lulus AA |

### 2.3 Disiplin Warna
- Hindari `#000000` murni, `#FFFFFF` murni, dan palet ungu/indigo/cyan neon.
- Jangan sebar `accent.rust` ke heading, bullet, ikon dekoratif, atau seluruh badge.
- Pakai warna netral untuk hampir semua chrome agar perhatian tetap pada konten web dan warna asli favicon website.

## 3. Tipografi, Spacing, Radius & Elevation

### 3.1 Tipografi (Tanpa Font Eksternal)
- **Font UI:** `"Segoe UI Variable", "Segoe UI", system-ui, sans-serif` (native Windows, nol overhead ukuran binary).
- **Font URL/Monospace (opsional untuk error/log teknis):** `"Cascadia Mono", Consolas, ui-monospace, monospace`.

| Token | Ukuran | Ketebalan | Line-height | Penggunaan |
| --- | --- | --- | --- | --- |
| `type.title` | `24px` | `600` | `1.25` | Wordmark/judul ringkas pada New Tab |
| `type.h2` | `16px` | `600` | `1.35` | Judul panel Bookmarks / History |
| `type.body` | `13px` | `400` | `1.45` | Isi address bar, judul tab aktif, item daftar |
| `type.label` | `12px` | `500` | `1.35` | Tab tidak aktif, tombol aksi sekunder, judul shortcut |
| `type.caption` | `11px` | `400` | `1.3` | URL sekunder, timestamp history, tooltip |

### 3.2 Spacing & Dimensi
- **Grid dasar:** kelipatan `4px` (`4, 8, 12, 16, 20, 24, 32, 48`).
- **Tinggi Tab Strip:** `36px` (`padding-top: 4px`, gap antar-tab `2px`).
- **Tinggi Navigation Toolbar:** `44px` (`padding: 0 8px`, gap `4px`).
- **Total Tinggi Chrome Atas:** `80px` (viewport WebView2 dimulai tepat di `y = 80px`).
- **Radius:**
  - `radius.sm`: `4px` (favicon wrapper, badge status kecil, tombol tutup tab)
  - `radius.md`: `6px` (tombol toolbar, tab strip, shortcut tile)
  - `radius.lg`: `8px` (address bar, kolom search New Tab, popover/panel)
- **Border & Shadow:**
  - Elemen normal (tab, address bar, shortcut tile, baris daftar): **flat dengan hairline `1px solid #323742`**, tanpa shadow.
  - Elemen melayang saja (popover Bookmarks/History, menu konteks): `0 8px 24px rgba(0, 0, 0, 0.42)` + `1px solid #323742`.

## 4. Layout & Komposisi Permukaan

Komposisi dibedakan sesuai fungsi tiap permukaan agar tidak monoton:

1. **Main Chrome (`80px` tinggi, lebar `100%`):**
   - **Baris 1 - Tab Strip (`36px`, `bg.canvas`):** Barisan tab horizontal fleksibel (min `120px`, max `220px`, overflow mengecil proporsional tanpa scroll horizontal kasar) + tombol `+` (`32×32px`) di kanan tab terakhir.
   - **Baris 2 - Navigation Toolbar (`44px`, `bg.surface`, border-bottom `1px` `border.default`):**
     - Kiri: tombol `Back`, `Forward`, `Reload/Stop` (`32×32px`, gap `4px`).
     - Tengah: **Address/Search Bar** (`flex: 1`, max tidak dibatasi agar URL panjang terbaca, tinggi `30px`, ikon status/globe di kiri, tombol `Bookmark` bintang di kanan dalam bar).
     - Kanan: tombol `Bookmarks` dan `History` (`32×32px`).
2. **Content Viewport (`y = 80px` s.d. bawah jendela):**
   - Area penuh WebView2, di-resize otomatis mengikuti ukuran client window tanpa padding samping.
3. **New Tab View (`rustbrow://newtab`, `bg.canvas`):**
   - Tata letak vertikal tengah, `max-width: 680px`, `padding: 0 24px` (aman pada jendela sempit `800×600` maupun lebar).
   - **Bagian 1:** Wordmark teks sederhana `RustBrow` (`type.title`, tanpa pill eyebrow, tanpa glow).
   - **Bagian 2:** Kolom pencarian/URL lebar penuh (`height: 44px`, `bg.surface`, border `1px`, tombol `Buka` solid `accent.rust` terintegrasi di kanan).
   - **Bagian 3:** Grid shortcut bookmark maks 8 item (`grid-template-columns: repeat(4, minmax(0, 1fr))` di `>= 640px`, `repeat(2, minmax(0, 1fr))` di `< 640px`, gap `12px`), tiap tile flat `1px` hairline berisi **favicon asli `24×24`** dan 1 baris judul terpotong ellipsis. Jika bookmark masih kosong, tampil 1 baris teks panduan singkat (bukan kartu dummy palsu).
4. **Bookmarks & History View/Panel (`bg.canvas` / `bg.elevated`):**
   - Header ringkas: judul (`Bookmarks` / `History`), input pencarian (`height: 40px`), dan tombol aksi eksplisit (`Hapus Semua` dengan konfirmasi untuk History).
   - Daftar satu kolom dengan pemisah hairline `1px` antar-baris (bukan grid kartu identik): `[favicon 16×16] [Judul + URL sekunder] [waktu (History)] [tombol Hapus]`.
   - Tinggi minimal baris klik `44px` agar nyaman untuk mouse maupun layar sentuh.

### Breakpoint Responsif Internal (New Tab / Panel)
| Breakpoint | Lebar | Perubahan Layout |
| --- | --- | --- |
| Compact | `< 640px` | Grid shortcut 2 kolom, URL sekunder disembunyikan jika terlalu sempit |
| Standard | `640px-1023px` | Grid shortcut 4 kolom, padding horizontal `24px`, 0 horizontal overflow |
| Wide | `>= 1024px` | Konten New Tab/Panel tetap `max-width: 680px` (atau `760px` untuk History) terpusat |

## 5. Aturan Ikon & Favicon Asli Website (Kritis - F-04)

- **Larangan keras:** Jangan pernah menampilkan huruf inisial website/domain/judul (seperti kotak bertuliskan `G` untuk Google atau `Y` untuk YouTube) di tab, bookmark, history, maupun New Tab.
- **Ukuran eksplisit (`width` & `height` tetap, `object-fit: contain`, `border-radius: 2px-4px`):**
  - Tab strip: `16×16px`
  - Daftar Bookmarks & History: `16×16px`
  - New Tab shortcut tile: `24×24px`
- **Urutan tampilan ikon:**
  1. **Favicon asli website** dari cache lokal / stream WebView2 / `/favicon.ico` (tanpa filter warna yang merusak identitas situs).
  2. **Status loading / tidak tersedia / gagal:** ikon **globe netral** monokrom (SVG garis `1.5px`, warna `#868D9B`, tanpa latar kotak huruf berwarna).
- **Ikon UI Chrome (Back, Forward, Reload, Stop, Plus, Close, Bookmark, History, Trash, Search):**
  - Satu set SVG outline konsisten `16×16px`, `stroke-width: 1.5`, `stroke-linecap: round`, tanpa emoji dan tanpa ikon dekoratif berlebihan.
  - Tidak ada background lingkaran/pill di belakang ikon toolbar pada state `default`.

## 6. Spesifikasi Komponen & State Interaksi

| Komponen | Default | Hover | Active / Current | Focus-Visible | Disabled / Error / Empty |
| --- | --- | --- | --- | --- | --- |
| Tab | `bg.canvas`, teks `#A8AEBA`, garis pemisah halus di kanan | `bg.hover`, teks `#EDEBE6` | `bg.surface`, teks `#EDEBE6`, garis atas `2px` `#E07A47` | Ring `2px` `#E07A47` inset | Tombol tutup `×` tetap mudah diakses saat hover/tab aktif; judul panjang terpotong `ellipsis` |
| Toolbar Icon Button (`32×32px`) | Transparan, ikon `#A8AEBA` | `bg.hover`, ikon `#EDEBE6` | `bg.pressed`, ikon `#EDEBE6` | Outline `2px` `#E07A47` | `disabled`: opacity `0.4`, tanpa hover, kursor default (Back/Forward saat riwayat kosong) |
| Address Bar (`30px`) | `bg.surface`, border `1px #323742`, teks `#EDEBE6` | Border `#464D5C` | Border `#E07A47` + teks terseleksi saat fokus (`Ctrl+L`) | Ring `1px` `#E07A47` + border `#E07A47` | Error navigasi menampilkan pesan ringkas spesifik di viewport (mis. URL tidak valid / situs tidak dapat dijangkau) dengan tombol `Muat Ulang` |
| Tombol Utama (`Buka`, konfirmasi hapus) | Fill `#E07A47`, teks `#181A1F` (bold `600`) | Fill `#EA8E5F` | Fill `#D06B38` | Outline `2px #EDEBE6` offset `2px` | `disabled`: `#323742`, teks `#868D9B` |
| Bookmark Star | Ikon outline `#A8AEBA` | `#EDEBE6` | Ikon terisi solid `#E07A47` (sudah di-bookmark) | Ring `2px` `#E07A47` | Tooltip berubah sesuai state: `Simpan bookmark` / `Hapus bookmark` |
| Baris Bookmarks / History | Transparan, hairline bawah `1px #323742`, min-height `44px` | `bg.hover` | `bg.pressed` | Ring `2px` `#E07A47` inset | Empty state 1 baris teks faktual: `Belum ada bookmark` / `Riwayat kosong` / `Tidak ada hasil untuk "<query>"` |
| New Tab Shortcut Tile | `bg.surface`, border `1px #323742`, favicon `24×24` + judul | `bg.hover`, border `#464D5C` | `bg.pressed` | Ring `2px` `#E07A47` | Tanpa favicon -> ikon globe netral `24×24`; tanpa dummy tile |

## 7. Aksesibilitas & Kualitas Teknis
- **Landmark & Label:** Jika chrome atau internal view memakai HTML/CSS/JS, gunakan `<header>`, `<nav>`, `<main>`, `aria-label` jelas pada setiap tombol ikon, dan `alt=""` atau label judul yang relevan pada `<img>` favicon (karena nama situs sudah tertulis di sebelah ikon).
- **Keyboard Navigation:** Seluruh kontrol dapat dicapai via `Tab`/`Shift+Tab` dengan urutan logis dan focus ring selalu terlihat. Shortcut inti mengikuti PRD: `Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+Tab`, `Alt+Left`, `Alt+Right`, `F5`/`Ctrl+R`.
- **Target Klik/Sentuh:** Tombol kontrol internal (New Tab search, baris Bookmarks/History) minimal tinggi `44px`; toolbar desktop kompak `32px-36px` dengan jarak `4px` agar efisien di layar desktop Windows.
- **Performa Render:** Jangan gunakan blur backdrop, animasi kontinu, atau font eksternal. Semua aset SVG ikon disematkan langsung (*inline*) untuk startup instan dan binary kecil.
- **Loading & Fallback State:** Saat halaman sedang dimuat, tampilkan garis tipis progress `2px` warna `#E07A47` tepat di tepi bawah navigation toolbar (tanpa spinner besar yang mengganggu).

## 8. Checklist Anti-AI-Slop
- [x] Nol em dash (`U+2014`) di dokumen dan rencana UI copy.
- [x] Nol pill eyebrow, radial glow, mesh gradient, dan bayangan pada kartu flat.
- [x] Warna aksen dibatasi pada indikator tab aktif, focus ring, bookmark aktif, tombol utama, dan progress bar loading.
- [x] Tidak ada data, statistik, kontak, atau shortcut dummy fiktif.
- [x] Copy tombol spesifik aksi nyata (`Buka`, `Simpan bookmark`, `Hapus bookmark`, `Muat ulang`, `Hapus semua`).
- [x] **0% ikon huruf inisial website**; hanya favicon asli atau globe netral.
