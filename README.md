English | [Русский](README.ru.md)

# PFN Hub

A lightweight desktop hub for starting, managing, and previewing local web and backend projects — without juggling five terminal tabs every morning.

Built with **Rust** and **Tauri v2** for **Windows**, **macOS**, and **Linux**.

## Why I built this

When you work on several local projects (a Vite frontend, a FastAPI backend, a Django admin, a Go service), you end up repeating the same routine: open a folder, activate an environment, run the dev command, check which port got stuck, open localhost in a browser, scan the LAN IP to test on a phone.

PFN Hub puts all of that into one quiet window:
- **Project cards with snapshots** — see your projects at a glance, filter by favorites or running servers, and start or stop any project with one click.
- **Runs in the background** — processes start quietly without popping up console windows, and stopping a project cleanly terminates the whole child process tree (`JobObject` on Windows, process groups on macOS/Linux).
- **Live Preview (Beta) & Fullscreen** — preview your running app directly inside PFN Hub with Desktop / Tablet / Mobile widths, a collapsible bottom console, quick route buttons, and fullscreen mode (`F11` / `Esc`).
- **Practical dev tools** — readable console logs (ANSI codes stripped, searchable), LAN QR code for opening your local site on a phone, TCP port checker + one-click port freeing, Git branch & dirty files overview, and custom quick actions (tests, migrations, builds).
- **Your browser, your choice** — open links in your system default browser, Chrome, or any custom browser command/executable.
- **No forced dependencies** — PFN Hub never downloads Chromium or requires Chrome to be installed. Card snapshots are captured opportunistically only if a compatible browser is already on your machine.

## Download

Prebuilt installers for Windows, macOS (Universal Apple Silicon + Intel), and Linux are available on the [Releases](https://github.com/Talliser/pfn-hub/releases) page.

> **Heads up about unsigned builds**
>
> Release binaries are built automatically on GitHub Actions and are not signed with commercial Apple/Microsoft certificates:
> - **Windows (SmartScreen):** click **More info → Run anyway** on the first launch.
> - **macOS (Gatekeeper):** right-click the app → **Open**, or run:
>   ```bash
>   xattr -cr "/Applications/PFN Hub.app"
>   ```

## Building from source

You'll need **Rust** (`rustup`, stable toolchain) plus your OS build tools:
- **Windows:** Visual Studio Build Tools with C++ workload (WebView2 is already included in Windows 10/11).
- **macOS:** Xcode Command Line Tools (`xcode-select --install`).
- **Linux (Ubuntu / Debian):**
  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    libwebkit2gtk-4.1-dev \
    libappindicator3-dev \
    librsvg2-dev \
    patchelf \
    libssl-dev \
    libgtk-3-dev
  ```

Run locally or build an installer:

```bash
cd src-tauri
cargo test
cargo run
```

To package a native installer (`.msi`, `.exe`, `.dmg`, `.deb`, `.AppImage`):

```bash
cargo install tauri-cli --version "^2"
cargo tauri build
```

## Where config files live

PFN Hub stores your projects, settings, and cached card snapshots as plain JSON and PNG files in your standard OS config folder:
- **Windows:** `%APPDATA%\pfn-hub\`
- **macOS:** `~/Library/Application Support/pfn-hub/`
- **Linux:** `~/.config/pfn-hub/`

Check [projects.example.json](projects.example.json) if you want to see the file format.

## Keyboard shortcuts

- `Ctrl+K` / `Cmd+K` — Quick jump to any project or view
- `Ctrl+B` / `Cmd+B` — Collapse or expand the sidebar
- `F11` — Toggle fullscreen preview
- `Esc` — Exit fullscreen preview or close dialogs

## Languages

The UI ships with **English** and **Russian**, switchable anytime in **Settings**. Adding another language only requires adding a locale block to [ui/i18n.js](ui/i18n.js).

## License

[MIT](LICENSE)
