# Dab Browser for Windows (Rust)

Pure-Rust Windows desktop edition of **Dab Browser**. It keeps the mobile app's feature set and design tokens, but uses a sharper, denser desktop shell built on Microsoft WebView2.

## Highlights

- **Crisp desktop chrome** — frameless title bar with integrated tabs, hairline borders, tight 2–12px radii, rectangular hardware-style switches, monochrome radio rings, the brand mark from `assets/images/splash_icon.png`, and the official Phosphor icon set (regular weight, MIT) shared with the mobile app. Light, dark and system themes.
- **Explore & Discover home** — no tool cards; just quick links with favicons, a numeric bookmarks/history/shield ledger, bookmarks and recent history panels, and a dedicated private view. Top sites and the bookmarks panel can each be turned off in Settings.
- **Unified Download Manager** — one modal and one queue for all download mechanisms:
  - **Link** — multi-threaded HTTP Range downloads (1–16 connections per file, bounded by the concurrent-download limit; extra items wait as Queued).
  - **Torrent** — magnet links, `.torrent` URLs and local `.torrent` files through `librqbit`, with live DL/UL speed, peers, pause/resume and remove.
  - **YouTube** — native Innertube extraction returns direct muxed, video-only (up to 4K) and audio-only streams, which are queued through the same download manager.
  - One merged list with source badges (Direct / YouTube / Torrent), All / Active / Completed filters, sort by date/name/size, cancel, remove, open file, and native save dialogs for confirmation when enabled.
- **Tabbed browsing** — InPrivate tabs, middle-click close, Ctrl+Tab cycling, Ctrl+1–9 jump, `target="_blank"` links open as new tabs, live URL/title sync, session persistence, start-up modes (Homepage, Continue where you left off, Google, YouTube, Custom URL), and auto-close for inactive tabs.
- **Omnibox + page info** — smart URL/search resolution, bookmark star, lock/shield status, copy link, search suggestions and SafeSearch preference, plus custom search engines.
- **Ad blocker** — `adblock-rust` hooked into WebView2 `WebResourceRequested`, blocking real scripts/XHR/images/iframes with HTTP 403, plus daily-cached EasyList + EasyPrivacy filters (offline starter rules fallback) and a toolbar shield counter.
- **Settings mirroring mobile** — two-pane categorized settings:
  - **Browsing:** Homepage, Tabs, Default search engine
  - **Controls:** Downloads, App links, Media & playback, Secure DNS
  - **Appearance:** Theme, Text size (50–200% live preview), Toolbar position
  - **Extensions & Data:** Passwords & Autofill, Extensions, Backup & restore, Clear browsing data
  - **About:** Dab Browser, Made By Ajay, GitHub Repo
  - Includes settings search and row summaries.
- **Backup & restore** — `.dabbackup` JSON envelopes with selectable sections (bookmarks, history, settings, quick links, open tabs) and optional AES-256-GCM encryption (PBKDF2-SHA256, 120k iterations).
- **Clear browsing data** — time-ranged history clearing plus WebView2 cookie and cache clearing.
- **Browser importer** — imports bookmarks and history from Chromium-family browsers and Firefox, copying locked SQLite files before reading.
- **Print / Save as PDF, full screen, external app link handling** (ask, open directly, or keep in browser).

### Desktop-specific notes (honest behavior)

- **Toolbar position:** the toolbar stays at the top on Windows; the Bottom option is shown as disabled (`Mobile only`) to mirror mobile without faking it.
- **Secure DNS:** provider and custom DoH URL preferences are saved for parity with Android. WebView2 resolves hosts through Windows, so the selected DoH provider is not applied to page traffic yet.
- **Media & playback:** turning Background playback off pauses page video/audio when leaving a tab; Media controls is saved as a preference (desktop playback controls come from the page and Windows media keys).
- **Extensions:** shown as an honest "No extensions installed" placeholder with the built-in ad blocker status — there is no fake marketplace.
- **Passwords & Autofill:** toggles drive the WebView2 profile's password autosave and general autofill settings.

## Tech Stack

- **Window & Engine:** `tao` + `wry` (WebView2) + `webview2-com` (request hook, print, PDF, browsing-data clearing, profile prefs)
- **Async Runtime & HTTP:** `tokio` + `reqwest` (`rustls-tls`)
- **Storage:** `rusqlite` (bundled SQLite), JSON settings stored under `%LOCALAPPDATA%\DabBrowser`
- **Ad Blocking:** `adblock` (`adblock-rust`, EasyList/uBlock syntax)
- **BitTorrent:** `librqbit`
- **Backup crypto & dialogs:** `aes-gcm`, `pbkdf2`, `sha2`, `base64`, `rfd`
- **Brand icon:** `png` (window icon) and embedded data URI (chrome UI)

## Project Structure

```text
desktop/
  Cargo.toml
  crates/
    dab-core/         # Design tokens, settings models, omnibox resolver, SQLite storage
    dab-importer/     # Detect & import Chrome, Edge, Brave, Vivaldi, Opera, Firefox
    dab-downloader/   # Multi-threaded HTTP range downloader + concurrency queue
    dab-adblock/      # EasyList/uBlock filter engine + offline starter rules
    dab-torrent/      # Async BitTorrent manager (librqbit)
    dab-yt/           # YouTube Innertube extractor (direct formats)
    dab-app/          # Native Windows shell + modular chrome UI
      src/{main,state,ipc,backup,webview_ops,adblock_hook,filter_update}.rs
      src/chrome/{mod,brand_logo,phosphor_icons,markup*,scripts_*,styles_*}.rs
```

## Run

```powershell
cd desktop
cargo test --workspace
cargo run -p dab-app
```

Open a URL from the command line:

```powershell
cargo run -p dab-app -- https://example.com
```

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` / `Ctrl+Shift+N` | New tab / new private tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Shift+A` | Search open & recently closed tabs |
| `Ctrl+W` / `Ctrl+Tab` / `Ctrl+1..9` | Close tab / cycle tabs / jump to tab |
| `Ctrl+L` (also `Ctrl+K`, `Ctrl+E`) | Focus address bar |
| `Ctrl+F` | Find in page (with match count) |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` / `Ctrl+Scroll` | Zoom in / out / reset |
| `Ctrl+Shift+B` | Toggle bookmarks bar |
| `Ctrl+R` / `F5` | Reload |
| `Ctrl+D` | Bookmark current page |
| `Ctrl+J` | Download Manager |
| `Ctrl+H` / `Ctrl+Shift+O` | History / Bookmarks library |
| `Ctrl+,` | Settings |
| `Ctrl+P` | Print |
| `Alt+Left` / `Alt+Right` | Back / forward |
| `F11` | Fullscreen |

## License

MIT
