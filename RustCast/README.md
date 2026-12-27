<p align="center">
  <img src="src/gui/icons/rustcast.svg" alt="Rustcast" width="128">
</p>

<h1 align="center">Rustcast</h1>

<p align="center">
  Use a tablet as an extended display for GNOME on Wayland.
</p>

<br>

Rustcast asks GNOME for a virtual monitor and streams it to the browser of
an Android tablet or an iPad. GNOME treats it as a real display: you can drag
windows to it, arrange it in Settings and change its scale. Touches and the
pen work on it too.

Nothing needs to be installed on the tablet. Open a link or scan a QR code.

It is a single binary with a GTK 4 and libadwaita window.


## What Rustcast Solves

A tablet next to a laptop is a good second screen, but GNOME on Wayland has no
built-in way to use it as one, and most apps for it need something installed
on both sides, or only mirror the screen.

Rustcast does it with what GNOME and the tablet already have:

1. GNOME creates a virtual display, at the tablet's resolution.
2. The display is streamed as images to the tablet's browser.
3. Touches, the pen and the mouse come back and act on that display.


## Main Features

| Area | Capabilities |
| --- | --- |
| Display | A real extended monitor in GNOME, at the tablet's resolution, created when the tablet connects and removed when it leaves |
| Input | Multi-touch, pen with hover, mouse mode with a two-finger right click, scroll wheel |
| Interface | GTK 4 and libadwaita window with a QR code, the connected tablets and a **Disconnect** button for each one |
| Security | Every link carries a random token. Without it, the page and the socket refuse to connect |
| Connection | Wi-Fi, or a USB cable on Android, with `adb reverse` set up and kept by the app |


## Architecture Overview

```mermaid
flowchart LR
    Main[main.rs] --> GUI[gui]
    GUI --> Core[core]
    Core -->|D-Bus| Mutter[(GNOME Mutter)]
    Mutter -->|PipeWire| Core
    Core -->|WebSocket| Tablet[Tablet browser]
```

The project is a single crate, `rustcast`, with two modules:

- `src/core/`: the virtual display (Mutter over D-Bus), the video
  (GStreamer, PipeWire to JPEG), the web server and the tablet page.
- `src/gui/`: the window.

`main.rs` only opens the window.


## Quick Start

You need Ubuntu 24.04 or newer, in a GNOME session on Wayland.

### From the Package

Download `rustcast_0.1.0-1_amd64.deb` from the
[releases](https://github.com/pablo-972/Apps/releases) and install it. apt
installs the libraries it needs too:

```bash
sudo apt install ./rustcast_0.1.0-1_amd64.deb
```

If the `ufw` firewall is on, open the port of the web server:

```bash
sudo ufw allow 8765/tcp
```

### From the Source

Rustcast lives in the `RustCast` folder of the
[Apps](https://github.com/pablo-972/Apps) repository:

```bash
git clone https://github.com/pablo-972/Apps.git
```

```bash
cd Apps/RustCast
```

```bash
./setup/build.sh
```

```bash
./setup/install.sh
```

`build.sh` installs what is missing the first time (the development libraries
and Rust) and builds the binary in `target/release/rustcast`. `install.sh`
installs it with its icon and menu entry.

Open **Rustcast** from the applications menu. Scan the QR code with the
tablet, or open the link in its browser, and press **Start**. A new display
appears in GNOME. Press **Arrange Displays** to place it next to your screen.


## Documentation

- [Getting Started](docs/getting-started/README.md)
- [Architecture](docs/architecture/README.md)
- [Protocol](docs/protocol/README.md)
- [Building](docs/building/README.md)
- [Troubleshooting](docs/troubleshooting/README.md)


## License

Rustcast is licensed under the GNU Affero General Public License v3.0. See
[LICENSE](LICENSE).
