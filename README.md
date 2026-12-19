<div align="center">
  <img src="assets/images/NewDabIcon.png" width="140" alt="Dab Browser app icon">

  <h1>Dab Browser</h1>

  <p><strong>Browse fast. Block the noise. Download everything.</strong></p>

  <p>
    A GeckoView-powered Android browser with a <strong>multi-threaded download manager</strong>,
    built-in YouTube downloader, any-site media grabber, BitTorrent client, encrypted <code>.dabbackup</code>
    backup &amp; restore, and one-tap <strong>uBlock Origin</strong> ad blocking — wrapped in a Flutter UI
    built on Material 3, with Expressive-inspired shapes and spring motion.
  </p>

  <p>
    <img alt="Version" src="https://img.shields.io/badge/Version-2.5.0-111827?style=for-the-badge" />
    <img alt="Flutter" src="https://img.shields.io/badge/Flutter-3.41-02569B?style=for-the-badge&logo=flutter&logoColor=white" />
    <img alt="Dart" src="https://img.shields.io/badge/Dart-3.12+-0175C2?style=for-the-badge&logo=dart&logoColor=white" />
    <img alt="GeckoView" src="https://img.shields.io/badge/GeckoView-162-FF7139?style=for-the-badge&logo=firefox&logoColor=white" />
    <img alt="Kotlin" src="https://img.shields.io/badge/Kotlin-Native-7F52FF?style=for-the-badge&logo=kotlin&logoColor=white" />
    <img alt="Android" src="https://img.shields.io/badge/Android-7.0%2B-3DDC84?style=for-the-badge&logo=android&logoColor=white" />
    <img alt="Material 3" src="https://img.shields.io/badge/Material%203-Expressive--inspired-6750A4?style=for-the-badge&logo=materialdesign&logoColor=white" />
  </p>
</div>

---

## 🧭 At a Glance

| Highlight | Detail |
|---|---|
| 🌐 **Browser engine** | Mozilla GeckoView `162.0.20261204170453` · single shared `GeckoView` with `GeckoSessionManager` |
| 🎨 **Interface** | Flutter + Material 3 with an Expressive-inspired design layer, light/dark/system themes, adaptive tablet layout, Phosphor icons |
| ⬇️ **Download engine** | Native Kotlin, 1–16 parallel HTTP range connections per file, direct file open |
| 🚦 **Concurrency** | 1–10 downloads at once, or Unlimited |
| 🎬 **Media protocols** | HTTP(S), HLS, DASH, YouTube adaptive streams, BitTorrent, background playback |
| 🔐 **Backup & Restore** | Selective `.dabbackup` container with AES-256-GCM password encryption |
| 🛡️ **Privacy** | uBlock Origin opt-in, hardened private tabs, Android Autofill, DNS-over-HTTPS |
| 📱 **Platform** | Android 7.0+ (API 24+) · `com.dab.browser` (stable) / `com.dab.browser.beta` (beta) |
| 🧰 **Build** | Gradle Kotlin DSL · JVM 17 · R8 minify + resource shrinking · App Zygote & Baseline Profile |

---

## 📸 Screenshots

### Browser, Navigation & Background Play

| Overflow Menu & Quick Grid | Background Playback | Search Engines | App Links |
|:---:|:---:|:---:|:---:|
| <img src="ScreenShots/Menu.jpg" width="210" alt="Overflow menu with 3x2 quick action grid" /> | <img src="ScreenShots/BackgroundPlay.jpg" width="210" alt="Background media playback" /> | <img src="ScreenShots/SearchEngine.jpg" width="210" alt="Search engine settings" /> | <img src="ScreenShots/AppLinks.jpg" width="210" alt="External app links settings" /> |

### Download Manager & YouTube Downloader

| YouTube Downloads | Download Manager | Download Details | Transfer Controls |
|:---:|:---:|:---:|:---:|
| <img src="ScreenShots/Ytdownload.jpg" width="210" alt="YouTube stream download picker" /> | <img src="ScreenShots/download2.jpg" width="210" alt="Download manager view" /> | <img src="ScreenShots/Download3.jpg" width="210" alt="Download details screen" /> | <img src="ScreenShots/Download4.jpg" width="210" alt="Download confirmation and details" /> |

### BitTorrent Client

| Torrent Overview | Torrent Details | Torrent Files & Controls |
|:---:|:---:|:---:|
| <img src="ScreenShots/Torrent1.jpg" width="210" alt="Torrent view 1" /> | <img src="ScreenShots/Torrent2.jpg" width="210" alt="Torrent view 2" /> | <img src="ScreenShots/Torrent3.jpg" width="210" alt="Torrent view 3" /> |

### Privacy, Backup & Extensions

| Extensions | Encrypted `.dabbackup` | DNS-over-HTTPS |
|:---:|:---:|:---:|
| <img src="ScreenShots/Extensions.jpg" width="210" alt="Extensions manager" /> | <img src="ScreenShots/Backup.jpg" width="210" alt="Encrypted backup and restore screen" /> | <img src="ScreenShots/DNS.jpg" width="210" alt="DNS-over-HTTPS settings" /> |

---

## ✨ Feature Tour

### 🌐 Browser, Tabs & Navigation

Dab is a real GeckoView browser, not a WebView skin — powered by a **single shared `GeckoView`** and a native **`GeckoSessionManager`** that keeps background sessions lightweight and switches tabs smoothly.

| | Feature | What it does |
|---|---|---|
| 🦊 | **GeckoView 162** | Mozilla's full browser engine brings desktop-grade rendering, modern web standards and standard WebExtensions to Android. |
| 🧭 | **Unified toolbar (top or bottom)** | One compact `BrowserUnifiedBar` replaces the old stacked bottom bar — left-extended URL bar, dynamic `+` New Tab button (hidden on Home), incognito toggle, tab-count chip with swipe-to-switch-tab, and a 3-dot overflow menu. |
| 📐 | **Universal dynamic toolbar clipping** | Uses GeckoView's `setDynamicToolbarMaxHeight` + animated `setVerticalClipping` so fixed bottom bars (YouTube, YouTube Music, web apps) stay flush above the toolbar when visible and flush at the screen edge when hidden — without reflowing on keyboard toggle. |
| 🗂️ | **Compact tab management** | Uniform-height `BrowserTabsSheet` showing newest tabs first, icon-only Normal/Private segments with detective icon, close-all menu, and auto-closing when the last tab is closed. Separate normal & private pools with normal-tab session restore. |
| 🕶️ | **Hardened private browsing** | Isolated private tabs, private home screen, lifecycle privacy shield before leaving the foreground, instant surface teardown, non-exported `PrivateTabsActionReceiver` to close private tabs from the notification without opening the app, no history, and no Autofill save prompts. |
| 🔎 | **Smart omnibox** | URL/query detection, instant local matches from bookmarks and history, live remote suggestions, Stop button while loading, and a suggestion toggle. |
| 🔁 | **Reliable navigation & retry** | Per-tab `requestedUrl` tracking ignores stale `about:*`/external schemes; failed, hung or blank loads retry cleanly through a native retry funnel. |
| 🔀 | **Search engines** | Google, DuckDuckGo, Bing, Brave Search, Startpage and custom engine URLs. |
| 🖥️ | **Per-tab desktop mode** | Request desktop sites for one tab without changing the others. |
| 🔍 | **Find in page** | Debounced search with match counter and previous/next controls. |
| 👆 | **Long-press context menu** | Open link in new/private tab, copy link or link text, download link, share link, save media, copy media address and share media. |
| 📤 | **System share & App Links** | Share the current URL through the Android share sheet and control non-browser App Link handoff (`ExternalAppLinkHandler`). |
| 🔄 | **Pull-to-refresh** | Native AndroidX swipe refresh gated to the scroll container actually under the finger so nested scrollers keep their gestures; disabled during pinch-to-zoom. |
| 🎧 | **Background media playback** | Native `BrowserMediaCoordinator` + `BrowserMediaService` keep audio/video playing in the background with lock-screen/notification controls and tab-title fallback. |
| ⛶ | **Fullscreen done right** | HTML5 video fullscreen auto-locks orientation from aspect ratio; menu also offers immersive fullscreen. |
| 🔐 | **Autofill** | Native Android Autofill / password-manager integration, suppressed in private tabs. |
| ⚡ | **Launcher shortcuts** | Monochrome, theme-aware Android shortcuts for **New tab** and **New private tab** on cold start or resume. |
| 📱 | **Tablet / large-screen UI** | Adaptive tablet tab strip, top toolbar layout, and two-pane Settings panel (`SettingsTwoPaneLayout`). |
| 🏠 | **Home that feels yours** | “Explore & Discover” start page with quick links, bookmark cards, custom homepage URL, startup behaviour and new-tab behaviour. |

---

### ⬇️ Multi-Threaded Download Manager

Downloads are handled by a native Kotlin engine — not a Dart loop — with a foreground service, SQLite checkpoints and real segmented transfers.

| | Capability | Details |
|---|---|---|
| 🧵 | **Parallel segments** | Split one file across **1–16 bounded HTTP range connections**. Quick presets: 1, 2, 4, 6, 8, 10, 12, 16. |
| 🚦 | **Concurrent downloads** | Run **1–10 downloads simultaneously**, or slide to **Unlimited**. |
| 🎚️ | **Speed limits** | Global and per-task download caps; per-task torrent upload caps. Presets from 256 KB/s to 10 MB/s plus fine-grained slider values. |
| ⏯️ | **Queue & control** | Start now or queue, pause/resume individual tasks, pause/resume all, cancel, and delete the record or file. Equal-width action bar keeps `Share` and `Delete` aligned when `Redownload` appears. |
| 💾 | **True resume** | Segment offsets, downloaded byte counts and task metadata are persisted in SQLite (`downloads.db`, schema v8). Killing the app doesn't restart a download from zero. |
| 🛟 | **Range fallback** | If a server ignores or rejects `Range`, the engine automatically resets and continues as a single sequential stream instead of failing. |
| 🔗 | **Link healing** | Expired YouTube stream links are refreshed in the background and resume from the same offset. |
| 📡 | **Smart probing** | Resolves the final URL, MIME type, filename, size and range support before starting; mirrors the result into the task card. |
| 📂 | **Direct open & duplicate check** | Open completed files directly from the app, with smart duplicate detection (`Keep both`, `Replace`, `Cancel`) and extension-safe filename sanitization. |
| 📋 | **Many ways to add** | Manual URL, clipboard shortcut, long-press link, browser download prompt, media grabber, magnet link or `.torrent` file. |
| 🧾 | **Download dossier** | Keyboard-safe start sheet with file identity, exact bytes, resume support, free-space headroom, save-as with extension badge, source link, referer and advanced request details, plus Queue / Start actions. |
| 🪟 | **Download dashboard** | Monochrome task cards, segmented progress bars, speed/ETA/average speed, date grouping & sorting, multi-select bulk delete, filters, storage meter and file-type icons. |
| 🔔 | **Native notifications** | Foreground-service progress notification with wake-lock protection and per-task updates. |
| 🧩 | **Blob & MEGA streams** | Streams `blob:`, `data:` and MEGA service-worker responses directly from GeckoView into the Downloads folder. |
| 🧲 | **Torrent engine** | Magnet links and `.torrent` files through **libtorrent4j**, with download/upload limits, peer stats and dedicated torrent details. |
| 🎞️ | **HLS & DASH** | Native playlist parser, multi-worker segment fetching, AES-128 HLS decryption, TS/fMP4 remuxing and A/V merging. |

> Downloads are sorted into category subfolders under **`Download/Dab Browser/`** (`Videos`, `Audio`, `Documents`, `Images`, `Torrents`, `Others`) on your device.

---

### ▶️ YouTube Downloads

No `yt-dlp`, no external binary — just a native, multi-stage pipeline.

| Stage | What happens |
|---|---|
| 1️⃣ **Resolve** | InnerTube clients and `youtube_explode_dart` run in background isolates. A native Kotlin BotGuard **PoToken** is minted and cached. |
| 2️⃣ **Sign** | A dedicated **n-challenge solver** runs the player JS + EJS modules inside an isolated offscreen WebView with networking and JS bridges blocked. Only the `n` value is rewritten; every other signed query parameter is preserved. |
| 3️⃣ **Fetch** | YouTube video is sliced into **8 MiB bounded ranges**; audio uses **1 MiB** slices to sidestep googlevideo pacing and raise real-world throughput. |
| 4️⃣ **Heal** | Adaptive URLs expire quickly. Dab detects `LINK_EXPIRED`, fetches fresh signed URLs, and resumes up to **24 refreshes** automatically. |
| 5️⃣ **Mux** | Video and audio are downloaded separately, then merged on-device with **MediaExtractor + MediaMuxer** into a playable MP4 — no FFmpeg dependency. |

Supports H.264 video up to **1080p60** (where offered) with m4a audio, direct `googlevideo.com` starts, and fresh-link recovery even after an app restart.

---

### 🎬 Any-Site Media Grabber & Page Helpers

The bundled **Media Sniffer 2.11** extension watches real page traffic and powers several universal page enhancements:

- 📡 Captures direct video/audio files and **HLS / DASH** manifests across `<all_urls>`.
- 🧠 Filters out JSON, text, subtitles, images, scripts and other non-media noise.
- 🎚️ Expands HLS master playlists into individual quality variants.
- 🍪 Forwards the page's cookies and request headers so protected streams can download.
- 🔐 Decrypts **AES-128 HLS** segments and remuxes TS/fMP4 output to MP4.
- 🖼️ Isolates hover-preview trailers and thumbnail clips so they don't pollute the grabber list.
- 🕒 Uses a per-video stream cache to avoid repeated extraction work.
- 🟣 Shows a floating **“Finding streams…” / media count** pill on pages with playable media and sends selections straight into the download dossier.
- 🌙 **Universal Force Dark (`force_dark.js`)** — adapts light websites to dark mode with image/SVG/video protection (avoids double-inverting `<picture><img>`, already-dark sites, and Dark Reader), plus dropdown/menu contrast fixes.
- 📏 **Layout Guard (`layout_guard.js`)** — prevents horizontal overflow on mobile web pages.
- 🎵 **Background Play (`background_play.js`)** & **Fullscreen (`fullscreen.js`)** content scripts.

---

### 🧲 Torrent Client

- 🧲 Magnet links, `.torrent` files, and dedicated `TorrentHandlerActivity` handoff through **libtorrent4j 2.1.0-39**.
- ☑️ Selective file picking inside multi-file torrents via direct disk access and multi-file **FileProvider** sharing (`DownloadShareHelper`) once completed.
- 📥 Native download/upload speed limits, separate torrent confirmation toggle, pause, resume, cancel and file deletion.
- 🛑 Seeding stops automatically on completion, and the shared libtorrent session shuts down when the last torrent ends.
- 📊 Dedicated torrent details screen with individual file progress, info hash, trackers, peers, seeds, leechers, upload speed and transfer statistics.
- 🗂️ Integrates with the same download manager, task list, notifications and storage card.

---

### 🔐 Encrypted `.dabbackup` Backup & Restore

Keep your browser data safe across phone resets, reinstalls, or device switches with Dab's selective backup container.

- 📦 **Versioned binary format**: `DABBAK\x01` magic + uint32 header length + JSON manifest + gzipped JSON payload with **SHA-256** integrity checks and future-schema rejection.
- 🔒 **Optional AES-256-GCM password encryption**: `PBKDF2WithHmacSHA256` (120,000 iterations) with random salt & IV via native `BackupFileHelper.kt`.
- ☑️ **Selective 8 categories**:
  - Bookmarks & folders
  - Quick links
  - Settings (all 7 groups, including DNS)
  - Open tabs (normal tabs only)
  - Download history metadata (without actual downloaded files; strips `request_headers` and normalizes active tasks to `PAUSED`)
  - Extension list & preferences (with 1-tap reinstall hints for curated extensions)
  - Browsing history *(default OFF)*
  - Site permissions *(default OFF)*
- 🚫 **What stays excluded**: private tabs, cookies, logins, and downloaded files.
- 📲 **Easy import/export**: Android SAF create/open picker (25 MB cap), `FileProvider` share sheet, **Merge** or **Replace** restore modes, and a direct **Restore from backup** entry on **Welcome Step 1**.

---

### 🛡️ Privacy & Ad Blocking

| | Feature | Details |
|---|---|---|
| 🚫 | **uBlock Origin** | One-tap install during onboarding from the official AMO package. Enable, disable or remove it later in **Settings → Extensions**. |
| 🔧 | **Google Search Fixer** | Bundled extension that fixes the Google Search experience inside GeckoView. |
| 🧩 | **Extension marketplace** | Install and manage uBlock Origin, Privacy Badger, Dark Reader, and YouTube High Definition from a curated AMO list. |
| 🕶️ | **Private tabs** | Lifecycle privacy shield, instant teardown, close-all from notification without opening the app, no history, and no Autofill saves. |
| 🧹 | **Clear browsing data** | Erase history, cookies, DOM storage, network cache and image cache, with selectable time ranges. |
| 🌐 | **DNS-over-HTTPS** | Configurable DoH (`DownloadDns.kt` & `dns_settings.json`): tries system DNS first, then falls back to Cloudflare DoH and Google DoH with caching. |
| ☁️ | **Scoped Auto Backup** | Android Auto Backup is limited to bookmarks, quick links and preferences (including `dns_settings.json`). History, tab sessions, site permissions, the download database and the Gecko profile are excluded. |
| 🔒 | **No root required** | GeckoView WebExtensions run inside the browser runtime, not through a rooted WebView hack. |

---

### 🔄 Background In-App Updates

- Reads the **latest GitHub Release** and selects the ABI-matched APK for your channel (`stable` or `beta`).
- **Background downloads** with a dedicated foreground notification (`UPDATE_NOTIFICATION_ID = 1002`) — minimizing the app or closing the Update screen does not cancel the download, and reopening reattaches to live progress.
- Keeps an **"Update ready to install"** tap-to-open notification when complete.
- Reuses an already-downloaded matching cached APK and enforces a single-APK cache.
- **Immediate post-update cleanup**: `UpdateCleanupReceiver` (`ACTION_MY_PACKAGE_REPLACED`) deletes update `.apk` and `.part` files right after installation, even before reopening the app or going online, with an offline startup fallback in `MainActivity`.

---

### 🗂️ Library & Personalization

- ⭐ **Bookmark folders** with create, rename and delete, search, multi-select mode, select all/deselect all, bulk move and bulk delete.
- 🕘 **History** grouped into time sections, searchable, individually removable, clear-all and capped at **500** entries for fast startup.
- ⚡ **Quick links** on the home page with add and long-press remove.
- 🏠 **Homepage controls**: open on startup, open custom homepage on new tabs, custom URL, top-sites grid and bookmark section toggles.
- 🎨 **Appearance**: light, dark or follow-system theme (with theme-synced Android launch splash), Force Dark web toggle, toolbar position (Bottom/Top), and text-size preference with live preview.
- 🔍 **Search settings**: default engine, custom engine, search suggestions and safe-search preferences.

---

### 🎨 UI & Design System

Dab uses **Material 3** as its base and layers an **Expressive-inspired** design system on top: monochrome surfaces, custom shapes, bouncy spring motion, and a shared spacing/radius token scale.

| Screen | Highlights |
|---|---|
| 🚀 **Onboarding (6 steps)** | Welcome (with direct **Restore from backup**), Ad blocking, Search engine, Toolbar position (Bottom/Top), Theme choice (with full-screen **circular reveal** animation), and Finish setup summary — with top-left back button, Android system back navigation, and centered headers. |
| 🏠 **Home** | “Explore & Discover” hero, squircle quick-link grid, bookmark cards, private home variant. |
| 🧭 **Unified browser bar** | Top or bottom placement, URL bar, conditional `+` New Tab button, incognito toggle, tab-count chip with swipe-to-switch, and 3×2 quick-action overflow menu. |
| 📑 **Tabs** | Compact fixed-height segmented normal/private tab sheet with favicons, detective icon, newest-first order, close-all menu, and swipe/tap controls. |
| ⬇️ **Download manager** | Monochrome task cards, segmented chunk bar, filter chips, date grouping & sorting, storage headroom card, speed-dial FAB. |
| 🧾 **Download dossier** | Keyboard-safe start sheet with manifest strip, free-space meter, extension badge, collapsible referer/headers, Queue / Start actions. |
| 🍞 **Toast** | Inverse-theme download-started toast with a two-line filename clamp and pill “View” action. |
| ⚙️ **Settings** | Sectioned cards (two-pane on tablets) for browsing, appearance, extensions & data (including Backup & Restore), DNS, App Links, and about — with independently centered titles. |
| 🎛️ **Performance sheets** | Matching compact sheets for download parts, concurrency and speed limits. |
| 📚 **Library** | Bookmark folder cards and grouped history rows with search pills and multi-select chrome. |
| 🔐 **Page tools** | Find-in-page bar, page security sheet, long-press context sheet and media grabber sheet. |
| ✨ **Motion** | Tokenised spring physics, circular theme reveal, predictive-back transitions, animated FAB expansion and expressive sheet transitions. |
| 🖼️ **Icons** | Phosphor icon set throughout, plus type-specific file icons (YouTube, video, PDF, image, ZIP, RAR, archive, disc, music and torrent). |

**File-type icon language:** ▶️ YouTube · 🎬 Video · 🎵 Audio · 🖼️ Image · 📄 PDF · 📝 Document · 📦 ZIP · 🗜️ RAR · 🗄️ Archive · 💿 Disc image · 🧲 Torrent

---

## 🧱 Tech Stack

| | Layer | Technology | Role |
|---|---|---|---|
| 🎨 **UI framework** | Flutter 3.41 (stable channel) | Cross-platform app shell, rendering and widget system |
| 🎯 **Language** | Dart `^3.12.0` | Type-safe, null-safe application logic |
| 🦊 **Browser engine** | Mozilla **GeckoView 162** | Full mobile Firefox engine embedded via a single shared native platform view |
| ⚙️ **Native core** | Kotlin + JVM 17 | GeckoView session pool, download engine, torrenting, media pipelines, backups |
| 🧠 **State management** | `flutter_riverpod` | Reactive state and provider composition |
| 🧭 **Navigation** | `go_router` | Declarative routes, safe-area shell, and Android predictive back |
| 🌐 **HTTP client** | `dio` (Dart) + OkHttp 4.12 (native) | API calls plus native probing and download workers |
| ☁️ **DNS** | OkHttp DNS-over-HTTPS | Cloudflare/Google DoH with system fallback and caching |
| ⬇️ **Download engine** | Custom Kotlin segmentation | Bounded range workers, SQLite resume, speed throttling, queueing |
| 🧲 **Torrent** | `libtorrent4j` `2.1.0-39` | Magnet/BitTorrent downloads across ARM and ARM64 |
| 🎞️ **Media pipeline** | Android `MediaExtractor` + `MediaMuxer` | Hardware A/V merge and TS/fMP4 remux without FFmpeg |
| ▶️ **YouTube** | `youtube_explode_dart` + InnerTube + PoToken | Stream resolution, signature handling, adaptive downloads |
| 🧩 **Extensions** | GeckoView `WebExtensionController` | Bundled Media Sniffer 2.11 & Google Search Fixer, AMO installs |
| 🔐 **Crypto / Backup** | Java `javax.crypto` + `zlib` + SAF | AES-256-GCM `.dabbackup` container, PBKDF2, SHA-256 |
| 💾 **Persistence** | SQLite + JSON files | Download tasks/segments, bookmarks, history, settings, tabs |
| 📱 **Android platform** | Foreground Service, SwipeRefreshLayout, ProfileInstaller | Background downloads/updates/media, pull-to-refresh, ART AOT warmup |
| 🎛️ **Design** | Material 3 + Expressive-inspired tokens | Custom shapes, radii, spring motion and screen-level styling |
| ✨ **Icons** | `phosphoricons_flutter` | Consistent icon language across the entire app |
| 🗂️ **Storage** | `path_provider` | App documents, internal persistence and external backup files |
| 🧪 **Tooling** | `flutter_lints`, Gradle Kotlin DSL, R8 | Linting, native builds and release shrinking |

### 📦 Key Dependencies

```yaml
flutter_riverpod: ^2.6.1
go_router: ^14.8.1
dio: ^5.8.0+1
path_provider: ^2.1.5
phosphoricons_flutter: ^1.1.1
youtube_explode_dart: ^3.1.0
```

Native side:

```kotlin
geckoview:162.0.20261204170453
androidx.swiperefreshlayout:1.1.0
androidx.profileinstaller:1.4.1
okhttp:4.12.0
okhttp-dnsoverhttps:4.12.0
libtorrent4j:2.1.0-39
```

---

## 🏗️ Architecture

Dab combines a Flutter UI layer with a native Kotlin Android core. UI state lives in Riverpod; operations cross a small platform-channel bridge into native engines.

```mermaid
flowchart LR
  subgraph Flutter["Flutter / Dart"]
    UI["Material 3 UI · custom design tokens"]
    RV["Riverpod state"]
    GR["GoRouter"]
    DS["DownloadService"]
    BS["BackupService"]
    YT["YouTube + n-challenge resolver"]
    MS["MediaSnifferService"]
  end

  subgraph Bridge["Platform Channels"]
    MC["MethodChannel · com.dab/downloader"]
    EC["EventChannel · downloads/updates"]
  end

  subgraph Native["Android / Kotlin"]
    GV["Single shared GeckoView 162"]
    SM["GeckoSessionManager + hibernation"]
    WE["WebExtension bridge"]
    DE["Segmented DownloadEngine"]
    PL["HLS / DASH PlaylistDownloadHelper"]
    MX["MediaExtractor + MediaMuxer"]
    TR["libtorrent4j TorrentEngine"]
    BK["BackupFileHelper (AES-256-GCM)"]
    DB[("SQLite downloads.db")]
    FS["Foreground DownloadService"]
  end

  UI --> RV
  UI --> GR
  DS --> MC
  BS --> MC
  YT --> MC
  UI --> MC
  GV --> SM
  GV --> WE
  WE --> MS
  MS --> UI
  MC --> DE
  MC --> PL
  MC --> TR
  MC --> BK
  DE --> DB
  DE --> FS
  DE --> MX
  PL --> MX
  DE --> EC
  EC --> DS
```

### Download Pipeline

```mermaid
flowchart TD
    A["URL · clipboard · link · media grabber"] --> B{"Probe<br/>size · MIME · ranges"}
    B -->|Ranges supported| C["Split into 1–16 bounded segments"]
    B -->|No ranges| D["Single sequential stream"]
    C --> E["Parallel HTTP workers"]
    D --> E
    E --> F[".part files + SQLite checkpoints"]
    F --> G{"Media type?"}
    G -->|HLS / DASH| H["Playlist engine<br/>AES-128 + remux"]
    G -->|YouTube| I["Video track + audio track"]
    I --> J["MediaMuxer A/V merge"]
    H --> K["Final file"]
    J --> K
    K --> L["Download/Dab Browser"]
```

---

## ⚡ Performance Notes

- 🧩 **Single shared `GeckoView`** — replaced per-tab platform views with one `GeckoBrowserHostView` and lightweight native `GeckoTabSession`s.
- 🧠 **RAM-based tab budget & hibernation** — automatically adjusts live background tabs (`1 / 2 / 4 / 6`) by device RAM, handles `onTrimMemory`, hibernates idle active tabs in deep background, and disables Fission / out-of-process extensions on `< 4 GB` or low-RAM devices.
- 🚀 **Faster cold start** — Android **App Zygote preload** (`ZygotePreload`), **ART Baseline Profile Installer**, deferred `GeckoRuntime` initialization past the first frame, and deferred onboarding warm-up so welcome animations stay smooth.
- 🧵 **Background isolates** — YouTube manifest parsing and JSON encoding run off the UI isolate.
- 💾 **Debounced persistence** — history writes are batched; history is capped at 500 entries with O(1) URL lookup.
- 🖼️ **Image-cache cap** — Flutter's image cache is limited to 10 MB.
- 🗃️ **Native SQLite snapshots** — download segments are checkpointed periodically so resume survives process death.
- 📡 **Active-tab-only chrome sync** — keyboard, rotation and theme updates only message the active tab instead of waking background sessions.
- 🔋 **Foreground-service downloads** — wake locks are scoped to active transfers and released when the queue is idle.
- 📦 **Release trimming** — R8 minification and resource shrinking are enabled for release builds.

---

## 📂 Project Structure

```text
Dab-Browser/
├── android/
│   └── app/src/main/
│       ├── assets/extensions/
│       │   ├── google_search_fixer/        # Bundled Google Search Fixer
│       │   └── media_sniffer/              # Media Sniffer 2.11 + force_dark, layout_guard,
│       │                                   # fullscreen & background_play scripts
│       └── kotlin/com/dab/browser/
│           ├── MainActivity.kt             # Flutter bridge, channels & intent routing
│           ├── AppThemeSurfaces.kt         # Theme-synced launch splash & night mode
│           ├── AppUpdateInstaller.kt       # SHA-256 verification, APK installer & cleanup
│           ├── UpdateCleanupReceiver.kt    # Immediate MY_PACKAGE_REPLACED APK cleanup
│           ├── BackupFileHelper.kt         # Encrypted .dabbackup SAF I/O & AES-256-GCM
│           ├── GeckoRuntimeProvider.kt     # Shared GeckoRuntime + RAM-based tuning
│           ├── GeckoPlatformView.kt        # Single shared GeckoView + dynamic toolbar
│           ├── GeckoSessionManager.kt      # Tab pool, LRU budget & hibernation
│           ├── GeckoTabSession.kt          # Lightweight session wrapper + state capture
│           ├── GeckoTabSessionDelegates.kt # GeckoView session delegates
│           ├── RefreshAwareGeckoView.kt    # Scroll-container-aware pull-to-refresh view
│           ├── BrowserMediaCoordinator.kt  # Background MediaSession & tab-title fallback
│           ├── BrowserMediaService.kt      # Media playback foreground service
│           ├── PrivateTabsActionReceiver.kt# Notification close-all-private receiver
│           ├── ExtensionManager.kt         # WebExtension install/update/force-dark bridge
│           ├── ExternalAppLinkHandler.kt   # Non-browser App Link handoff
│           ├── DownloadEngine.kt           # Segmented HTTP download engine
│           ├── DownloadService.kt          # Foreground service (downloads + app updates)
│           ├── DownloadDatabase.kt         # SQLite tasks/segments (schema v8)
│           ├── DownloadDns.kt              # Configurable DoH + system DNS fallback
│           ├── DownloadHttpHelper.kt       # Probing, range validation, speed throttling
│           ├── DownloadShareHelper.kt      # FileProvider single/multi-file sharing
│           ├── PlaylistParser.kt           # HLS / DASH manifest parsing
│           ├── PlaylistDownloadHelper.kt   # Segment workers + AES-128 HLS
│           ├── MediaMuxerHelper.kt         # Hardware A/V mux and remux
│           ├── TorrentEngine.kt            # libtorrent4j magnet/torrent engine
│           ├── TorrentHandlerActivity.kt   # Dedicated magnet/.torrent entry activity
│           ├── TorrentMetadataHelper.kt    # Torrent/magnet file list inspection
│           ├── TorrentSessionManager.kt    # Shared libtorrent session lifecycle
│           ├── NChallengeSolver.kt         # Isolated YouTube n-challenge WebView
│           ├── PoTokenProvider.kt          # Native BotGuard PoToken minting
│           └── WebResponseDownloader.kt    # blob:/data:/MEGA stream downloads
│
├── lib/
│   ├── app.dart                            # MaterialApp.router + theming
│   ├── main.dart                           # ProviderScope + post-first-frame hydration
│   ├── config/                             # Dio client, app config, GoRouter + safe-area shell
│   ├── features/
│   │   ├── browser/                        # Unified bar, shared Gecko host, tabs sheet,
│   │   │                                   # omnibox, bookmarks, history, media sniffer, YouTube
│   │   ├── downloads/                      # Manager, dossier, task cards, category folders,
│   │   │                                   # torrent file picker, share modal, details, sheets
│   │   ├── onboarding/                     # Six-step first-run flow + restore entry
│   │   └── settings/                       # Theme, toolbar, homepage, search, extensions, DNS,
│   │                                       # backup/restore, clear-data, two-pane & updater
│   ├── theme/                              # AppTheme, shapes and design tokens
│   └── shared/                             # Shared models, utilities and widgets
│
├── assets/images/                          # App icons & splash mark
├── ScreenShots/                            # Categorized app screenshots used in README
├── test/                                   # Widget and unit tests
├── UI mockup/                              # Figma source + app icon exports
├── analysis_options.yaml
└── pubspec.yaml
```

---

## 🚀 Getting Started

### 1. Prerequisites

| Requirement | Version |
|---|---|
| 🐦 **Flutter** | 3.41+ (Dart 3.12+) |
| 🤖 **Android SDK** | Android 7.0 (API 24) or newer |
| ☕ **JDK** | 17+ |
| 🔌 **Device / emulator** | Android device or emulator with hardware acceleration |

### 2. Clone the repository

```bash
git clone https://github.com/Ajayk2049/Dab-Browser.git
cd Dab-Browser
```

### 3. Install dependencies

```bash
flutter pub get
```

### 4. Run

The project has two Android flavors:

```bash
flutter run --flavor stable
# or
flutter run --flavor beta
```

| Flavor | Application ID | App label | Notes |
|---|---|---|---|
| `stable` | `com.dab.browser` | Dab Browser | Release app |
| `beta` | `com.dab.browser.beta` | Dab Browser Beta | Installs alongside stable |

### 5. Build a release APK

```bash
# Stable
flutter build apk --release --flavor stable --split-per-abi

# Beta
flutter build apk --release --flavor beta --split-per-abi
```

Flutter’s copy of the APKs is written under `build/app/outputs/flutter-apk/`:

- `app-<abi>-stable-release.apk`
- `app-<abi>-beta-release.apk`

The Gradle outputs use the release-asset naming expected by the updater:

- Stable: `build/app/outputs/apk/stable/release/Dab_Browser_release_<abi>.apk`
- Beta: `build/app/outputs/apk/beta/release/Dab_Browser_Beta_release_<abi>.apk`

> **Signing note:** add `android/key.properties` (see `android/key.properties.example`) or set the `DAB_KEYSTORE_*` environment variables before building. Both flavors should use the same signing key so future updates install in place.

### 6. Publish an update manually

There is no CI release worker: builds are signed and uploaded by hand, and the in-app updater reads the **latest GitHub Release**.

1. Bump `version:` in `pubspec.yaml` (for example `2.5.1+15`). The number before `+` must match the release tag.
2. Build both flavors with `--split-per-abi` when publishing both channels.
3. Create a GitHub Release with a tag such as `v2.5.1`.
4. Upload stable APKs named `Dab_Browser_release_<abi>.apk`.
5. To publish a beta update in the same release, also upload beta APKs named
   `Dab_Browser_Beta_release_<abi>.apk`.
6. Publish the release. **Settings → About → Dab Browser / Dab Browser Beta** will offer the ABI-matched APK for that channel.

> The updater compares the release tag against the installed version, prefers the APK matching the device ABI, and keeps stable/beta assets separate by requiring `Beta` in the filename for the beta channel. The native installer also rejects an APK whose package name does not match the running app. Keep the tag and `pubspec.yaml` version in sync so the update is offered exactly once.

### 7. Verify the project

```bash
flutter analyze
flutter test
```

Native compile check:

```bash
# macOS / Linux
./android/gradlew -p android :app:compileStableDebugKotlin :app:compileBetaDebugKotlin

# Windows
.\android\gradlew.bat -p android :app:compileStableDebugKotlin :app:compileBetaDebugKotlin
```

---

## 🔐 Android Permissions

| Permission | Why Dab needs it |
|---|---|
| 🌐 `INTERNET` | Browser rendering and all downloads |
| 🔓 `WAKE_LOCK` | Keep active downloads running while the screen sleeps |
| 🛰️ `FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_DATA_SYNC` | Long-running download, update and media foreground services |
| 🔔 `POST_NOTIFICATIONS` | Download, app-update, media and private-tab notifications |
| 📁 `READ_EXTERNAL_STORAGE` / `WRITE_EXTERNAL_STORAGE` | Saving files to the public **Download/Dab Browser** folder on older Android versions |

---

## ⚠️ Known Limitations

- 📱 **Android only** — GeckoView is an Android browser engine.
- 🔒 **DRM-protected streams are not supported** — Widevine/PlayReady HLS and DASH content cannot be decrypted by the playlist engine.
- 🎯 **Range support varies** — some servers reject multi-part range requests; Dab automatically falls back to a single sequential stream.
- ▶️ **YouTube extraction is best-effort** — Google occasionally changes InnerTube clients, signatures or player JavaScript. The app includes PoToken, n-challenge solving and link refresh, but future changes may require updates.
- 🛡️ **Ad blocking is opt-in** — enable uBlock Origin during onboarding or from **Settings → Extensions**.
- 🧩 **Extension compatibility** — not every Firefox add-on is compatible with GeckoView's embedded WebExtension runtime.

---

## 🤝 Contributing

Contributions, bug reports and feature ideas are welcome.

1. Fork the repository and create a feature branch.
2. Follow the established design system: token-based spacing, Phosphor icons, Material 3 surfaces and Expressive-inspired shapes and spring motion.
3. Run `flutter analyze` and `flutter test` before opening a pull request.
4. Keep native engine changes covered by a compile check.
5. Open a PR with a clear description of the behavior change.

If you're reporting a download or site issue, include the URL type, Android version, and whether range requests were supported — it makes native debugging much faster.

---

## 🙌 Credits

- 🦊 [Mozilla GeckoView](https://mozilla.github.io/geckoview/) — the browser engine.
- 💙 [Flutter](https://flutter.dev) and [Dart](https://dart.dev) — the app framework and language.
- 🧠 [Riverpod](https://riverpod.dev) — state management.
- 🧲 [libtorrent4j](https://github.com/arvidn/libtorrent) — BitTorrent engine.
- ▶️ [youtube_explode_dart](https://pub.dev/packages/youtube_explode_dart) — YouTube manifest parsing.
- 🛡️ [uBlock Origin](https://github.com/gorhill/uBlock) and the AMO extension authors.
- ✨ [Phosphor Icons](https://phosphoricons.com) — the icon system.
- 👨‍💻 Built and maintained by [Ajay](https://github.com/Ajayk2049).

---

## 📜 License

Released under the [MIT License](https://opensource.org/license/mit).

Project branding and proprietary GeckoView integration components remain the property of their respective owners.
