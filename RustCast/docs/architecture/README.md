# Architecture

Rustcast is a single Cargo crate with two modules. The core does all the
work: the display, the video and the server. The graphical interface is a thin
layer on top of it.


## System Overview

```mermaid
flowchart TD
    Main[src/main.rs] --> GUI[gui]
    GUI --> Core[core]

    Core --> Engine[engine]
    Engine --> Mutter[mutter]
    Engine --> Video[video]
    Engine --> Server[server]
    Engine --> Usb[usb]
```

The boundary is simple:

- `core` knows GNOME, GStreamer and the tablets, and nothing about windows:
  it never uses GTK.
- `gui` starts the engine and shows what it reports. It only uses what
  `core/mod.rs` exports.
- `main.rs` only opens the window.


## Project

```text
Rustcast/
    src/
        main.rs         Entry point
        core/           Display, video, server and USB
        gui/            The window
    docs/
    setup/
        build.sh        Native build
        install.sh      Install for the current user
        uninstall.sh
    Cargo.toml          Package, dependencies and release profile
```

The dependencies of `Cargo.toml` are grouped by what uses them: the window,
the display and the video, the web server, and the runtime.


## Entry Point

`main.rs` declares the two modules and opens the window. Arguments are
ignored, so GTK does not read them either.


## Core

```text
src/core/
    engine/
        handle.rs       Engine::spawn() and EngineHandle
        run.rs          Life of the engine: start, commands, clean up
        state.rs        State of the engine and what each command does
        display.rs      Creating and removing the display
        command.rs      Commands the engine takes
    mutter/
        proxies.rs      D-Bus interfaces of Mutter
        monitor.rs      The virtual display
        input.rs        Touches, pen and mouse sent to the display
    video/
        mod.rs          GStreamer pipelines: PipeWire and test image
        pipeline.rs     Parsing and frame rate limit
        output.rs       JPEG images out of the pipeline
    server/
        mod.rs          Router and access token
        routes.rs       The page and the WebSocket upgrade
        tablet.rs       One tablet: its messages and its images
        acks.rs         Images sent and not yet drawn
    usb/
        mod.rs          Watcher of the USB cable
        adb.rs          adb commands
    types/              Client, Event and UsbStatus
    protocol.rs         Messages between the server and the page
    settings.rs         Settings and settings.json
    network.rs          Address of the computer and token of the link
    qr.rs               QR code of the link
    error.rs            Errors of the engine
    web/
        index.html      The tablet page, built into the binary
```

What the window can use is exported in `core/mod.rs`:

| Item | Purpose |
| --- | --- |
| `Engine::spawn(runtime, settings)` | Starts the engine. Returns its handle and its events |
| `EngineHandle` | `disconnect(id)` a tablet, `shutdown()` the engine |
| `Event` | What the engine reports |
| `Settings` | `load()`, `save()`, `url()` and the values |
| `Qr` | QR code of the link, for the window |
| `Client`, `ClientId`, `UsbStatus` | The types inside the events |
| `new_token()` | A new random token for the link |


### Engine

The engine runs as one task on a Tokio runtime. It takes its commands one at
a time, so its state needs no locks:

```mermaid
flowchart LR
    Server[Web server] --> Command[Command]
    Interface[Window] --> Handle[EngineHandle]
    Handle --> Command
    Timers[Timers and the video] --> Command
    Command --> State[State]
    State --> Event[Event]
    Event --> Interface
```

- The web server sends `Join`, `Hello`, `Input` and `Leave` for each tablet.
- The window sends `Kick` and `Shutdown` through the `EngineHandle`.
- The timers and the video send `Linger` and `DisplayFailed`.

The events go through an `async-channel`, so they can be read from any async
runtime. The window reads them on the GTK main loop, while the engine runs on
Tokio.

Each new display and each wait after the last tablet leaves has a generation
number. A command that comes late, from a display already removed, carries an
old number and is ignored.


### Display

1. `RemoteDesktop.CreateSession` and `ScreenCast.CreateSession` are linked, so
   touches go to the same display that is streamed.
2. `ScreenCast.RecordVirtual` creates the virtual monitor. Its size is the size
   the PipeWire stream is read at, which is the tablet's resolution.
3. GStreamer reads the stream, limits the frame rate and encodes JPEG images.
   A still screen sends nothing.
4. Each tablet gets the newest image when it has drawn the previous one, so a
   slow network drops images instead of adding delay.
5. Touches, pen and mouse come back over the same WebSocket and go to Mutter
   with `NotifyTouch*` and `NotifyPointer*`.

When a tablet is turned, it sends its new size, and the display is made again
with the new shape.

In demo mode there is no D-Bus connection: a GStreamer test image takes the
place of the display.


## Graphical Interface

```text
src/gui/
    app/
        run.rs          The application and the Tokio runtime
        actions.rs      About and Quit
    types/              Status of the badge and the running engine
    view/
        window.rs       The window, its layout and the gear button
        engine.rs       Starting, stopping and the events of the engine
        hero.rs         Beacon, badge, QR code, link and the main buttons
        beacon.rs       The logo, drawn with cairo, pulsing while waiting
        qr.rs           Drawing of the QR code
        usb.rs          USB Connection section
        tablets.rs      Connected Tablets section
        settings.rs     The settings dialog: Display, Connection, Advanced
    style.rs            Loads style.css
    style.css           The look, on top of libadwaita
    icons/
        rustcast.svg    Icon of the app
```

The interface is built with GTK 4 and libadwaita. The engine runs on a Tokio
runtime beside the GTK main loop, and its events are read on the main loop:

```mermaid
flowchart LR
    Widgets[Buttons and rows] --> Window[Window]
    Window -->|spawn, disconnect, shutdown| Engine[Engine]
    Engine -->|Event| Window
    Window --> Parts[Hero, USB, Tablets]
```

- Each part of the window is its own struct, which builds its widgets and
  knows how to show its state. None of them knows the engine.
- `Window` owns the parts, the settings and the running engine, and connects
  them.
- Every start raises a run number. Events of an engine already stopped carry
  an old number and are ignored.
- The CSS uses the named colors of libadwaita, so it follows the light and
  dark themes and the accent color.
