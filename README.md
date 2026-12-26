# RustIsland — Native Dynamic Island for macOS & Windows

Aplikasi **Dynamic Island native** lintas platform (macOS & Windows) berbasis **Rust + Tauri v2** dengan animasi *spring* bergaya Apple.

## Fitur Utama
- **Now Playing (Live Media Control):** Mendeteksi lagu aktif dari **Spotify / Apple Music** (macOS) dan **Windows SMTC** (Spotify, YouTube Music, browser, dll.) lengkap dengan album art, waveform animasi, dan tombol Play/Pause/Next/Prev.
- **Timer & Stopwatch:** Countdown preset (`1m`, `5m`, `10m`, `25m`) + Stopwatch presisi dengan *detached satellite bubble* jika berjalan bersamaan dengan musik.
- **Status Sistem Real-Time:** Baterai + animasi HUD *Charging*, CPU & RAM monitor, serta slider **Volume sistem asli**.
- **AirDrop-Style File Shelf:** Tarik & lepas (*drag & drop*) file langsung ke Dynamic Island untuk disimpan sementara, dibuka cepat, atau ditampilkan di Finder / File Explorer.
- **Native Overlay & System Tray:** Window transparan tanpa bingkai (*always-on-top*), otomatis mengecil mengikuti ukuran pill agar tidak menghalangi klik di layar, serta ikon di Menu Bar / System Tray.

## Menjalankan di macOS (Development)
```bash
npm install
npm run tauri dev
```

## Build Installer Native
### macOS (`.app` & `.dmg`)
```bash
npm run tauri build
```
Hasil build berada di `src-tauri/target/release/bundle/macos/` dan `src-tauri/target/release/bundle/dmg/`.

### Windows (`.exe` / `.msi` / NSIS)
Jalankan perintah berikut di mesin Windows (dengan Rust + Node.js + WebView2 terpasang):
```bash
npm install
npm run tauri build
```
Hasil installer berada di `src-tauri/target/release/bundle/nsis/` dan `src-tauri/target/release/bundle/msi/`.
