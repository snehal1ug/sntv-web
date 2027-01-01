<div align="center">

<img src="assets/banner.png" alt="SNTV Web Player Banner" width="100%">

# SNTV Player

**Fast, zero-CDN, keyboard- and TV-friendly live IPTV player.**
Bring your own `.m3u` / `.m3u8` playlists — runs on **Android TV, macOS (Universal), Windows, Linux**, and any free static web host.

<p>
  <a href="https://snehal1ug.github.io/sntv-web/"><img src="https://img.shields.io/badge/Live%20Demo-GitHub%20Pages-00e5ff?style=for-the-badge&logo=github&logoColor=white" alt="Live Demo"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player.apk"><img src="https://img.shields.io/badge/Android%20%2F%20TV-APK-3ddc84?style=for-the-badge&logo=android&logoColor=white" alt="Download Android / TV APK"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player-macOS-universal.zip"><img src="https://img.shields.io/badge/macOS-Universal%20APP-000000?style=for-the-badge&logo=apple&logoColor=white" alt="Download macOS Universal APP"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player.exe"><img src="https://img.shields.io/badge/Windows-x64%20EXE-0078d4?style=for-the-badge&logo=windows&logoColor=white" alt="Download Windows EXE"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/sntv-player_3.4.11_amd64.deb"><img src="https://img.shields.io/badge/Linux-amd64%20DEB-e95420?style=for-the-badge&logo=ubuntu&logoColor=white" alt="Download Linux DEB"></a>
  <img src="https://img.shields.io/badge/Version-3.4.11-c026d3?style=for-the-badge" alt="Version 3.4.11">
  <img src="https://img.shields.io/badge/Zero--CDN-Self--Contained-22c55e?style=for-the-badge" alt="Zero CDN">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-fbbf24?style=for-the-badge" alt="MIT License"></a>
</p>

[Live Demo](https://snehal1ug.github.io/sntv-web/) · [Downloads](#-downloads-android-tv-macos-windows--linux) · [Features](#-features) · [Screenshots](#-screenshots) · [Local Setup](#-local-testing) · [Free Hosting](#-free-hosting) · [Shortcuts](#-keyboard--tv-remote-shortcuts) · [Changelog](CHANGELOG.md)

</div>

---

> **Legal Disclaimer:** SNTV is a **media player only**. It does **not** host, bundle, index, or provide any IPTV channels or streams. Users must supply their own `.m3u` / `.m3u8` files or URLs that they are legally authorized to watch.

---

## ✨ Features

| Category | What You Get |
|---|---|
| **Bring Your Own Playlists** | Load multiple local `.m3u` / `.m3u8` files or remote URLs (stored privately in your browser's IndexedDB) |
| **100% Zero-CDN** | `hls.js` and `mpegts.js` are bundled locally in `vendor/` — fast offline startup with zero third-party script requests |
| **TV & Keyboard First** | Spatial D-pad / arrow navigation, `0–9` direct channel zap, `CH±`, quick category chips, and clean `Escape` back stack |
| **4 Themes & Frost Modes** | **Neon Pulse**, **Solar Ember**, **Emerald Cyber**, and **Obsidian** — with theme-preserving **Crisp TV**, **Soft Frost**, and **Full Blur** modes |
| **Smart Playback** | `1080p` / `720p` / `Auto` quality capping in `hls.js`, H.264 preference over HEVC for browser stability, automatic retry, and clear `OFF` indicators on offline streams |
| **Favorites & History** | Pin favorites with live keyboard reordering, drag-and-drop channel ordering, and auto-pruned 7-day watch history |
| **PWA & Installable** | Includes `manifest.webmanifest`, vector `favicon.svg`, and `icon-192.png` |
| **Free Hosting Ready** | Preconfigured for **GitHub Pages**, **Cloudflare Pages**, **Netlify**, and **Vercel** (`~1.1 MB` app footprint) |

---

## 📸 Screenshots

| Live TV Guide (Empty BYO State) | Settings & Themes |
|---|---|
| ![SNTV Home](assets/screenshot-home.png) | ![SNTV Settings](assets/screenshot-settings.png) |

<p align="center">
  <img src="assets/screenshot-playlists.png" alt="SNTV Playlists Modal" width="72%">
  <br>
  <em>Playlists Manager — load local <code>.m3u</code> / <code>.m3u8</code> files or paste remote playlist URLs</em>
</p>

---

## 📦 Downloads (Android TV, macOS, Windows & Linux)

All downloads are **clean Bring-Your-Own-Playlist editions** with **zero** bundled channels — open **Playlists** after launching to add your own `.m3u` / `.m3u8` URL or local file.

| Platform | Download | Size | Notes |
|---|---|---|---|
| **Android / Android TV** | [SNTV-Player.apk (`v3.4.11`)](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player.apk) | `7.8 MB` | `com.sntv.player.public` · Android 5.0+ (`minSdk 21`, `targetSdk 34`) · Native Media3 ExoPlayer + FFmpeg (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`) |
| **macOS (Universal)** | [SNTV-Player-macOS-universal.zip (`v3.4.11`)](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player-macOS-universal.zip) | `2.46 MB` | One build for **both Apple Silicon (M1–M4) & Intel** (macOS 11+) · `SNTV Player.app` with Dock/Quit menu (`⌘Q`) + local `/proxy` |
| **Windows (x64 Portable)** | [SNTV-Player.exe (`v3.4.11`)](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player.exe) · [ZIP](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player-Windows-x64.zip) | `2.46 MB` (`964 KB` zip) | Zero Node install · Embedded UI + local SSRF-guarded `/proxy` (`jmp2.uk`, `http://`, raw-IP, AES-128) · Launches Edge/Chrome `--app=` mode |
| **Linux (Ubuntu / Debian amd64)** | [sntv-player_3.4.11_amd64.deb](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/sntv-player_3.4.11_amd64.deb) · [ZIP](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.11/SNTV-Player-Linux-amd64-deb.zip) | `849 KB` | Installs `/usr/bin/sntv-player` + icon + menu entry · `sudo apt install ./sntv-player_3.4.11_amd64.deb` (replaces `sntv-public`) |

- **Release Notes:** [v3.4.11 Release Page](https://github.com/snehal1ug/sntv-web/releases/tag/v3.4.11)
- **APK SHA-256:** `69c50996504a11fd3fb4228b6ff3791ee332ae973de98481b5bcdb8251efceb3`
- **macOS Universal ZIP SHA-256:** `8eaa4635663f0a2b082d473cab8687086fab667466ab4e75d3a9431994a45cd1`
- **Windows EXE SHA-256:** `0c852a6904c623d059db544a04cd7464604bd28ed7ca412dd631a3b135e971c0`
- **Windows ZIP SHA-256:** `1eee535babdde5aaea22814ff163eb5eab853c1e564f02e96bebe9dcd3237e19`
- **Linux DEB SHA-256:** `8c7d0cbac2397c64208c9657686148fcc04038eb003347ffc5ae07c083df0d97`
- **Linux ZIP SHA-256:** `a15162ce9f444d653c376c3eaf4dded4d849d92076063b246655525e0be26ee`

> **First Launch Notes:** On **macOS** (ad-hoc signed), **Right-click → Open** once (or allow in System Settings → Privacy & Security). On **Windows** (unsigned), click **More info → Run anyway** and keep the small launcher console open while watching.

---

## 🚀 Local Testing

Requires **Node.js 18+**. Zero `npm install` needed.

```bash
git clone https://github.com/snehal1ug/sntv-web.git
cd sntv-web
./start-local.sh
# or: npm start
```

Open **`http://localhost:8080/`**, click **Playlists**, and add your `.m3u` / `.m3u8` file or URL (see [`sample.m3u`](sample.m3u) for format).

- **Test on phones / Smart TVs on the same Wi-Fi:**
  ```bash
  HOST=0.0.0.0 npm start
  ```
- **Local CORS proxy:** `server.js` includes an SSRF-guarded `/proxy?url=...` endpoint for `localhost:8080` testing.

---

## ☁️ Free Hosting

Every major free static host works out of the box (no build step, publish directory `.`):

| Platform | Config Included | Notes |
|---|---|---|
| **GitHub Pages** | `.nojekyll` | **Settings → Pages → Deploy from branch (`main`, `/ (root)`)** |
| **Cloudflare Pages** | `_headers`, `_redirects` | Fastest global CDN with unlimited static bandwidth |
| **Netlify** | `netlify.toml`, `_headers`, `_redirects` | Drag-and-drop at [app.netlify.com/drop](https://app.netlify.com/drop) |
| **Vercel** | `vercel.json` | Run `npx vercel --prod` (Framework: **Other**) |

> **HTTPS & Mixed Content Note:** Browsers block plain `http://` streams on `https://` pages and require CORS headers from stream servers. Use HTTPS, CORS-enabled playlists on static hosts, or run `./start-local.sh` locally on `http://localhost:8080/`.

---

## ⌨️ Keyboard & TV Remote Shortcuts

| Key | Action |
|---|---|
| `↑` `↓` `←` `→` | Navigate channels, chips, controls, and modals |
| `Enter` / `OK` | Play channel / activate button *(hold to toggle Favorite)* |
| `0–9` | Direct channel number zap |
| `PageUp` / `PageDown` | Next / Previous channel (`CH+` / `CH-`) |
| `Space` | Play / Pause |
| `M` | Mute *(or toggle Reorder mode on Favorites)* |
| `G` | Open Channel Groups modal |
| `/` | Search channels or groups |
| `I` | Toggle stream info / codec stats overlay |
| `F` | Toggle fullscreen |
| `R` / `0` | Retry / reload active stream |
| `L` | Switch to last played channel |
| `Escape` / `Back` | Step back / close modal / exit prompt |

---

## 🔒 Privacy & Storage

- All playlists, favorites, themes, and 7-day watch history stay **100% in your browser** (`localStorage` + `IndexedDB`).
- No analytics, no tracking, no backend database.
- `.gitignore` excludes `*.m3u` and `*.m3u8` (except `sample.m3u`) so personal playlists are never committed accidentally.

---

## 👤 Author & License

Built by **[Snehal Patel](https://github.com/snehal1ug)**.

Released under the [MIT License](LICENSE).
