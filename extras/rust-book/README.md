# Russian Rust Book · Ashen

Run `python3 extras/rust-book/install.py` from the dotfiles checkout. The installer
needs Python 3.12+, Internet and an x86_64/aarch64 Linux system. It builds static
HTML under `~/.local/share/rust-book/book`, installs `~/.local/bin/rust-book` and
`~/.config/rust-book/ashen.css`. No sudo, server, background process or Cargo build
is needed. Run `rust-book` to open the book in the default browser. Navigation,
search, images and fonts work offline; running code in the online Rust Playground
and opening external documentation require Internet.

The full Teto Dots installer runs this setup automatically. Only the launcher,
theme and reproducible installer are stored in the dotfiles; downloaded book and
build caches stay outside Git. Existing HTML is replaced only after a successful
build; the previous installation is kept in `book.previous`.

## Sources and licenses

- Translation: https://github.com/rust-lang-ru/book
  revision `1bec6512e7475b20919b6266dc8596ba71298ff9`.
- Missing old-numbered code examples are restored from https://github.com/rust-lang/book
  revision `f2a78f64b668f63f581203c6bac509903f7c00ee`. The translation currently
  mixes historical chapter paths with newer English listings; the installer checks
  includes before building and rejects mdBook preprocessing errors.
- Renderer: https://github.com/rust-lang/mdBook/releases/tag/v0.4.52.
  The downloaded binary archive is checked against the release's SHA256 digest.
- The book's MIT/Apache licenses and COPYRIGHT are included in the downloaded
  HTML directory, together with `source.json` documenting the revisions.

The Russian translation may lag the English Rust Book. This is the community
translation as published, with missing source includes repaired, not a new translation.
