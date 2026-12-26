<div align="center">

<img src="./app-icon.png" width="128" height="128" alt="Rland App Icon" />

# Rland (RustIsland)

**Native Dynamic Island untuk macOS & Windows berbasis Rust + Tauri v2**

[![Rust](https://img.shields.io/badge/Rust-Edition_2021-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8D8?logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.7-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![macOS](https://img.shields.io/badge/macOS-Native_NSPanel-000000?logo=apple&logoColor=white)](#build-untuk-macos-app--dmg)
[![Windows](https://img.shields.io/badge/Windows-SMTC_Ready-0078D6?logo=windows&logoColor=white)](#build-untuk-windows-exe--msi)

Tampilan obsidian hitam pekat dengan fisika animasi *spring* bergaya Apple, tetap tampil di atas aplikasi **Fullscreen macOS**, mendukung **Now Playing dari browser maupun aplikasi musik**, **Timer & Stopwatch**, **System Monitor**, **File Shelf (AirDrop-style)**, dan mode **Auto-Hide**.

</div>

---

## Fitur Utama

| Fitur | Deskripsi |
| --- | --- |
| **Now Playing (Native & Browser)** | Mendeteksi lagu/video aktif dari **Spotify**, **Apple Music**, serta browser (**Brave**, **Google Chrome**, **Safari**, **Arc**, **Microsoft Edge** — YouTube, YouTube Music, Spotify Web, SoundCloud, Twitch, Netflix) lengkap dengan **artwork / thumbnail YouTube**, animasi *waveform*, dan tombol **Prev / Play-Pause / Next**. Di Windows menggunakan **Windows SMTC** sehingga otomatis mendukung semua aplikasi media & browser. |
| **Native Fullscreen Overlay (macOS)** | Menggunakan **`NSPanel`** native (`tauri-nspanel`) dengan flag `NonactivatingPanel`, `FullScreenAuxiliary`, `CanJoinAllSpaces`, dan `LSUIElement = true` agar Dynamic Island tetap mengambang rapi di atas aplikasi **Fullscreen** tanpa mengganggu fokus atau keluar dari Fullscreen Space. |
| **Auto-Hide & Hover Reveal** | Dapat diaktifkan lewat ikon mata (`Eye/EyeOff`) di dalam Island atau menu bar **Toggle Auto-Hide When Idle**. Saat idle, pill menyusut menjadi garis tipis di tepi atas layar dan otomatis muncul kembali ketika kursor diarahkan ke tengah-atas layar atau ada notifikasi HUD. |
| **Timer & Precision Stopwatch** | Countdown dengan preset cepat (`1m`, `5m`, `10m`, `25m`) dan Stopwatch presisi berwarna *Apple Amber*. Jika berjalan bersamaan dengan musik, otomatis memunculkan **Detached Satellite Bubble** di samping pill utama. |
| **System Monitor & Live HUD** | Memantau **Baterai**, **CPU**, dan **RAM** secara real-time (`sysinfo`), lengkap dengan slider **Volume sistem asli** serta animasi HUD otomatis saat charger terpasang atau volume berubah. |
| **AirDrop-Style File Shelf** | Tarik & lepas (*drag & drop*) file atau folder dari Finder / File Explorer langsung ke Dynamic Island untuk disimpan sementara, dibuka cepat, atau ditampilkan di foldernya. |
| **Dynamic Click-Safe Window** | Ukuran window transparan otomatis menyusut mengikuti ukuran pill saat tertutup sehingga area layar di sekitarnya tetap 100% bisa diklik. |

---

## Cara Menggunakan

- **Hover / Klik Pill:** Membuka tampilan penuh Dynamic Island dengan 4 tab (**Music**, **Timer**, **System**, **Shelf**).
- **Auto-Hide:** Klik ikon mata di pojok kanan atas tampilan *expanded*, atau klik kanan/kiri ikon **Rland di Menu Bar / System Tray** → **Toggle Auto-Hide When Idle**.
- **Pin Expanded:** Klik jam di pojok kanan atas tampilan *expanded* untuk menahan Island tetap terbuka (`Pinned`).
- **File Shelf:** Tarik file langsung dari Finder / Explorer ke arah pill — Island otomatis membuka tab **Shelf** siap menampung file.
- **Menu Bar / System Tray:** Menyediakan kontrol cepat **Show / Hide Island**, **Toggle Auto-Hide When Idle**, **Recenter on Top**, dan **Quit RustIsland**.

---

## Arsitektur & Struktur Project

```text
rust-island/
├── app-icon.png                  # Ikon aplikasi Rland (512×512)
├── src/                          # Frontend UI (React 19 + TypeScript + Tailwind + Framer Motion)
│   ├── App.tsx                   # State utama Dynamic Island, animasi spring, Auto-Hide & HUD
│   ├── types.ts                  # Definisi tipe data Media, SystemStats, ShelfFile
│   └── components/
│       ├── MediaView.tsx         # Kontrol Now Playing, album art & progress bar
│       ├── TimerView.tsx         # Countdown timer presets & stopwatch
│       ├── SystemView.tsx        # Monitor Battery, CPU, RAM & Volume slider
│       ├── ShelfView.tsx         # AirDrop-style File Shelf (Open / Reveal / Remove)
│       └── Waveform.tsx          # Animasi audio visualizer
└── src-tauri/                    # Native Backend (Rust + Tauri v2)
    ├── Info.plist                # Konfigurasi macOS LSUIElement & izin Automation
    ├── tauri.conf.json           # Konfigurasi window transparan frameless & bundler
    ├── Cargo.toml                # Dependensi Rust (tauri, tauri-nspanel, sysinfo, chrono)
    └── src/
        ├── lib.rs                # NSPanel Fullscreen macOS, tray, dynamic sizing & drag-drop
        ├── media.rs              # Deteksi & kontrol media (AppleScript macOS / SMTC Windows)
        ├── system.rs             # Telemetri CPU, RAM, baterai & volume OS
        └── shelf.rs              # Metadata file, buka file & reveal di Finder/Explorer
```

---

## Prasyarat

- **Node.js** `>= 18` & **npm**
- **Rust toolchain** (`rustc` & `cargo` via [rustup.rs](https://rustup.rs))
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Windows:** Microsoft C++ Build Tools & WebView2 Runtime (sudah bawaan di Windows 11)

---

## Instalasi & Pengembangan (Development)

Clone repository dan install dependensi:

```bash
git clone https://github.com/Nocten22/Rland.git
cd Rland
npm install
```

Jalankan dalam mode development (*live reload* frontend & Rust):

```bash
npm run tauri dev
```

---

## Build Aplikasi Native

### Build untuk macOS (`.app` / `.dmg`)

```bash
# Build bundle .app saja (cepat)
npm run tauri build -- --bundles app

# Atau build lengkap (.app + installer .dmg)
npm run tauri build
```

Hasil build berada di:
- `src-tauri/target/release/bundle/macos/RustIsland.app`
- `src-tauri/target/release/bundle/dmg/`

Pasang langsung ke folder **Applications** agar mudah dibuka lewat Spotlight (`⌘ + Space` → `RustIsland`):

```bash
rm -rf /Applications/RustIsland.app
cp -R src-tauri/target/release/bundle/macos/RustIsland.app /Applications/RustIsland.app
open /Applications/RustIsland.app
```

> **Tip Auto-Start macOS:** Buka **System Settings → General → Login Items** lalu tambahkan **RustIsland** agar otomatis berjalan saat Mac dinyalakan.

### Build untuk Windows (`.exe` / `.msi`)

Jalankan perintah berikut di PC Windows:

```bash
npm install
npm run tauri build
```

Hasil installer berada di:
- `src-tauri/target/release/bundle/nsis/` (`.exe`)
- `src-tauri/target/release/bundle/msi/` (`.msi`)

---

## Pengaturan Izin di macOS (Now Playing Browser)

1. **Izin Automation (Wajib):** Saat pertama kali dijalankan, klik **Allow** jika macOS menampilkan dialog *"RustIsland wants access to control Brave Browser / Google Chrome / Safari / Spotify"*. Pengaturan ini juga bisa dicek di **System Settings → Privacy & Security → Automation → RustIsland**.
2. **Kontrol Play/Pause & Progress Bar YouTube di Brave / Chrome (Opsional tapi Disarankan):**
   - Buka menu bar browser di bagian atas layar: **View → Developer → Allow JavaScript from Apple Events**.
   - Untuk **Safari**: aktifkan **Develop → Allow JavaScript from Apple Events**.

---

## Tech Stack

- **Core & OS Integration:** Rust, Tauri v2, `tauri-nspanel` (macOS AppKit `NSPanel`), `sysinfo`
- **UI & Motion:** React 19, TypeScript, Tailwind CSS, Framer Motion, Lucide Icons
- **Build Tooling:** Vite 6, Cargo

---

<div align="center">
  <sub>Dibangun dengan Rust & Tauri v2 — ringan, responsif, dan native untuk macOS & Windows.</sub>
</div>
