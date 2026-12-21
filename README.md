<div align="center">

# Notey

**Quick notes, without losing your flow.**

[![Latest release](https://img.shields.io/github/v/release/jakubaszcz/Easy-Note?style=flat-square&labelColor=181818&color=62635c)](https://github.com/jakubaszcz/Easy-Note/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jakubaszcz/Easy-Note/total?style=flat-square&labelColor=181818&color=62635c)](https://github.com/jakubaszcz/Easy-Note/releases)
[![GitHub stars](https://img.shields.io/github/stars/jakubaszcz/Easy-Note?style=flat-square&labelColor=181818&color=62635c)](https://github.com/jakubaszcz/Easy-Note/stargazers)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%20%26%20Linux-62635c?style=flat-square&labelColor=181818)](#installation)

**[Download Notey](https://github.com/jakubaszcz/Easy-Note/releases/latest)** · **[Release notes](https://github.com/jakubaszcz/Easy-Note/releases)** · **[Report an issue](https://github.com/jakubaszcz/Easy-Note/issues)**

</div>

## A little space for your thoughts

Notey is a minimal desktop notepad designed for those moments when you want to write something down without interrupting what you are doing.

Whether you are watching a tutorial, coding, studying, or simply trying to remember an idea, press **Ctrl + Alt + N** to bring Notey into view. Write whatever comes to mind, then press the shortcut again to hide it and get back to what you were doing.

<div align="center">
  <img src="public/notey.gif" alt="Notey demonstration: opening a floating notepad, taking notes while watching a tutorial, and hiding it again" width="900">
</div>

## Made for quick notes

- **One global shortcut:** open and hide Notey with **Ctrl + Alt + N**.
- **Always within reach:** the floating notepad stays above your current window.
- **Minimal by design:** a clean, dark interface with nothing in the way of your thoughts.
- **Move it anywhere:** drag the title bar to place the note where it works best for you.
- **Ready when you need it:** Notey runs in the background without occupying space on your taskbar.

## Installation

Download the appropriate package from the [latest release](https://github.com/jakubaszcz/Easy-Note/releases/latest).

| Platform | Package |
| --- | --- |
| Windows | `.msi` installer |
| Linux (Debian / Ubuntu) | `.deb` package |
| Linux | `.AppImage` executable |

Install the package or, for the AppImage, make it executable and launch it.

Once Notey is running, press **Ctrl + Alt + N** to open the notepad. The window starts hidden.

## How to use

| What you want to do | How to do it |
| --- | --- |
| Open your notepad | Press **Ctrl + Alt + N**. |
| Take a note | Type directly into the note area. |
| Move the notepad | Drag the title bar. |
| Hide the notepad | Press **Ctrl + Alt + N** again. |
| Return to your note | Press the same shortcut to show the hidden window. |

> [!NOTE]
> Notey currently works as a temporary scratchpad. Hiding the window keeps the current text available, but notes are not saved to disk. Use the shortcut rather than closing the window if you want to keep writing, and copy any important notes elsewhere before quitting.

## Build from source

You will need Node.js, npm, Rust, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

```sh
git clone https://github.com/jakubaszcz/Easy-Note.git
cd Easy-Note
npm ci
npm run tauri dev
```

To create a production build on your current platform:

```sh
npm run tauri build
```

Notey is built with **Rust**, **Tauri**, **React**, **TypeScript**, and **Tailwind CSS**.

## Feedback

Have an idea or found a bug? Feel free to [open an issue](https://github.com/jakubaszcz/Easy-Note/issues).

If Notey makes your day a little easier, a star is always appreciated.
