# WebMedia Sniffer - Product Requirements Document

**Version:** 1.1
**Last Updated:** 2026-04-01

## 1. Project Overview

**Project Name:** WebMedia Sniffer

**Project Type:** Desktop Application (Windows)

**Core Feature Summary:** A Windows desktop application that sniffs multimedia download links (MP3, video) from web pages and provides multi-threaded downloading with full download management (resume, pause, delete).

**Target Users:** Users who need to download multimedia content (ASMR, music, videos) from various web pages.

---

## 2. Technical Stack

| Component | Technology | Rationale |
|-----------|------------|-----------|
| GUI Framework | PyQt6 | Mature, supports threading well, professional UI |
| HTTP Client | httpx (sniffing only) | Lightweight client for page fetching |
| HTML Parsing | BeautifulSoup4 + lxml | Robust web page parsing |
| JS Rendering | Playwright (Chromium) | Handles JavaScript-rendered pages |
| Media Detection | Chrome Extension + Python Parser | Dual approach for reliable sniffing |
| Download Engine | **aria2c** (subprocess / RPC) | Battle-tested, built-in multi-threading, segmented download, HLS support, pause/resume via RPC |
| aria2 RPC Client | `aria2p` (Python library) | Pythonic wrapper around aria2 JSON-RPC API |
| Local Storage | SQLite | Lightweight, persistent download history |

**Architecture Pattern:** MVC with Service Layer

---

## 3. UI/UX Specification

### 3.1 Window Structure

**Main Window (1200x800 default)**
```
┌─────────────────────────────────────────────────────────────┐
│  [Logo] WebMedia Sniffer            [─] [□] [×]            │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────┐    │
│  │  URL Input Bar                        [Sniff] [Clear]│    │
│  └─────────────────────────────────────────────────────┘    │
├─────────────────────────────────────────────────────────────┤
│  ┌───────────────┐  ┌───────────────────────────────────┐   │
│  │               │  │                                   │   │
│  │   Folder      │  │   Sniffed Media List              │   │
│  │   Tree        │  │   ☑ media1.mp3  [▶] [💾]          │   │
│  │   Panel       │  │   ☑ media2.mp4  [▶] [💾]          │   │
│  │               │  │   ☑ audio.mp3   [▶] [💾]          │   │
│  │               │  │                                   │   │
│  └───────────────┘  └───────────────────────────────────┘   │
├─────────────────────────────────────────────────────────────┤
│  [Select All] [Download Selected] [Download All]            │
├─────────────────────────────────────────────────────────────┤
│  Download Manager Tab │ Settings Tab                        │
│  ┌─────────────────────────────────────────────────────┐    │
│  │  📁 Downloads                                      │    │
│  │  ├─ media1.mp3    [██████░░░░] 65%  [⏸][✕]        │    │
│  │  ├─ media2.mp4    [██████████] 100% [⏸][✕]        │    │
│  │  └─ audio.mp3     [████░░░░░░] 40%  [▶][✕]        │    │
│  │                                                 STATS │    │
│  │  Speed: 2.5 MB/s | Total: 3/5 | Failed: 0           │    │
│  └─────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 Visual Design

**Color Palette**
| Role | Color | Hex Code |
|------|-------|----------|
| Primary | Deep Purple | #6C5CE7 |
| Primary Hover | Lighter Purple | #A29BFE |
| Secondary | Dark Gray | #2D3436 |
| Accent | Teal | #00CEC9 |
| Success | Green | #00B894 |
| Warning | Orange | #FDCB6E |
| Error | Red | #E17055 |
| Background | Dark | #1E1E2E |
| Surface | Darker Surface | #181825 |
| Text Primary | White | #CDD6F4 |
| Text Secondary | Gray | #A6ADC8 |
| Border | Subtle | #313244 |

**Typography**
- Font Family: Segoe UI (system), fallback: Arial
- Headings: 16px bold
- Body: 14px regular
- Small/Labels: 12px regular

**Spacing System**
- Base unit: 8px
- Margins: 16px (2 units)
- Padding: 8px / 12px / 16px
- Component gap: 12px

**Visual Effects**
- Border radius: 8px (cards), 4px (buttons/inputs)
- Box shadow: 0 4px 12px rgba(0,0,0,0.3) for elevated elements
- Transitions: 200ms ease for hover states

### 3.3 Components

**URL Input Bar**
- Full-width input with placeholder text
- Sniff button (Primary color, right-aligned)
- States: default, focused (purple border), error (red border)

**Media List Item**
- Checkbox for selection
- File icon based on type (🎵 audio, 🎬 video)
- Filename with full URL on hover tooltip
- File size display
- Quick download button (▶)
- Save to folder button (💾)

**Download Progress Item**
- File name and icon
- Progress bar (gradient fill)
- Percentage and speed text
- Pause/Resume toggle button
- Cancel/Delete button
- Status indicator (downloading, paused, completed, failed)

**Folder Tree Panel**
- Collapsible folder structure
- Folder icons with count badge
- Click to filter media list

---

## 4. Functional Specification

### 4.1 Core Features

#### F1: Web Page Sniffing
- **F1.1** Parse URL input and fetch web page content
- **F1.2** Extract multimedia links from HTML:
  - Direct `<a href>` links to .mp3, .mp4, .wav, .flac, .ogg, .m4a, .avi, .mkv, .webm
  - `<source>` tags with media URLs
  - `<video>` and `<audio>` tag src attributes
  - JavaScript-rendered media (via optional JS evaluation)
- **F1.3** Display found media in scrollable list with metadata
- **F1.4** Allow user to select/deselect individual items or all

#### F1.5: JavaScript-Rendered Page Support
- **F1.5.1** Use Playwright (Chromium headless) as the default fetch backend; fall back to plain `httpx` for static pages
- **F1.5.2** Wait for network idle before parsing so lazy-loaded media URLs are captured
- **F1.5.3** Support M3U8/HLS playlist detection: parse `.m3u8` index files and expose the highest-quality stream URL as a single downloadable item
- **F1.5.4** Respect configurable request delay (0–5 s) between page loads to avoid rate-limiting
- **F1.5.5** Send a realistic browser User-Agent and accept cookies/session storage from Playwright to bypass basic anti-bot checks

#### F2: Chrome Extension Sniffing (Alternative)
- **F2.1** Chrome extension intercepts network requests
- **F2.2** Filter for media file types
- **F2.3** Send detected URLs to desktop app via localhost API
- **F2.4** Extension provides one-click "Send to Sniffer" button

#### F3: aria2-Backed Download Engine
- **F3.1** Spawn `aria2c` as a background process on app startup with JSON-RPC enabled (`--enable-rpc`)
- **F3.2** Submit download jobs via `aria2p` RPC calls (`aria2p.add_uris()`); aria2 handles segmented multi-connection download internally (default: 16 connections per file)
- **F3.3** Support configurable max concurrent downloads (maps to aria2 `--max-concurrent-downloads`, default: 3)
- **F3.4** aria2 handles chunked transfer, byte-range requests, and progress natively; Python polls `aria2p.get_downloads()` for UI updates
- **F3.5** Automatic retry on failure delegated to aria2 (`--max-tries=3`, `--retry-wait=5`)
- **F3.6** Download to user-selected folder; pass `--dir` and `--out` per job via RPC
- **F3.7** HLS/M3U8 URLs passed directly to aria2 which resolves and downloads all segments automatically

#### F4: Download Management
- **F4.1** Display all downloads in real-time progress list (poll aria2 RPC every 500 ms)
- **F4.2** Pause: Call `aria2p.pause(gid)` → aria2 suspends and writes `.aria2` control file
- **F4.3** Resume: Call `aria2p.resume(gid)` → aria2 continues from saved byte offsets in control file
- **F4.4** Cancel: Call `aria2p.remove(gid)` → optionally delete partial file and `.aria2` control file
- **F4.5** Delete completed: Remove from aria2 result list and optionally delete output file
- **F4.6** On app restart, re-attach to running aria2 process or reload `.aria2` control files to restore queue state

#### F5: Filename & Path Handling
- **F5.0** Sanitize filenames: strip Windows-illegal characters (`\/:*?"<>|`) and truncate to 255 chars before saving
- **F5.0.1** Decode percent-encoded URL segments to produce human-readable filenames (e.g. `%E6%AD%A5` → `步`)

#### F5: Folder Organization
- **F5.1** User can create/select download root folder
- **F5.2** Auto-create subfolders by domain or custom pattern
- **F5.3** Duplicate filename handling (append number)

### 4.2 User Interactions and Flows

**Flow 1: Sniff and Download**
1. User enters URL in input bar
2. Clicks "Sniff" button
3. App fetches page, parses media links
4. Results appear in media list
5. User selects files via checkboxes
6. Clicks "Download Selected" or "Download All"
7. Downloads start and appear in Download Manager

**Flow 2: Manage Downloads**
1. User views Download Manager tab
2. Clicks pause on active download → status changes to "Paused"
3. Clicks resume → download continues
4. Clicks cancel → partial file deleted
5. Completed items show "Open File" and "Open Folder" buttons

**Flow 3: Chrome Extension Sniffing**
1. User installs Chrome extension
2. Browses to target webpage
3. Extension icon shows badge with media count
4. User clicks extension popup "Send to Sniffer"
5. Desktop app receives URLs and populates media list

### 4.3 Data Flow & Key Modules

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   SnifferEngine │────▶│   MediaStore    │────▶│    MediaList    │
│   (BeautifulSoup│     │   (Observable)  │     │    (UI)         │
└─────────────────┘     └─────────────────┘     └─────────────────┘
        │                       │
        │                       ▼
        │               ┌─────────────────┐
        │               │  DownloadManager│
        │               │  (Async Tasks)  │
        │               └─────────────────┘
        │                       │
        ▼                       ▼
┌─────────────────┐     ┌─────────────────┐
│  ChromeExtAPI   │     │  FileSystem     │
│  (Flask Local)  │     │  (aiofiles)     │
└─────────────────┘     └─────────────────┘
```

**Key Classes**

| Class | Responsibility | Public API |
|-------|----------------|------------|
| `SnifferEngine` | Fetch and parse web pages (Playwright + BS4) | `sniff(url) -> List[MediaFile]` |
| `MediaFile` | Data model for media items | `url, filename, size, type` |
| `Aria2Manager` | Spawn aria2c process, manage RPC connection via `aria2p` | `start()`, `stop()`, `add(url, path) -> gid`, `pause(gid)`, `resume(gid)`, `remove(gid)`, `get_status(gid)` |
| `DownloadMonitor` | Poll aria2 RPC and emit progress signals to UI (QThread) | `start_polling()`, `stop_polling()` |
| `ChromeExtServer` | Local API for extension communication | `POST /media-received` |

### 4.4 Edge Cases

| Scenario | Handling |
|----------|----------|
| URL returns 404/500 | Show error toast, allow retry |
| No media found on page | Show "No media detected" message with suggestions |
| Download path not writable | Prompt user to select new folder |
| Network disconnects mid-download | aria2 auto-retries per `--max-tries`; UI shows reconnecting state |
| aria2c binary missing | App checks for `aria2c` on startup; prompts user to install if absent (link to aria2 releases page) |
| aria2 RPC port conflict | Detect port-in-use on startup, allow user to configure alternate RPC port |
| File already exists | Append (1), (2) etc. to filename |
| Extremely large file (>1GB) | Show warning, allow user to confirm |
| Invalid URL format | Validate input, show inline error |
| Download speed very slow | Show warning after 60s no progress |

---

## 5. Settings

| Setting | Type | Default | Description |
|---------|------|---------|-------------|
| Download folder | Path | User's Downloads | Root download directory |
| Concurrent downloads | Int | 3 | Maps to aria2 `--max-concurrent-downloads` |
| Connections per file | Int | 16 | Maps to aria2 `--split` and `--max-connection-per-server` |
| aria2 RPC port | Int | 6800 | Port for aria2 JSON-RPC interface |
| aria2 RPC secret | String | (auto-generated) | Token for aria2 RPC authentication |
| Auto retry | Bool | True | Retry failed downloads |
| Max retries | Int | 3 | Retry attempts before giving up |
| Subfolder pattern | String | `{domain}` | Create subfolder by domain |
| Min file size filter | Int | 1024 | Ignore files smaller than (bytes) |
| Speed limit | Int | 0 (unlimited) | Max download speed in KB/s per task |
| Request delay | Float | 0.5 | Seconds between sniff page requests |
| Use headless browser | Bool | True | Use Playwright for JS-rendered pages |
| HTTP proxy | String | (empty) | Optional proxy URL e.g. `http://127.0.0.1:7890` |
| OS notifications | Bool | True | Show Windows toast when batch completes |
| User-Agent | String | Chrome latest | Spoof UA string sent during sniffing |

---

## 6. Acceptance Criteria

### 6.1 Success Conditions

| ID | Criteria | Verification |
|----|----------|---------------|
| AC1 | User can enter URL and find media within 10 seconds | Manual test with example URL |
| AC2 | At least 5 different media types detected (.mp3, .mp4, .wav, etc.) | Test with multi-format page |
| AC3 | aria2 multi-connection download is faster than single-connection for large files | Compare `--split=1` vs `--split=16` baseline |
| AC4 | Pause/Resume works correctly without data loss | Pause at 50%, resume, verify 100% |
| AC5 | UI remains responsive during active downloads | No freezing or lag |
| AC6 | Chrome extension successfully communicates with app | Install and test extension |
| AC7 | M3U8 playlist URL is detected and downloadable as a single merged file | Test with HLS stream page |
| AC8 | Filenames with Chinese/Unicode characters are saved correctly on Windows | Verify with example URL filenames |
| AC9 | Speed limit setting caps per-task throughput within ±10% | Measure with throttled download |

### 6.2 Visual Checkpoints

1. **Startup**: Dark-themed window appears within 3 seconds
2. **Sniff Complete**: Media list populates with styled items
3. **Download Active**: Progress bar animates smoothly
4. **Completed State**: Green checkmark, actions visible
5. **Error State**: Red highlight, clear error message

---

## 7. File Structure

```
webmedia-sniffer/
├── PRD.md
├── requirements.txt
├── main.py                    # Application entry point
├── ui/
│   ├── __init__.py
│   ├── main_window.py         # Main window layout
│   ├── widgets/
│   │   ├── url_input.py
│   │   ├── media_list.py
│   │   ├── media_list_item.py
│   │   ├── download_item.py
│   │   └── folder_tree.py
│   └── styles/
│       └── theme.py           # Color and style constants
├── core/
│   ├── __init__.py
│   ├── sniffer.py             # Web page parsing engine (BS4 + Playwright)
│   ├── hls_parser.py          # M3U8/HLS playlist resolver (feeds URL to aria2)
│   ├── media_file.py          # MediaFile data class
│   ├── aria2_manager.py       # Spawn aria2c, manage RPC lifecycle via aria2p
│   ├── download_monitor.py    # QThread polling aria2 RPC → emits progress signals
│   ├── chrome_ext_api.py      # Local Flask API for extension
│   └── notifier.py            # Windows toast notification helper
├── bin/
│   └── aria2c.exe             # Bundled aria2c binary (Windows x64)
├── chrome-extension/
│   ├── manifest.json
│   ├── background.js
│   ├── popup.html
│   └── popup.js
└── assets/
    └── icon.ico
```

---

## 8. Non-Functional Requirements

| Requirement | Target |
|-------------|--------|
| Startup time | < 3 seconds |
| Memory usage | < 200MB idle |
| CPU usage (idle) | < 2% |
| Max concurrent downloads | Configurable 1-10 |
| Supported Windows versions | Windows 10, Windows 11 |

---

## 9. Implementation Notes & Resolved Issues (v1.01)

### 9.1 Architecture Decisions

| Decision | Rationale |
|----------|-----------|
| Defer aria2, Flask, Playwright startup via `QTimer.singleShot(500, ...)` | Starting subprocesses in `__init__` blocks the Qt main thread before the window appears |
| AList V3 sites: use Playwright cookies + `/api/fs/list` API, not HTML scraping | AList is a SPA; file list is never in static HTML. Direct API calls return 403 without browser session cookies |
| Pass `--check-certificate=false` and per-download `Referer` header to aria2c | Windows aria2 SSL handshake fails on some CDNs; signed URLs require Referer to be valid |
| Single `asyncio.run()` at the QThread boundary | Nested `asyncio.run()` calls deadlock. All async work must be consolidated into one top-level coroutine |
| `QDoubleSpinBox` for float settings (e.g. `request_delay`) | `QSpinBox` silently truncates `0.5` to `0` on load |
| Use `request_delay` directly in `asyncio.sleep()` — no minimum floor | A hard `max(request_delay, 2.0)` floor forced unnecessary 2-second waits even on fast pages |

### 9.2 Target Site Pattern — AList V3 (e.g. asmrgay.com)

- Page URL: `https://www.asmrgay.com/asmr/<path>`
- Download URL: `https://www.asmrgay.com/d/<path>/<filename>?sign=<token>`
- Sniffer flow: Playwright headless → grab session cookies → call `/api/fs/list` with cookies → extract signed URLs from response
- Confirmed working: `test_sniff.py` successfully sniffs 153 files from example URL

### 9.3 UI Responsiveness Fix (Main Thread Freeze — v1.01)

**Problem:** The main PyQt6 window froze completely under load (SSD I/O >70%). Root causes:

1. **Redundant SQLite writes**: `_on_progress` (called every 500 ms for every active download) was calling `db.update_download_status()` unconditionally — writing to disk on every poll tick regardless of whether the status had actually changed.
2. **Blocking filesystem scan on main thread**: `folder_tree.refresh()` performs a recursive `os.scandir()` walk and was called directly inside `_on_dl_complete`, meaning every completed download triggered an immediate blocking scan on the Qt main thread.

**Fixes applied in `ui/main_window.py`:**

- **Status change cache**: Added `self._last_statuses: dict = {}` (gid → last known status string). `_on_progress` now only calls `db.update_download_status()` when a download's status has actually changed — eliminating the per-tick write storm.
- **Debounced folder refresh**: Added `self._folder_refresh_timer` (QTimer, single-shot, 3000 ms). `_on_dl_complete` now calls `self._folder_refresh_timer.start()` instead of `folder_tree.refresh()` directly. Multiple completions in a burst coalesce into a single refresh 3 seconds after the last one.

**Result:** Main thread write load reduced from continuous (every 500 ms × N downloads) to event-driven (only on actual status transitions). Folder scan moved off the hot path entirely.

### 9.4 UX Improvements (v1.01)

| Feature | Location | Description |
|---------|----------|-------------|
| Cancel Sniff button | `ui/widgets/url_input.py` | `cancel_requested` signal + `btn_cancel` shown when busy; `_on_sniff_cancel()` calls `worker.terminate()` |
| Configurable poll interval | `core/download_monitor.py` + Settings | `DownloadMonitor` accepts `poll_interval_ms`; exposed in Settings UI (200–5000 ms) |
| Start All / Pause All | `ui/widgets/download_manager.py` | `start_all_requested` / `pause_all_requested` signals; `MainWindow` handles via `_aria2.get_all()` iteration |
| Settings: poll interval | `ui/widgets/settings_widget.py` | `spin_poll` (QSpinBox, 200–5000 ms) under Performance group |
| Settings: request delay | `ui/widgets/settings_widget.py` | Changed `QSpinBox` → `QDoubleSpinBox` (0.0–10.0, step 0.5) to preserve float precision |

### 9.5 Pending Items

| Item | Status |
|------|--------|
| `bin/aria2c.exe` | Must be placed manually — download from https://github.com/aria2/aria2/releases |
| `playwright install chromium` | Must be run once after pip install |
| Chrome extension (BUG 2) | Untested — may need `http://127.0.0.1:9527` instead of `localhost` in `background.js` |
