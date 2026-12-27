# Troubleshooting

Known issues and their fixes, grouped by where they happen.


## Categories

- [Connection](#connection)
- [Display](#display)
- [USB cable](#usb-cable)
- [Building](#building)


## Connection

### The tablet does not load the page

Common symptoms:

- The browser of the tablet waits and then says the site cannot be reached.
- The link works on the computer itself.

Both devices must be on the same network. Some public and guest networks keep
devices apart: use a home network or the USB cable.

With the firewall on, open the port:

```bash
sudo ufw allow 8765/tcp
```

`setup/install.sh` does it when `ufw` is active.


### Wrong or missing access token

The link changed, with **New Link**. Scan the QR
code again.


### Cannot open port 8765

Another program, or another Rustcast, uses the port. Close it, or change
**Port** in the window and press **Restart**.


## Display

### Cannot talk to GNOME

The session is not GNOME on Wayland. GNOME then logs:

```text
Failed to create virtual monitor ...: Backend doesn't support creating virtual monitors
```

Log out and, with the gear icon of the login screen, choose **Ubuntu** instead
of **Ubuntu on Xorg**. With the NVIDIA driver, the login screen prefers Xorg
and **Ubuntu** is the Xorg session too: choose **Ubuntu on Wayland**. To check
the session, this prints `wayland`:

```bash
echo $XDG_SESSION_TYPE
```


### Tiny text on the tablet

Open **Arrange Displays** and raise the scale of the new display to 150% or
200%.


### Delay or low frame rate

Common symptoms:

- The image lags behind the pointer.
- The frame rate in the badge is much lower than **Frame Rate**.

Lower **Image Quality** or **Maximum Resolution**, or use the USB cable.
Every image is a JPEG, so a large display on a busy Wi-Fi is the usual cause.


### The windows move when the page reloads

The display is removed a few seconds after the last tablet leaves. Raise
**Keep Display After Disconnecting**, or `linger` in the settings.


### The tablet dims

Raise the screen timeout in the tablet's settings. Some browsers do not let a
page keep the screen on over plain HTTP.


## USB Cable

### adb is not installed

```bash
sudo apt install adb
```


### No tablet plugged in

Common symptoms:

- The cable is plugged in, but the window says no tablet is plugged in.

USB debugging is off, or the cable only charges. Turn on **USB debugging** in
Developer options, and try another cable.


### The localhost link does not load

USB Only must be on, and the server restarted after turning it on. The window
shows **USB Connection** only in that mode.


## Building

### Package gtk4 was not found

Common symptoms:

- `cargo build` fails in a `-sys` crate.
- The message mentions `pkg-config` or `PKG_CONFIG_PATH`.

The development libraries are missing. Run `./setup/build.sh`, which installs them,
or install them by hand as described in
[Building](../building/README.md#requirements).


### feature `edition2024` is required

The `cargo` in use is too old, usually the one of Ubuntu's packages. Install
Rust with rustup and make sure `~/.cargo/bin` comes first in `PATH`:

```bash
rustup update stable
```
