# Building

Rustcast is built natively, with the Rust and the libraries of the
computer it runs on. The binary links against the system GTK, libadwaita and
GStreamer, so it is built on the same Ubuntu it is used on.


## Quick Build

```bash
./setup/build.sh
```

The first run installs what is missing and builds everything, which takes a
few minutes. Later runs only compile what changed. The script can be run from
any folder: it always builds the repository it belongs to.

| Command | Result |
| --- | --- |
| `./setup/build.sh` | Release build, in `target/release/rustcast` |
| `./setup/build.sh --debug` | Faster build, without optimizations, in `target/debug/rustcast` |
| `./setup/build.sh --check` | Tests and clippy, without building the binary |

Then install the release build:

```bash
./setup/install.sh
```


## Requirements

`build.sh` installs these when they are missing:

| Tool | Used for |
| --- | --- |
| Rust 1.85 or newer, with rustup | Edition 2024 |
| `build-essential`, `pkg-config` | C compiler and library lookup of the `-sys` crates |
| `libgtk-4-dev`, `libadwaita-1-dev` | Graphical interface |
| `libgstreamer1.0-dev`, `libgstreamer-plugins-base1.0-dev` | Video |

To install them by hand on Ubuntu:

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev \
  libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
```

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The `cargo` of Ubuntu's own packages is too old for edition 2024. Use the one
of rustup.


## Daily Work

With the requirements installed, the usual commands work from the root of the
repository:

```bash
cargo build
```

```bash
cargo run
```

```bash
cargo clippy --all-targets
```


## Tests

```bash
cargo test
```

The tests cover what does not need GNOME: the settings, the size of the
display, the messages of the page, the token, the QR code and the output of
`adb`. They take milliseconds.


## Configuration

| File | Purpose |
| --- | --- |
| `Cargo.toml` | Package, dependencies and the release profile |
| `Cargo.lock` | Exact versions of every crate, for repeatable builds |
| `rustfmt.toml` | Format of the code: 100 columns, parameters at the end |

The release profile uses thin link-time optimization, one codegen unit and
strips the symbols, for a smaller and faster binary.

