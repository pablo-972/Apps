# Apps

A collection of personal apps and tools, for desktop and mobile. Each one
solves a specific problem and lives in its own folder, with its own README and
build files, so every project stays independent while following the same
software engineering practices.


## Apps

| App | Platform | Built with | What it does |
| --- | --- | --- | --- |
| [RustCast](RustCast) | Linux (GNOME on Wayland) | Rust, GTK 4, libadwaita | Turns a tablet into an extended display, over Wi-Fi or a USB cable |
| [Gymodoro](Gymodoro) | Android | Java | A Pomodoro-style timer for the rests between gym sets |
| [Asniff](Asniff) | Android | Java | Scans nearby Wi-Fi networks and Bluetooth devices, stores them and analyzes them |


## Getting Started

Clone the repository:

```bash
git clone https://github.com/pablo-972/Apps.git
```

Then open the folder of the app you want and follow its README:

```bash
cd Apps/RustCast
```

To download a single app instead of the whole repository:

```bash
git clone --filter=blob:none --sparse https://github.com/pablo-972/Apps.git
```

```bash
cd Apps
```

```bash
git sparse-checkout set RustCast
```


## Structure

```text
Apps/
    RustCast/       Desktop app in Rust
    Gymodoro/       Android app
    Asniff/         Android app
```
