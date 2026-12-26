# PFN Hub

Cross-platform desktop launcher for local web and backend projects, built with **Rust** and **Tauri v2**.

Кроссплатформенный локальный хаб для быстрого запуска, управления и предпросмотра веб- и бэкенд-проектов на **Rust + Tauri v2** (Windows, macOS, Linux).

## Features / Возможности

- **Hub with preview cards / Хаб с карточками предпросмотра**: quick start/stop, favorites filter, and cached site snapshots (captured opportunistically when a Chromium/Edge browser is already present on the system — never downloads or forces any browser).
- **Live Preview (Beta) + Fullscreen / Живой предпросмотр (Beta) на весь экран**: native Tauri v2 child WebView navigating directly to your local server (preserves cookies, WebSocket HMR, and headers) with Desktop / Tablet / Mobile viewport switching, split console, quick routes, and fullscreen mode (`Esc` to exit).
- **Process tree management / Управление процессами**: reliable cleanup of nested child processes (`JobObject` on Windows, process groups on macOS/Linux), 2000-line log ring buffer with ANSI stripping, automatic local URL detection, and safe restart awaiting port release.
- **Network & Developer Tools / Сеть и инструменты**: offline LAN QR code for opening local sites on your phone, TCP port conflict inspection and freeing, Git branch/commit/dirty status, custom quick actions streaming to console, and quick launchers for Folder / Terminal / Editor.
- **Browser choice / Выбор браузера**: open links in **System default**, **Chrome** (auto-detected with graceful fallback), or any **Custom** browser executable/command.
- **Bilingual UI / Языки интерфейса**: Russian (`RU`) and English (`EN`), with an extensible dictionary in `ui/i18n.js` and automatic Light / Dark theme following the OS.

## Building from source / Сборка из исходников

### Prerequisites

- **Rust** (`rustup`, stable toolchain)
- **Windows**: Microsoft C++ Build Tools (WebView2 is built into Windows 10/11)
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)
- **Linux (Ubuntu/Debian)**:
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

### Run & Test

```bash
cd src-tauri
cargo test
cargo run
```

### Build release binary / installer

```bash
cargo install tauri-cli --version "^2"
cargo tauri build
```

## Configuration / Конфигурация

Projects and settings are stored as JSON in your OS config directory:
- Windows: `%APPDATA%\pfn-hub\`
- macOS: `~/Library/Application Support/pfn-hub/`
- Linux: `~/.config/pfn-hub/`

See [projects.example.json](projects.example.json) for a sample project configuration.

## Unsigned release builds / Неподписанные сборки

Release binaries built via GitHub Actions are not code-signed with commercial Apple/Microsoft certificates:
- **Windows**: SmartScreen may show a warning on first launch — click **More info → Run anyway** (or build from source).
- **macOS**: Gatekeeper may block unsigned `.app`/`.dmg` bundles — right-click → **Open**, or run `xattr -cr "/Applications/PFN Hub.app"`.

## License

[MIT](LICENSE)
