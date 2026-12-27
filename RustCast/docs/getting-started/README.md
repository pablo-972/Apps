# Getting Started

This section explains what Rustcast needs, how to install it and how to
connect a tablet over Wi-Fi or a USB cable.


## Workflow

Every session follows the same steps, whatever the interface:

```mermaid
flowchart LR
    Start[Start sharing] --> Link[Open the link on the tablet]
    Link --> Press[Press Start on the tablet]
    Press --> Display[New display in GNOME]
    Display --> Arrange[Arrange it in Settings]
```

The display is created when the first tablet connects, at its resolution, and
removed a few seconds after the last one leaves.


## Requirements

| What | Version |
| --- | --- |
| Ubuntu | 24.04 or newer |
| Session | GNOME on Wayland |
| Tablet | Any browser: Android, iPad, or another computer |

To check the session, run:

```bash
echo $XDG_SESSION_TYPE
```

It must print `wayland`.

The tablet and the computer must be on the same network, or joined by a USB
cable on Android.


## Installing

The quickest way is the `.deb` of the
[releases](https://github.com/pablo-972/Apps/releases), which installs the
libraries too:

```bash
sudo apt install ./rustcast_0.1.0-1_amd64.deb
```

It is removed like any other package:

```bash
sudo apt remove rustcast
```

To build it from the source instead, the scripts are in `setup/`, and can be
run from any folder.

```bash
./setup/build.sh
```

```bash
./setup/install.sh
```

`build.sh` compiles Rustcast on this computer. See
[Building](../building/README.md) for what it installs and its options.

`install.sh` copies `target/release/rustcast` to `~/.local/bin`, adds the
icon and the menu entry, installs the runtime libraries and `adb`, and opens the port in
the firewall when `ufw` is on.

If TabletScreen, the earlier name of Rustcast, is installed, `install.sh`
removes it and moves its settings to the new folder, so the link stays the
same and the tablets need no new one.

To remove it:

```bash
./setup/uninstall.sh
```

It removes the binary, the icon and the menu entry, and asks before deleting
the settings and closing the firewall port. GStreamer, PipeWire, GTK and
libadwaita stay, because the Ubuntu desktop needs them.


## How Rustcast Starts

Open **Rustcast** from the applications menu. It has only a window, and
it starts sharing as soon as it opens.

Only one window is open at a time: opening Rustcast again shows the window
that is already open.


## Settings

The window saves the settings and the link in:

```text
~/.config/rustcast/settings.json
```

| Setting | Default | Meaning |
| --- | --- | --- |
| `port` | `8765` | Port of the web server |
| `max_size` | `1920` | Longest side of the display, in pixels. The tablet's own resolution is used up to this |
| `fps` | `30` | Images per second, from 5 to 60 |
| `quality` | `70` | JPEG quality, from 10 to 100 |
| `linger` | `8` | Seconds the display stays after the last tablet leaves |
| `token` | Random | Part of the link that gives access to the computer |
| `local_only` | `false` | Listen on localhost only, for the USB cable |
| `demo` | `false` | Send a test image instead of creating a display |

A value out of range is brought back to the nearest valid one. A missing
setting takes its default.


## Documents

- [Graphical interface](gui.md)
- [USB cable](usb.md)
