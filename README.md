<div align="center">

<img src="./app-icon.png" width="128" height="128" alt="Rland App Icon" />

# Rland (RustIsland)

**100% Pure Rust Native Dynamic Island untuk macOS & Windows**

[![Rust](https://img.shields.io/badge/100%25_Pure_Rust-Edition_2021-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![No WebView](https://img.shields.io/badge/Zero_WebView-No_Electron_/_No_WebKit-22c55e)](#performa--efisiensi-ram)
[![RAM](https://img.shields.io/badge/RAM-~47_MB-blue)](#performa--efisiensi-ram)
[![Bundle Size](https://img.shields.io/badge/App_Size-~5_MB-purple)](#download-siap-pakai)
[![Release](https://img.shields.io/github/v/release/Nocten22/Rland?color=brightgreen&label=Release)](https://github.com/Nocten22/Rland/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Native_NSPanel-000000?logo=apple&logoColor=white)](#download-siap-pakai)
[![Windows](https://img.shields.io/badge/Windows-SMTC_Ready-0078D6?logo=windows&logoColor=white)](#download-siap-pakai)

Tampilan obsidian hitam pekat dengan font asli **Apple SF Pro Rounded & SF Mono**, fisika animasi *spring* mulus, tetap tampil di atas aplikasi **Fullscreen macOS**, mendukung **Now Playing + Seek Slider interaktif dari browser maupun aplikasi musik**, **Timer & Stopwatch**, **System Monitor**, **File Shelf (AirDrop-style)**, dan mode **Auto-Hide** tanpa klik.

</div>

---

## Download Siap Pakai

Unduh installer/bundle terbaru langsung dari halaman [**GitHub Releases**](https://github.com/Nocten22/Rland/releases/latest):

| Platform | File | Cara Pasang |
| --- | --- | --- |
| **macOS Apple Silicon (M1–M4)** | `RustIsland-v*-macos-arm64.zip` | Ekstrak lalu pindahkan `RustIsland.app` ke folder **Applications** |
| **macOS Intel (`x86_64`)** | `RustIsland-v*-macos-x86_64.zip` | Ekstrak lalu pindahkan `RustIsland.app` ke folder **Applications** |
| **Windows (`x86_64`)** | `RustIsland-v*-windows-x86_64.zip` | Ekstrak lalu jalankan `RustIsland.exe` |
| **Windows ARM64** | `RustIsland-v*-windows-arm64.zip` | Ekstrak lalu jalankan `RustIsland.exe` pada perangkat ARM64 |

Setiap rilis juga menyertakan `SHA256SUMS.txt`. Setelah mengunduh file ZIP dan checksum ke folder yang sama, verifikasi sebelum mengekstrak:

**macOS / Linux**
```bash
shasum -a 256 -c SHA256SUMS.txt
```

**Windows PowerShell** (ganti nama file sesuai arsitektur dan versi yang diunduh):
```powershell
$file = "RustIsland-v2.0.2-windows-arm64.zip"
$expected = (Select-String "^([a-fA-F0-9]{64})\s+$([regex]::Escape($file))$" .\SHA256SUMS.txt).Matches[0].Groups[1].Value
$actual = (Get-FileHash $file -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw "Checksum tidak cocok: file mungkin rusak atau berubah." }
"Checksum cocok: $file"
```

Jika verifikasi gagal, jangan gunakan file tersebut; unduh ulang arsip dan `SHA256SUMS.txt` dari halaman rilis yang sama.

---

## Performa & Efisiensi RAM

Ditulis **100% Pure Rust** (tanpa Node.js, tanpa Electron, tanpa WebView/WebKit):

| Metrik | Rland v2 (Pure Rust) |
| --- | --- |
| **Konsumsi RAM Total** | **~47 MB** *(0 proses WebKit)* |
| **CPU Saat Idle** | **`0.0%`** |
| **Ukuran App Bundle (`.app`)** | **~5.0 MB** *(~2.4 MB `.zip`)* |
| **Dependensi Runtime** | **Nol** (single native binary) |

---

## Fitur Utama

| Fitur | Deskripsi |
| --- | --- |
| **Now Playing & Seek Slider Interaktif** | Mendeteksi lagu/video aktif dari **Spotify**, **Apple Music**, serta browser (**Brave**, **Google Chrome**, **Safari**, **Arc**, **Microsoft Edge** — YouTube, YouTube Music, Spotify Web, SoundCloud, Twitch, Netflix) lengkap dengan **thumbnail/artwork**, animasi *waveform* vektor, tombol **Prev / Play-Pause / Next**, dan **Seek Slider** yang bisa diklik & digeser langsung. Di Windows memakai **Windows SMTC** sehingga semua browser & media app langsung jalan otomatis. |
| **Fallback macOS Media Keys (1-Klik)** | Jika kontrol JS browser belum diaktifkan di macOS, Rland menyediakan tombol 1-klik untuk mengaktifkan **Hardware Media Keys (Accessibility)** sehingga Play/Pause/Next/Prev langsung bekerja di semua browser (termasuk Firefox), disertai pengingat rapi di dalam UI untuk mengaktifkan *Seek Slider*. |
| **Native Fullscreen Overlay (macOS)** | Menggunakan subclass **`NSPanel`** native (`objc2`) dengan `NonactivatingPanel`, `FullScreenAuxiliary`, `CanJoinAllSpaces`, `Stationary`, window level `101`, dan `LSUIElement = true` agar Dynamic Island tetap mengambang di atas aplikasi **Fullscreen** tanpa mencuri fokus. |
| **Zero-Click Auto-Hide & Hover Reveal** | Dapat diaktifkan lewat ikon mata di pojok kanan atas Island atau menu bar **Toggle Auto-Hide When Idle**. Saat idle, pill menyusut jadi garis tipis di tepi atas layar; cukup arahkan kursor ke tengah-atas layar (**tanpa perlu klik**) untuk memunculkannya kembali via monitor kursor native (`NSEvent::mouseLocation` / `GetCursorPos`). |
| **Timer & Precision Stopwatch** | Countdown dengan preset cepat (`1m`, `5m`, `10m`, `25m`) dan Stopwatch presisi berwarna *Apple Amber*. Jika berjalan bersamaan dengan musik, otomatis memunculkan **Detached Satellite Bubble** di samping pill utama. |
| **System Monitor & Live HUD** | Memantau **Baterai**, **CPU**, dan **RAM** secara ringan (`sysinfo` CPU+RAM only), lengkap dengan slider **Volume sistem asli** serta animasi HUD otomatis saat charger terpasang atau volume berubah. |
| **AirDrop-Style File Shelf** | Tarik & lepas (*drag & drop*) file atau folder dari Finder / File Explorer langsung ke Dynamic Island untuk disimpan sementara, dibuka cepat, atau ditampilkan di foldernya. |

---

## Cara Menggunakan

- **Hover Tepi Tengah-Atas Layar:** Membuka Dynamic Island secara instan tanpa klik, menampilkan 4 tab (**Music**, **Timer**, **System**, **Shelf**).
- **Seek Slider & Playback:** Klik/geser bar durasi di tab **Music** untuk melompat ke detik tertentu, atau pakai tombol **Prev / Play-Pause / Next**.
- **Auto-Hide:** Klik ikon mata di pojok kanan atas Island, atau klik ikon **Rland di Menu Bar / System Tray** → **Toggle Auto-Hide When Idle**.
- **Pin Expanded:** Klik jam di pojok kanan atas untuk menahan Island tetap terbuka (`Pinned`).
- **File Shelf:** Tarik file langsung dari Finder / Explorer ke arah pill untuk menyimpannya sementara.
- **Menu Bar / System Tray:** Menyediakan **Show / Hide Island**, **Toggle Auto-Hide When Idle**, **Recenter on Top**, dan **Quit RustIsland**.

---

## Pengaturan Izin di macOS (Now Playing Browser)

> **Catatan:** Di **Windows** (semua browser & app) serta **macOS untuk Spotify & Apple Music desktop**, semua tombol dan *Seek Slider* langsung berfungsi otomatis tanpa langkah ekstra di bawah.

1. **Izin Automation (Wajib di macOS):** Klik **Allow** saat macOS menampilkan dialog *"RustIsland wants access to control Brave Browser / Google Chrome / Safari / Spotify"*, atau cek di **System Settings → Privacy & Security → Automation → RustIsland**.
2. **Play / Pause / Next / Prev Semua Browser (1-Klik):**
   - Klik tombol biru **Izin Media Keys** di dalam tab Music Rland, lalu aktifkan switch **RustIsland** di **System Settings → Privacy & Security → Accessibility**.
3. **Slider Seek & Durasi Live di Browser (Brave / Chrome / Safari):**
   - Rland akan otomatis menampilkan pengingat di dalam tab Music jika opsi ini belum aktif:
   - **Brave / Chrome / Edge / Arc:** Menu bar atas → **View → Developer → Allow JavaScript from Apple Events** (centang 1x).
   - **Safari:** Menu bar atas → **Develop → Allow JavaScript from Apple Events**.
   - Begitu dicentang, pengingat otomatis hilang dan berubah menjadi **Seek Slider** interaktif.

---

## Struktur Project (100% Pure Rust)

```text
Rland/
├── Cargo.toml                  # Single Pure Rust crate (eframe/egui, objc2, sysinfo, tray-icon)
├── build.rs                    # Embed icon.ico sebagai resource executable Windows
├── app-icon.png                # Ikon aplikasi Rland (512×512)
├── .github/workflows/
│   └── release.yml             # GitHub Actions auto-build macOS (arm64/x86_64) & Windows
├── assets/
│   ├── Info.plist              # Konfigurasi macOS LSUIElement & izin Automation
│   ├── icon.icns               # Ikon macOS app bundle
│   ├── icon.ico                # Ikon Windows
│   └── tray-icon.png           # Ikon Menu Bar / System Tray
├── scripts/
│   └── bundle-macos.sh         # Script build & install otomatis ke /Applications/RustIsland.app
└── src/
    ├── main.rs                 # Aplikasi utama, Apple Dynamic Island UI, spring loop & tray
    ├── platform.rs             # macOS NSPanel Fullscreen + Windows TopMost + zero-click hover
    ├── media.rs                # Deteksi & kontrol media (AppleScript, Media Keys, Windows SMTC, Seek)
    ├── system.rs               # Telemetri CPU, RAM (minimal), baterai & volume OS
    ├── shelf.rs                # File Shelf metadata, Open & Reveal in Finder/Explorer
    ├── spring.rs               # Fisika spring teredam, Apple SF Pro font loader & config Auto-Hide
    └── icons.rs                # Ikon vektor kustom bergaya Apple SF + waveform visualizer
```

---

## Rilis, Versi, dan Penandatanganan

### Platform yang dibangun

Workflow GitHub Actions membangun empat arsip dari tag rilis:

- macOS Apple Silicon: `aarch64-apple-darwin` (`arm64`)
- macOS Intel: `x86_64-apple-darwin`
- Windows ARM64: `aarch64-pc-windows-msvc`
- Windows x86_64: `x86_64-pc-windows-msvc`

### Membuat rilis (maintainer)

1. Perbarui versi yang sama di `Cargo.toml` (`package.version`), `assets/Info.plist` (`CFBundleShortVersionString` dan `CFBundleVersion`), serta dokumentasi jika diperlukan.
2. Jalankan `cargo test --all-targets`, lalu commit perubahan.
3. Buat dan push tag versi yang sama dengan awalan `v`, misalnya `v2.0.3`. Push tag akan membangun semua target, membuat GitHub Release dengan release notes, mengunggah ZIP dan membuat `SHA256SUMS.txt`.
4. Untuk membangun ulang, jalankan workflow **Release Rland** secara manual dan masukkan tag yang sudah ada. Workflow mengambil kode dari tag tersebut, bukan dari branch aktif.

Workflow memvalidasi kesesuaian tag dengan versi di `Cargo.toml` dan `Info.plist`; rilis akan gagal jika versinya tidak sama.

### Status signing

Saat ini artefak **tidak ditandatangani**: macOS `.app` tidak memakai Developer ID dan tidak dinotarize Apple, dan executable Windows tidak memakai Authenticode. Ini berarti sistem operasi dapat menampilkan peringatan saat pertama kali dijalankan. Workflow belum mengimpor sertifikat atau kredensial signing.

Untuk mengaktifkan signing, maintainer perlu menambahkan proses aman berbasis GitHub Actions secrets: Developer ID Application certificate dan kredensial notarisasi Apple untuk macOS (sign, notarize, staple sebelum ZIP), serta sertifikat/tanda tangan Authenticode untuk Windows. Jangan menyimpan private key atau password sertifikat di repository.

---

## Build dari Source

### Prasyarat
- **Rust toolchain** (`rustc` & `cargo` via [rustup.rs](https://rustup.rs))
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Windows:** Microsoft C++ Build Tools

### macOS (`.app`)
```bash
git clone https://github.com/Nocten22/Rland.git
cd Rland

# Build & pasang langsung ke /Applications/RustIsland.app lalu jalankan:
./scripts/bundle-macos.sh --install
```

> **Tip Auto-Start macOS:** Buka **System Settings → General → Login Items** lalu tambahkan **RustIsland**.

### Windows (`.exe`)
```bash
git clone https://github.com/Nocten22/Rland.git
cd Rland
cargo build --release
```
Binary siap pakai berada di `target\release\rust-island.exe`.

---

<div align="center">
  <sub>100% Pure Rust — tanpa WebView, tanpa Electron, ringan (~47 MB RAM) & native untuk macOS dan Windows.</sub>
</div>
