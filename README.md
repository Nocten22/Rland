<div align="center">

<img src="./app-icon.png" width="128" height="128" alt="Rland App Icon" />

# Rland (RustIsland)

**100% Pure Rust Native Dynamic Island untuk macOS & Windows**

[![Rust](https://img.shields.io/badge/100%25_Pure_Rust-Edition_2021-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![No WebView](https://img.shields.io/badge/Zero_WebView-No_Electron_/_No_WebKit-22c55e)](#performa--efisiensi-ram)
[![RAM](https://img.shields.io/badge/RAM-~48_MB-blue)](#performa--efisiensi-ram)
[![Bundle Size](https://img.shields.io/badge/App_Size-~5_MB-purple)](#build-untuk-macos-app)
[![macOS](https://img.shields.io/badge/macOS-Native_NSPanel-000000?logo=apple&logoColor=white)](#build-untuk-macos-app)
[![Windows](https://img.shields.io/badge/Windows-SMTC_Ready-0078D6?logo=windows&logoColor=white)](#build-untuk-windows-exe)

Tampilan obsidian hitam pekat dengan font asli **Apple SF Pro Rounded & SF Mono**, fisika animasi *spring* mulus, tetap tampil di atas aplikasi **Fullscreen macOS**, mendukung **Now Playing dari browser maupun aplikasi musik**, **Timer & Stopwatch**, **System Monitor**, **File Shelf (AirDrop-style)**, dan mode **Auto-Hide** tanpa klik.

</div>

---

## Performa & Efisiensi RAM

Ditulis **100% Pure Rust** (tanpa Node.js, tanpa Electron, tanpa WebView/WebKit):

| Metrik | Rland v2 (Pure Rust) |
| --- | --- |
| **Konsumsi RAM Total** | **~48 MB** *(0 proses WebKit)* |
| **CPU Saat Idle** | **`0.0%`** |
| **Ukuran App Bundle (`.app`)** | **~5.0 MB** |
| **Dependensi Runtime** | **Nol** (single native binary) |

---

## Fitur Utama

| Fitur | Deskripsi |
| --- | --- |
| **Now Playing (Native & Browser)** | Mendeteksi lagu/video aktif dari **Spotify**, **Apple Music**, serta browser (**Brave**, **Google Chrome**, **Safari**, **Arc**, **Microsoft Edge** — YouTube, YouTube Music, Spotify Web, SoundCloud, Twitch, Netflix) lengkap dengan **artwork / thumbnail YouTube**, animasi *waveform* vektor, dan tombol **Prev / Play-Pause / Next**. Di Windows menggunakan **Windows SMTC** untuk semua aplikasi media & browser. |
| **Native Fullscreen Overlay (macOS)** | Menggunakan subclass **`NSPanel`** native (`objc2`) dengan `NonactivatingPanel`, `FullScreenAuxiliary`, `CanJoinAllSpaces`, `Stationary`, window level `101`, dan `LSUIElement = true` agar Dynamic Island tetap mengambang di atas aplikasi **Fullscreen** tanpa mencuri fokus. |
| **Zero-Click Auto-Hide & Hover Reveal** | Dapat diaktifkan lewat ikon mata di pojok kanan atas Island atau menu bar **Toggle Auto-Hide When Idle**. Saat idle, pill menyusut jadi garis tipis di tepi atas layar; cukup arahkan kursor ke tengah-atas layar (**tanpa perlu klik**) untuk memunculkannya kembali via monitor kursor native (`NSEvent::mouseLocation` / `GetCursorPos`). |
| **Timer & Precision Stopwatch** | Countdown dengan preset cepat (`1m`, `5m`, `10m`, `25m`) dan Stopwatch presisi berwarna *Apple Amber*. Jika berjalan bersamaan dengan musik, otomatis memunculkan **Detached Satellite Bubble** di samping pill utama. |
| **System Monitor & Live HUD** | Memantau **Baterai**, **CPU**, dan **RAM** secara ringan (`sysinfo` CPU+RAM only), lengkap dengan slider **Volume sistem asli** serta animasi HUD otomatis saat charger terpasang atau volume berubah. |
| **AirDrop-Style File Shelf** | Tarik & lepas (*drag & drop*) file atau folder dari Finder / File Explorer langsung ke Dynamic Island untuk disimpan sementara, dibuka cepat, atau ditampilkan di foldernya. |

---

## Cara Menggunakan

- **Hover Tepi Tengah-Atas Layar:** Membuka Dynamic Island secara instan tanpa klik, menampilkan 4 tab (**Music**, **Timer**, **System**, **Shelf**).
- **Auto-Hide:** Klik ikon mata di pojok kanan atas Island, atau klik ikon **Rland di Menu Bar / System Tray** → **Toggle Auto-Hide When Idle**.
- **Pin Expanded:** Klik jam di pojok kanan atas untuk menahan Island tetap terbuka (`Pinned`).
- **File Shelf:** Tarik file langsung dari Finder / Explorer ke arah pill untuk menyimpannya sementara.
- **Menu Bar / System Tray:** Menyediakan **Show / Hide Island**, **Toggle Auto-Hide When Idle**, **Recenter on Top**, dan **Quit RustIsland**.

---

## Struktur Project (100% Pure Rust)

```text
Rland/
├── Cargo.toml                  # Single Pure Rust crate (eframe/egui, objc2, sysinfo, tray-icon)
├── app-icon.png                # Ikon aplikasi Rland (512×512)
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
    ├── media.rs                # Deteksi & kontrol media (AppleScript macOS / SMTC Windows + artwork)
    ├── system.rs               # Telemetri CPU, RAM (minimal), baterai & volume OS
    ├── shelf.rs                # File Shelf metadata, Open & Reveal in Finder/Explorer
    ├── spring.rs               # Fisika spring teredam, Apple SF Pro font loader & config Auto-Hide
    └── icons.rs                # Ikon vektor kustom bergaya Apple SF + waveform visualizer
```

---

## Prasyarat

- **Rust toolchain** (`rustc` & `cargo` via [rustup.rs](https://rustup.rs))
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Windows:** Microsoft C++ Build Tools

---

## Instalasi & Build

Clone repository:

```bash
git clone https://github.com/Nocten22/Rland.git
cd Rland
```

### Build untuk macOS (`.app`)

```bash
# Build & pasang langsung ke /Applications/RustIsland.app lalu jalankan:
./scripts/bundle-macos.sh --install

# Atau build saja (output di target/release/bundle/RustIsland.app):
./scripts/bundle-macos.sh
```

> **Tip Auto-Start macOS:** Buka **System Settings → General → Login Items** lalu tambahkan **RustIsland**.

### Build untuk Windows (`.exe`)

Jalankan di PC Windows:

```bash
cargo build --release
```

Binary siap pakai berada di `target\release\rust-island.exe`.

---

## Pengaturan Izin di macOS (Now Playing Browser)

1. **Izin Automation (Wajib):** Klik **Allow** jika macOS menampilkan dialog *"RustIsland wants access to control Brave Browser / Google Chrome / Safari / Spotify"*, atau cek di **System Settings → Privacy & Security → Automation → RustIsland**.
2. **Kontrol Play/Pause & Progress Bar YouTube di Brave / Chrome (Opsional):**
   - Buka menu bar browser: **View → Developer → Allow JavaScript from Apple Events** (atau **Develop → Allow JavaScript from Apple Events** di Safari).

---

<div align="center">
  <sub>100% Pure Rust — tanpa WebView, tanpa Electron, ringan & native untuk macOS dan Windows.</sub>
</div>
