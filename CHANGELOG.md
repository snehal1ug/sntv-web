# Changelog

All notable changes to **SNTV Player** (`snehal1ug/sntv-web`) are documented here.

## [3.4.11] — 2027-01-02

### Added
- **Universal macOS app (`SNTV-Player-macOS-universal.zip`)** — single `arm64` + `x86_64` bundle (`SNTV Player.app`) with custom `.icns` icon, ad-hoc signature, native Dock menu (`⌘O` open window / `⌘Q` quit), and embedded Rust `/proxy` backend.
- **Automatic window-close shutdown (`--auto-exit`)** across **macOS, Windows, and Linux** — closing the player window sends `/__bye` via `navigator.sendBeacon()` and cleanly shuts down the local server after a `4s` refresh grace period (`180s` idle heartbeat fallback for crashed browsers).
- **One-shot local `/proxy` fallback** on `localhost:8080` / `127.0.0.1:8080` for streams that fail directly.
- **`CHANGELOG.md`** and Node 24-ready GitHub Actions (`actions/checkout@v7`, `actions/upload-artifact@v7`).

### Changed
- Rebranded public release, apps, manifests, and README from **SNTV Public** to **SNTV Player** (Android package ID stays `com.sntv.player.public` so it installs cleanly alongside private builds).
- Linux `.deb` renamed to `sntv-player_3.4.11_amd64.deb` with `Replaces/Conflicts: sntv-public` for clean upgrades.
- Desktop launcher banner generalized to `SNTV Player v3.4.11 (Desktop Launcher)`.

### Fixed
- macOS `.app` and backend server no longer stay running in the background after closing the player window.

## [3.4.10] — 2026-12-31

### Added
- Initial public Bring-Your-Own-Playlist release of SNTV Web Player (zero bundled channels, zero CDN requests, bundled `hls.js` + `mpegts.js`, PWA assets, and free hosting configs for GitHub Pages, Cloudflare Pages, Netlify, and Vercel).
- Initial **Android / Android TV APK** (Media3 ExoPlayer + FFmpeg decoders for `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`).
- Initial portable **Windows x64 `.exe` / `.zip`** and **Linux `amd64` `.deb` / `.zip`** launchers built & smoke-tested via GitHub Actions.
