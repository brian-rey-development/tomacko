<img src="docs/cover.png" alt="Tomacko, send books to KOReader over Wi-Fi">

# Tomacko

Send books over Wi-Fi to [KOReader](https://koreader.rocks) on a Kindle, Kobo or
any other e-reader. Works on Linux, macOS and Windows.

<img src="docs/window.png" width="390" alt="The Tomacko window sending a book">

## Use

1. Open Tomacko and add your books.
2. In KOReader, open **Tools > Calibre** and tap **Connect**.

On a Mac, you can also send books from Finder: turn on **Send to Kindle with
Tomacko** in Settings, right-click your books and open **Quick Actions**. If it is
not there yet, hold Option, right-click Finder in the Dock and choose
**Relaunch**.

Or from the terminal:

```sh
tomacko send book.epub ~/Books
```

Closing the window leaves Tomacko next to the clock, where it keeps sending. To
exit, open the menu of its icon and choose **Quit**. On Linux desktops without a
tray, such as GNOME without the AppIndicator extension, closing the window exits.

## Build

Requires [Rust](https://rustup.rs) 1.92 or later.

```sh
cargo build --release
```

This creates `tomacko-desktop` (the window) and `tomacko` (the terminal) in
`target/release`. To get an app with its icon:

| System | Command | Result in `target/release` |
| --- | --- | --- |
| macOS | `./apps/desktop/packaging/macos.sh` | `Tomacko.app`, to copy to Applications |
| Windows | `cargo build --release` | `tomacko-desktop.exe`, ready to use |
| Linux | `./apps/desktop/packaging/linux.sh` | `tomacko-linux.tar.gz`, with an `install.sh` |

On Linux with X11, the window also needs `libxkbcommon-x11`.

## If KOReader does not connect

- Both devices must be on the same network. Guest networks often isolate them.
- Quit calibre, which uses the same ports.
- Allow TCP 9090 and UDP 54982, 48123, 39001, 44044 and 59678 in the firewall.
- Or enter the address that Tomacko shows in **Tools > Calibre > Wireless
  settings > Server address**.

On Wayland, use the buttons to add books. Dragging files is not supported there.

## Docs

- [How it works](docs/how-it-works.md)
- [Contributing](CONTRIBUTING.md)

## License

[MIT](LICENSE). The icons are from [Lucide](https://lucide.dev), under
[its own license](apps/desktop/assets/icons.LICENSE).

Not affiliated with KOReader, calibre or Amazon.
