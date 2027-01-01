# UsageMeter

**한국어** → [README.md](README.md)

A macOS menu-bar overlay widget that shows your remaining **Claude · Gemini · Antigravity · Codex (ChatGPT plan) · Grok · Muse · Kimi** usage as thin colored bands along the screen edges.
As you use up your quota, the band gets shorter — so you can tell how much is left at a glance, without opening anything.

> **v3.0.0 is a major update.** It adds a box that rises from the screen edge, new settings and analytics windows, and Mac widgets. Updating from 2.x keeps your settings, logins, history and edge lines.

> 🦀 **Rewritten in Rust as of v2.0.0.** Features and screens match 1.5.0, and idle memory dropped from about 100 MB to 13-36 MB. Updating from 1.5.0 keeps your settings, logins and history.

## ⬇️ Download (macOS)

**🍺 Homebrew (recommended)**

```sh
brew install --cask wwhalefe/tap/usagemeter
```

Update:

```sh
brew update && brew upgrade --cask usagemeter
```

This quits the running app, replaces it with the new version and starts it again (settings and logins are kept). Run `brew update` as well so a new version shows up right away — Homebrew refreshes taps on its own only once a day.
Remove: `brew uninstall --cask usagemeter` (app only). To also delete settings, history, sign-ins and the launch-at-login item, use `brew uninstall --zap --cask usagemeter`.
The tap ([WWhaleFe/homebrew-tap](https://github.com/WWhaleFe/homebrew-tap)) checks for new releases every 30 minutes and follows them automatically.

> 💡 If you already installed from the zip and get an `already an App` error, overwrite it with `brew install --cask --force wwhalefe/tap/usagemeter` (settings and logins are kept).

> 💡 If an install or upgrade stops with `Error: Refusing to load cask wwhalefe/tap/usagemeter from untrusted tap wwhalefe/tap.`, recent Homebrew wants you to trust non-official taps once. Run this one time and it won't ask again (to allow only UsageMeter, use `brew trust --cask wwhalefe/tap/usagemeter`):
> ```sh
> brew trust wwhalefe/tap
> brew update && brew upgrade --cask usagemeter
> ```

> 🗑 If you installed from the zip, quit UsageMeter from its menu bar icon and move `UsageMeter.app` from Applications to the Trash. To also remove settings and history, delete `~/Library/Application Support/UsageMeter`, plus the items starting with `com.usagemeter.app` or `UsageMeter` in `~/Library/WebKit`, `~/Library/HTTPStorages` and `~/Library/Caches` (sign-ins and caches). If you turned on "Launch at login", also delete `~/Library/LaunchAgents/UsageMeter.plist`.

**Direct download**

**[Get the latest release](https://github.com/WWhaleFe/usagemeter/releases/latest)** — download `UsageMeter-vX.X.X.zip` → unzip → drag the app into **Applications**.
Universal binary (Apple Silicon + Intel), macOS 14+.

> ⚠️ The app is not notarized yet, so when installed from the zip the first launch requires **right-click → Open** (not needed with Homebrew). If it still won't open, go to System Settings → Privacy & Security and click "Open Anyway".

> 🪟 **The Windows version** lives in [usagemeter-windows](https://github.com/WWhaleFe/usagemeter-windows) and is being prepared for the Microsoft Store. Test installers are in that repository's Releases.

<br>

## ✨ Features

- **Pop-up box (v3.0.0)** - Touch a screen edge or corner and a usage box rises there and follows the pointer along the edge. Open it on hover, on click, while holding a key, or with a shortcut. Three views: **Glance, Simple, Details**. Press and hold the box to move and resize its items in place. Pick the form (slime or floating), material (black, menu bar color, glass), rings and colors one by one, or switch them all with a preset.
- **Muse and Kimi (v3.7.0)** - Shows the weekly limit of the Muse app (muse.ai) and the monthly limit of global Kimi (kimi.ai). Checked with free accounts. Muse Code and the China version of Kimi (kimi.com) are not supported.
- **Limits with their real time window (v3.7.0)** - Each limit is labeled with its actual length, such as 24 hours or 7 days. Grok shows the modes you can use and the Grok Build limit separately. In **Details** under AI and accounts, show every model limit or only the tightest one, and when a model is renamed, join its old color and history to the new name.
- **Settings split by topic, and box themes (v3.6.0)** - Layout, menu bar and info card settings now have their own pages. Presets are grouped by box shape and use, and **Box themes** matches the AI colors and Details colors of the box at once. Rename the presets and colors you saved, and disconnect or reconnect Antigravity in **AI and accounts**.
- **Arrange Simple and Details, and save your own presets (v3.5.0)** - Press and hold an AI in the Simple or Details view, drag it to reorder, or click X to hide it. In the layout settings you can also choose how many AIs go per row and which AIs and limits appear. Save your current box settings as a named preset and come back to it any time. The menu bar info card has a new text-only look.
- **Settings that stay put (v3.3.0)** - Changing a value no longer hides or shifts rows. Options that do not apply right now are dimmed in place, and the reason appears under the page title. Linked settings can be changed right where you are, and the text under each name opens the page with more options. The **Details** table is compact, and the color picker has a palette, a custom mixer, recent colors and a way back to the original color.
- **Pick your own colors and positions (v3.2.0)** - Choose the box background and the open button color separately (**Material**, **Open button**). Text switches to whichever of white or black reads better. You can also put an arrow or dots on the button (**Open button > Arrow on the button**). In **Where it rises**, keep the button to one fixed spot and open the box there or somewhere else. The box or button appears as you change a setting, so you see the result right away. Open usage analytics from the bottom left of Settings.
- **Choose where the box opens on each monitor (v3.1.0)** - With several monitors, **Rising box > Where it rises** in Settings draws them in their real arrangement. Use all screens, the main screen only, or the screens you choose, and click edges and corners to turn them on or off per monitor. The box never opens where screens meet. **Identify** shows a number on each screen.
- **Mac widgets (v3.0.0)** - Put usage widgets on the desktop or in Notification Center.
- **Screen-edge overlay** — a colored band fills to your remaining ratio and shrinks from the anchor as you use quota.
- **Multi AI** — Claude (coral) · Gemini (blue) · Antigravity (aqua) · Codex (teal) · Grok (gray) · Muse (violet) · Kimi (pink). By default they **overlap** on the same rail (most urgent on top); enable the split option to give each AI its own lines.
- **Multiple accounts per AI (v2.3.0)** - add up to 5 accounts per service in the **Login** tab of Settings (e.g. personal and work Claude). Each account keeps its own sign-in, border line, color, layout and name.
- **Screen partitions** — split the screen with a menu-bar line and a Dock line, then wrap any region (e.g. just the menu bar, or just the Dock). Adjust boundaries by dragging directly on screen.
- **Segment layout** — 4 horizontal lines (top / menu line / Dock line / bottom) + 3 vertical sections per side, picked by clicking an interactive diagram. Only connected chains/loops are allowed; one-click shape presets included.
- **Corner control** — per-zone corner radii (with linked-boundary toggle), curve horizontal line ends up/down, scoop (concave wrap) corners, notch wrap with auto-detection.
- **Resolution & device auto-adapt** — when the resolution/scale or monitor setup changes, the border is redrawn to fit the new screen automatically. Notched MacBooks get notch wrap and top corner radius fitted to the device on first launch; on a resolution change the notch is re-detected from the device and the corner radii scale with the resolution ("Fit to this device" in the menu re-applies it anytime).
- **Overlap rendering** — **by default all lines overlap**: shared spans stack with the most urgent (lowest-remaining) band on top, so lines overlap even when shapes only partially match. **Only when you enable "split overlapping lines"** does the shared span divide into side-by-side lanes — and even then each line meets at the same depth across all four corners. Line thickness goes up to 15, with width transitions smoothed over hundreds of points so they're imperceptible.
- **Menu bar** — remaining-ratio ring icon (pick the reference AI), per-AI % next to the icon, and a high-contrast dropdown info card (light/dark aware) with 5-hour · weekly · per-model-weekly remaining, reset countdown, and depletion forecast.
- **Plan & per-model usage** — a subscription-plan badge next to each AI (e.g. Claude `Max (5x)`), plus 5-hour (current session), weekly (all models), and per-model weekly (e.g. `Fable`) remaining. Only the buckets the server actually returns are shown.
- **Analytics dashboard (reworked in v1.5.0)** - open it via "View Analytics" from the menu/Settings. For a range (1 day · 3 days · week · month): summary KPIs (total, daily average, busiest hour, limit hits), **consumption share by AI**, **usage by hour**, **remaining over time** (a line chart that shows each reset), **consumption over time**, a **weekday × hour heatmap**, and an **item details table** (remaining now, consumption, resets, average use before reset, limit hits, burn rate, run-out outlook). Use the chips to **compare all AIs** or pick **one AI**: every chart then switches to that AI's items (5-hour, weekly and per-model limits), and item chips narrow it further. Item history is recorded from 1.5.0; earlier history is shown for the 5-hour item only.
- **Appearance (light/dark/system)** — follow the device or pick manually; menus, settings, and hover panels follow the theme.
- **AI display order** — one shared order for the dropdown, hover, and the menu-bar %.
- **Alerts** — macOS notifications at 75 / 90 / 95% usage.
- **Version & updates** — the current version is shown at the bottom of the menu-bar popup and at the top of Settings, along with **"Check for Updates"**, **"Download Latest"** (saves the zip straight to your Downloads folder and reveals it in Finder), and **"Open Releases Page"**. It checks GitHub releases at launch and every 24 hours, notifying you once per new version (auto-check can be turned off). Installing — unzip and move to Applications — is still manual.
- **Light memory footprint (v1.2.6)** — sitting in the menu bar just refreshing usage, the app uses about **100 MB** (earlier versions used 1.5 GB+). After you open and use the Settings/Analytics windows it settles around **150–200 MB** (SwiftUI window memory isn't returned right away). Idle CPU is essentially 0%. See [MEMORY-REPORT.md](MEMORY-REPORT.md) for the full investigation.
- **Temporarily hide the border** — a "Hide border" toggle in the menu bar turns the overlay (usage display) off and on (not persisted). Turn on **"Hide border on launch"** in Settings to start hidden every time (v1.2.7).
- **Hover info (v1.2.7)** — hover over the colored border bands or near the menu-bar icon/% to show a usage panel; each can be turned off in Settings. For the border you can choose which areas react — **whole edges (top/bottom/left/right)** or **corner zones only** (adjustable length). The menu-bar hover area is sized from the actual menu-bar height and width of the display the icon is on.
- **Per-item colors and depletion (v1.4.1)** — the **Details** tab in Settings shows remaining/used % for each AI's 5-hour, weekly and per-model limits (e.g. Antigravity `Claude and GPT`, Claude `Fable`). With color overlay on, every item is drawn in its own color on the same border line and **each color depletes with its own limit** (lowest remaining on top); you choose each item's color and whether it appears on the bar and in the menu. The dropdown and hover show matching color dots. Codex (ChatGPT) also gets Code Review and per-model extra limits as items when the server reports them. While an AI is logged out or can't be read, the last-read items stay editable (v1.5.0).
- **Multi-monitor — per-display borders (v1.2.8)** — every connected display gets a border, and each display has its own line, partition, layout, corner and notch settings. Pick the display to edit at the top of Settings, turn the border off per display, or copy one display's settings to the others. A newly connected display starts from the main display's settings fitted to that screen (notch, corner radius), and each monitor's settings are remembered. Language, menu bar, AI colors and similar options are shared.
- **Convenience** — login tab for per-AI sign in/out, auto-refresh interval (1 min–2 h or custom), 10 named presets + default-state save, launch at login (top of the **Accounts** settings page), Korean / English / Japanese UI. While a Settings/Analytics window is open, a Dock icon lets you bring it back.
- Every setting persists across restarts.

## 🧩 How it works

- Usage is read via **in-page `fetch` inside a logged-in WKWebView**, which passes Cloudflare naturally (plain curl/URLSession gets 403).
- Claude: `GET /api/organizations/{uuid}/usage` (5-hour · weekly + per-model `weekly_scoped` buckets from `limits`) plus the plan from `rate_limit_tier`. Gemini: web and app usage, read from the `gemini.google.com/usage` DOM (usage % + reset time). Antigravity (separate from Gemini since 3.4.0): when Antigravity CLI (`agy`) is installed and signed in, reads its limit groups (Gemini models, Claude and GPT models) with `agy -p /usage --output-format json` and refreshes on `~/.gemini/antigravity-cli` activity. If one can't be read, the other's value is never shown in its place. Model and group names change often, so colors and history are stored by the server's ID and names are only for display. Codex: the same internal endpoint the official dashboard uses (`backend-api/wham/usage`) via the chatgpt.com session.
- **Web views are kept to a minimum (v1.2.6)** — Claude and Codex only need `fetch`, so instead of loading the service SPA the app loads **an empty document on that origin** (cookies and Cloudflare still work exactly the same). Gemini needs the rendered DOM, so its web view is **created only for a poll and destroyed right after** (alive for 4–6 s out of every 5 min). Web views went from ~1.1 GB down to **~26 MB**; together with the overlay change below, the whole app went from **~1.5 GB to ~100 MB** while resident.
- The overlay is a borderless transparent window (click-through, above the menu bar and regular apps) drawn imperatively with SwiftUI **Canvas**. It's built from **thin strip windows that wrap only the edges/lines and never cover the screen center (a "hollow frame")**, so it doesn't hide the purchase/install/auth buttons (including Touch ID) that apps like App Store · Music · TV · Books · System Settings · web Apple Pay show in the center (v1.2.2 — avoids macOS's overlay-blocking behavior). Each strip draws into a **canvas its own size**, shifting only the drawing origin so paths are still computed in full-screen coordinates (v1.2.6 — previously every strip allocated a full-screen layer backing store). The border is modeled as a segment graph; overlapping spans are computed as trim ranges along the path and widths are blended with Gaussian smoothing.
- Cookies stay in the local `WKWebsiteDataStore.default()` only and are **never sent anywhere**.

## 🚀 Run (development)

Runs with just the Command Line Tools' Swift — no full Xcode needed. **macOS 14+**.

```sh
swift run UsageMeter
```

Sign in from the menu-bar icon → **AI Login / Logout** (or the Login tab in Settings) and the bands appear.

## 📦 Package as an app

```sh
./build-app.sh          # builds a universal UsageMeter.app (icon = icon.png)
open UsageMeter.app
```

- Menu-bar-only app (no Dock icon, LSUIElement).
- Universal binary: arm64 + x86_64 combined with `lipo` (no Xcode required).
- Ad-hoc signed, so the first launch may require **right-click → Open**.
- The `.app` uses a separate cookie/settings store from `swift run`, so sign in again inside the app.

## 🗂 Project layout

```
usagemeter/
  Package.swift
  build-app.sh                  .app packaging (universal, icon.png → .icns)
  icon.png                      app icon source
  Sources/UsageMeter/
    main.swift / AppDelegate.swift
    OverlayFrameController.swift  thin edge-wrapping strip windows (transparent, click-through)
    BorderView.swift            Canvas renderer + SegmentChainShape (segment graph)
    OverlaySettings.swift       shared settings (persisted)
    Localization.swift          ko/en/ja strings
    Providers.swift / WebSession.swift / ProviderManager.swift
    AgyIntegration.swift        Antigravity CLI (agy) quota query + FSEvents real-time watcher (v1.3.0)
    StatusBarController.swift   menu bar
    MenuInfoCardView.swift      dropdown info card (high-contrast, plan/model)
    SettingsView.swift / SettingsWindowController.swift
    SupportView.swift           Support tab (GitHub Sponsors + KakaoPay QR)
    AnalyticsView.swift / AnalyticsWindowController.swift   analytics dashboard
    AnalyticsModel.swift   analytics math (consumption, resets, window use, burn rate)
    DockPresence.swift          Dock icon while a window is open
    LineDragOverlay.swift       on-screen drag adjustment for partition lines
    HistoryStore.swift / MiniChartView.swift / NotificationManager.swift
    RefreshScheduler.swift
    UpdateChecker.swift         version check + latest-release download
    LoginWindowController.swift / PopupWebView.swift / HoverInfoController.swift
  .github/FUNDING.yml           repo sponsor button
  MEMORY-REPORT.md              memory investigation & optimization log (v1.2.6)
  PROGRESS.md                   development log
```

## ⚠️ Notes

- Relies on unofficial endpoints/DOM of claude.ai / gemini / chatgpt.com — queries may break if those services change.
- ChatGPT's regular **chat** quota is not exposed anywhere, so it can't be monitored — the **Codex (agent) usage** of the same plan is supported instead.
- Gemini querying is still experimental.

## 📄 License

[MIT](LICENSE)
