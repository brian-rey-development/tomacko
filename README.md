# Inkferry

Send books over Wi-Fi to [KOReader](https://koreader.rocks) on a Kindle, Kobo or
any other e-reader. Works on Linux, macOS and Windows.

<img src="docs/window.png" width="390" alt="The Inkferry window sending a book">

## Use

1. Open Inkferry and add your books.
2. In KOReader, open **Tools > Calibre** and tap **Connect**.

Or from the terminal:

```sh
inkferry send book.epub ~/Books
```

## Build

Requires [Rust](https://rustup.rs) 1.92 or later.

```sh
cargo build --release
```

This creates `inkferry-desktop` (the window) and `inkferry` (the terminal) in
`target/release`. On Linux with X11, the window also needs `libxkbcommon-x11`.

## If KOReader does not connect

- Both devices must be on the same network. Guest networks often isolate them.
- Quit calibre, which uses the same ports.
- Allow TCP 9090 and UDP 54982, 48123, 39001, 44044 and 59678 in the firewall.
- Or enter the address that Inkferry shows in **Tools > Calibre > Wireless
  settings > Server address**.

On Wayland, use the buttons to add books. Dragging files is not supported there.

## Docs

- [How it works](docs/how-it-works.md)
- [Contributing](CONTRIBUTING.md)

## License

[MIT](LICENSE). The icons are from [Lucide](https://lucide.dev), under
[its own license](apps/desktop/assets/icons.LICENSE).

Not affiliated with KOReader, calibre or Amazon.
