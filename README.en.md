# JSON Viewer

[日本語](README.md) | **English** | [简体中文](README.zh-CN.md)

A lightweight JSON viewer for Windows. Double-click a `.json`, `.jsonl` or `.ndjson` file to see it as an easy-to-read tree. It is read-only, so you cannot change a file by accident.

**[⬇ Download jsonview.exe](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)** (Windows 10 / 11, about 0.5 MB, free)

![Screenshot](docs/screenshot.png)

## Features

- **Simple**: download one exe and double-click it
- **Free, no ads**: open source under the MIT license
- **Small**: the exe is about 0.5 MB
- **Fast**: about 0.3 seconds from launch to display, or about 0.7 seconds if the browser is not already running in the background (measured with a small file on a Core i5-8365U laptop with 8 GB RAM)
- **Your files stay on your PC**: contents are processed locally and never uploaded
- Shows large integers, numbers such as `19.90`, key order and duplicate keys exactly as written
- Opens JSON with comments and trailing commas (such as `tsconfig.json`), and reports the line and column of syntax errors
- Reloads automatically when another program changes the file, keeping expanded nodes open
- Supports UTF-8, and UTF-16 with a BOM
- Interface in Japanese (default), English and Chinese

## Install

No programming knowledge or administrator rights needed.

1. [Download jsonview.exe](https://github.com/xiaonaofua/JSONViewer/releases/latest/download/jsonview.exe)
2. Double-click the downloaded exe and click **Yes**
3. Right-click any `.json` file, choose **Open with** > **Choose another app**, select **JSON ビューア** and click **Always**

From then on, double-clicking a `.json` file opens it. You can delete the downloaded exe.

The interface is Japanese by default. Use the menu at the top right to switch to English. The app is registered as "JSON ビューア", its Japanese name.

> **If Windows shows a warning**
> The exe is not code-signed, so you may see "Windows protected your PC". If you downloaded it from this page, choose **More info** > **Run anyway**. To be sure, check the file against `jsonview.exe.sha256` in [Releases](https://github.com/xiaonaofua/JSONViewer/releases), or build it from source.

**Update**: close all windows, then download the new exe and double-click it.

**Uninstall**: double-click an exe of the version you installed and click **Yes**. If you no longer have it, double-click `%LOCALAPPDATA%\Programs\jsonview\jsonview.exe`.

## Requirements

- Windows 10 / 11
- Chrome or Edge, used to display the window (Edge normally comes with Windows)

## Usage

| Action | How |
|--------|-----|
| Expand / collapse | Click the triangle, double-click the row, Enter, ← → |
| Expand / collapse including all levels below | Alt + click the triangle |
| Expand to level N | Number keys 1–9 |
| Move | ↑ ↓ PageUp PageDown Home End |
| Search keys and values | Ctrl+F. Enter / Shift+Enter or F3 / Shift+F3 to move between matches, Esc to clear |
| Copy the selected value (objects and arrays are formatted) | Ctrl+C |

## Notes

- The app exits when you close the window. The browser process stays in the background to make the next launch faster
- The local server listens on 127.0.0.1 only, and reading the contents requires a random token
- Settings and browser data are stored in `%LOCALAPPDATA%\jsonview`. If [MD Viewer](https://github.com/xiaonaofua/markdownViewer) is present, its browser data (`%LOCALAPPDATA%\mdview\chrome-profile`) is shared
- For Markdown files, see [MD Viewer](https://github.com/xiaonaofua/markdownViewer)

## For developers

Requires [Rust](https://rustup.rs/).

```powershell
powershell -ExecutionPolicy Bypass -File release.ps1
```

This builds the exe, embeds the icon, copies it to `%LOCALAPPDATA%\Programs\jsonview\` and registers it. Close all windows first. Add `-BuildOnly` to build without installing (`cargo build --release` alone produces an exe without an icon).

- `jsonview.exe --install` / `--uninstall`: register or unregister the exe where it is, without copying it
- `JSONVIEW_NO_BROWSER=1` (environment variable): print the URL with its token instead of opening a browser, for testing
- `python tools/make_icon.py`: regenerate the icon (requires Pillow)

## License

[MIT](LICENSE). See [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) for third-party licenses.
