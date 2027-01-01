<div align="center">

<img src="assets/banner.png" alt="SNTV Web Player Banner" width="100%">

# SNTV Web Player

**Fast, zero-CDN, keyboard- and TV-friendly live IPTV web player.**
Bring your own `.m3u` / `.m3u8` playlists — runs locally, on Smart TVs, and on any free static host.

<p>
  <a href="https://snehal1ug.github.io/sntv-web/"><img src="https://img.shields.io/badge/Live%20Demo-GitHub%20Pages-00e5ff?style=for-the-badge&logo=github&logoColor=white" alt="Live Demo"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public.apk"><img src="https://img.shields.io/badge/Download-Android%20%2F%20TV%20APK-3ddc84?style=for-the-badge&logo=android&logoColor=white" alt="Download Android / TV APK"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-0078d4?style=for-the-badge&logo=windows&logoColor=white" alt="Download Windows EXE"></a>
  <a href="https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/sntv-public_3.4.10_amd64.deb"><img src="https://img.shields.io/badge/Download-Linux%20DEB-e95420?style=for-the-badge&logo=ubuntu&logoColor=white" alt="Download Linux DEB"></a>
  <img src="https://img.shields.io/badge/Version-3.4.10-c026d3?style=for-the-badge" alt="Version 3.4.10">
  <img src="https://img.shields.io/badge/Zero--CDN-Self--Contained-22c55e?style=for-the-badge" alt="Zero CDN">
  <img src="https://img.shields.io/badge/Node-18%2B-339933?style=for-the-badge&logo=node.js&logoColor=white" alt="Node 18+">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-fbbf24?style=for-the-badge" alt="MIT License"></a>
</p>

[Live Demo](https://snehal1ug.github.io/sntv-web/) · [Downloads](#-downloads-android-tv-windows--linux) · [Features](#-features) · [Screenshots](#-screenshots) · [Local Setup](#-local-testing) · [Free Hosting](#-free-hosting) · [Shortcuts](#-keyboard--tv-remote-shortcuts)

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

## 📦 Downloads (Android TV, Windows & Linux)

All downloads are **clean Bring-Your-Own-Playlist editions** with **zero** bundled channels — open **Playlists** after launching to add your own `.m3u` / `.m3u8` URL or local file.

| Platform | Download | Size | Notes |
|---|---|---|---|
| **Android / Android TV** | [SNTV-Public.apk (`v3.4.10`)](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public.apk) | `7.8 MB` | `com.sntv.player.public` · Android 5.0+ (`minSdk 21`, `targetSdk 34`) · Native Media3 ExoPlayer + FFmpeg (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`) |
| **Windows (x64 Portable)** | [SNTV-Public.exe (`v3.4.10`)](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public.exe) · [ZIP](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public-Windows-x64.zip) | `2.46 MB` (`935 KB` zip) | Zero Node install · Embedded UI + local SSRF-guarded `/proxy` (supports `jmp2.uk`, `http://`, raw-IP & AES-128 streams) · Launches Edge/Chrome `--app=` mode (H.264/AAC) |
| **Linux (Ubuntu / Debian amd64)** | [sntv-public_3.4.10_amd64.deb](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/sntv-public_3.4.10_amd64.deb) · [ZIP](https://github.com/snehal1ug/sntv-web/releases/download/v3.4.10/SNTV-Public-Linux-amd64-deb.zip) | `849 KB` | Zero Node install · Installs `/usr/bin/sntv-public` + app menu entry + icon · Embedded UI + local `/proxy` · Install via `sudo apt install ./sntv-public_3.4.10_amd64.deb` |

- **Release Notes:** [v3.4.10 Release Page](https://github.com/snehal1ug/sntv-web/releases/tag/v3.4.10)
- **APK SHA-256:** `cb0a7db5922b638f14779bd8c341e22080e7f65d5027f12934985731d126f092`
- **EXE SHA-256:** `234a17ca6ec9f3c4476091b28468437491f935c71450cd2d707af1b477c9255c`
- **Windows ZIP SHA-256:** `64131384a3b09b96bfe7feab8f8f41831a50bb788ba5b7606e5dbaf014bbdd47`
- **DEB SHA-256:** `4c9099d7be0df151e3d4c11cd8a885dd6ecfbb8b8ed2a00f9264eecba7b9ac03`
- **Linux ZIP SHA-256:** `8be2d9d7e7c0c1cbc8c59b865cbce39f65742c6ff9c0497662701b5778f3d9d7`

> **Windows SmartScreen:** Because the portable `.exe` is not EV code-signed, click **More info → Run anyway** on first launch, and keep the small launcher console open while watching.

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
