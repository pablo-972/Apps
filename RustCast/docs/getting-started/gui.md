# Graphical Interface

The window starts sharing as soon as it opens, and shows the link and the
connected tablets. The settings are in their own dialog, behind the gear
button.


## Connecting a Tablet

1. Open **Rustcast** from the applications menu.
2. Scan the QR code with the tablet, or open the link in its browser.
3. Turn the tablet to the orientation you want.
4. Press **Start** on the tablet.

A new display appears in GNOME and the badge turns to **Live**, with the size
of the display and the frame rate. Press **Arrange Displays** to place it next
to your screen or change its scale.


## Window

| Part | Content |
| --- | --- |
| Beacon | The logo. Its waves pulse while waiting, stay still when live, turn grey when off and red on errors |
| Badge | Stopped, waiting for a tablet, live or error |
| QR code and link | The link to open on the tablet, with a button to copy it |
| **Start Sharing** / **Stop Sharing** | Starts or stops the server. Stopping removes the display |
| **Arrange Displays** | Opens the display settings of GNOME, while the display is on |
| USB Connection | State of the cable, in USB only mode. See [USB cable](usb.md) |
| Connected Tablets | Every tablet, with a **Disconnect** button |
| Gear button | Opens the settings. Also **Ctrl+,** |

Every tablet shows the same display. A disconnected tablet is told so and does
not connect again by itself.


## Settings

Press the gear button in the header bar, or **Ctrl+,**, to open them. They
are grouped in Display, Connection and Advanced.

Settings are saved as soon as they change. A running server keeps the old
ones until it is restarted, so the window shows a banner with **Restart** when
they differ.

| Row | Setting |
| --- | --- |
| Maximum Resolution | `max_size` |
| Frame Rate | `fps` |
| Image Quality | `quality` |
| Keep Display After Disconnecting | `linger` |
| Port | `port` |
| USB Only | `local_only` |
| Access Link → **New Link** | A new `token`. The old link stops working after a restart |
| Test Pattern | `demo` |

See [Settings](README.md#settings) for the range of each one.


## On the Tablet

The page shows a **Start** button first: browsers only allow full screen and
keeping the screen awake after a tap.

The menu button, in a corner of the page, has:

| Item | Purpose |
| --- | --- |
| Touch input | Switches between touch mode and mouse mode |
| Full screen | Enters or leaves full screen |
| Reconnect | Connects again, after the computer stopped sharing |

In mouse mode, one finger moves the pointer and drags, and a second finger
gives a right click.

On iPad, **Share → Add to Home Screen** and opening it from there hides the
bars of the browser.
