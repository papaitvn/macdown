<p align="center">
  <img src="docs/icon.png" width="128" height="128" alt="Macdown icon">
</p>

<h1 align="center">Macdown</h1>

<p align="center">
  A fast, lightweight and good-looking Markdown reader for macOS, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/papaitvn/macdown/releases/latest"><b>Download for macOS</b></a>
  · Universal (Apple Silicon + Intel) · ~4 MB
</p>

<p align="center">
  <img src="docs/screenshot-light.png" width="46%" alt="Macdown in light mode with the outline open">
  &nbsp;
  <img src="docs/screenshot-dark.png" width="46%" alt="Macdown in dark mode">
</p>

## Why

Most Markdown apps are editors. Macdown is only a **reader**: open a `.md` file and it shows up nicely formatted, right away. It starts instantly, uses little memory, and updates on its own while you edit the file in another app.

It is a small native Rust binary that draws the page with the macOS system WebView (WKWebView). There is no bundled browser engine and no Electron.

## Features

- **GitHub-flavoured Markdown**: tables, task lists, footnotes, strikethrough, smart punctuation, heading anchors, alerts (`> [!NOTE]`, `[!TIP]`, `[!WARNING]`…). YAML front matter is hidden.
- **Syntax highlighting** for code blocks in many languages, with a language label and a one-click *Copy* button.
- **Light and dark themes**: follow the system by default, or pick one yourself.
- **Live reload**: save the file in any editor and Macdown updates it at once, keeping your scroll position.
- **Outline sidebar** that highlights the section you are reading.
- **Find in page**, reading time, zoom, and a wide layout for big tables.
- **Works with your files**: relative images show up, links to other `.md` files open in Macdown, and web links open in your browser.
- **Native macOS feel**: transparent title bar, full menu bar, drag & drop, *Open With* from Finder, and it can be your default app for `.md` files.

## Install

1. Download `Macdown-x.y.z-macos-universal.zip` from the [latest release](https://github.com/papaitvn/macdown/releases/latest).
2. Unzip it and move **Macdown.app** to `/Applications`.
3. The app is not notarized yet, so macOS blocks it on the first launch. Either right-click the app and choose **Open**, or run:

   ```bash
   xattr -dr com.apple.quarantine /Applications/Macdown.app
   ```

To make Macdown the default app for Markdown files: select any `.md` file in Finder, press **⌘I**, choose **Macdown** under *Open with*, then click **Change All…**.

## Keyboard shortcuts

| Shortcut | Action |
|----------|--------|
| ⌘O | Open a file |
| ⌘R | Reload |
| ⌘E | Open in your default text editor |
| ⇧⌘R | Reveal in Finder |
| ⌘F / ⌘G | Find / Find next |
| ⌘\ | Toggle outline |
| ⇧⌘W | Toggle wide layout |
| ⌘= / ⌘- / ⌘0 | Zoom in / out / reset |

From the terminal:

```bash
open -a Macdown README.md
```

## Build from source

You need [Rust](https://rustup.rs) and the Xcode Command Line Tools.

```bash
git clone https://github.com/papaitvn/macdown.git
cd macdown
cargo run --release -- examples/demo.md    # run directly
./scripts/bundle.sh                        # build dist/Macdown.app and a release zip
```

`scripts/bundle.sh` builds a universal binary (arm64 + x86_64), draws the app icon, writes `Info.plist` with the Markdown file associations, and signs the app ad hoc.

## How it works

| Part | Crate |
|------|-------|
| Window and event loop | [`tao`](https://crates.io/crates/tao) |
| WebView (WKWebView) | [`wry`](https://crates.io/crates/wry) |
| Menu bar | [`muda`](https://crates.io/crates/muda) |
| Markdown parser | [`pulldown-cmark`](https://crates.io/crates/pulldown-cmark) |
| Syntax highlighting | [`syntect`](https://crates.io/crates/syntect) |
| File watching | [`notify`](https://crates.io/crates/notify) |
| Open dialog | [`rfd`](https://crates.io/crates/rfd) |

Markdown is turned into HTML in Rust, and code blocks are highlighted there too. The result is sent to one small page (`assets/shell.html`, built into the binary) that handles the layout, themes, outline and search. Local images are loaded through a custom `macdown://` URL scheme, so relative paths work without giving the WebView access to the whole disk.

```
src/main.rs        window, menus, file watching, IPC, custom protocol
src/render.rs      Markdown → HTML, syntax highlighting
assets/shell.html  reader UI (CSS + JS)
scripts/           bundling and icon generation
```

## License

MIT
